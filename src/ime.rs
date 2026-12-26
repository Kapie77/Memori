// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - ponte do teclado virtual do Android com os campos de texto do egui.
//
// O winit/eframe não repassa eventos de IME no Android, então os campos
// sincronizam diretamente com o estado do editor do GameActivity.

use egui::{Id, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Password,
    Multiline,
    Number,
    Search,
}

#[cfg(target_os = "android")]
impl FieldKind {
    fn android(self) -> crate::android::AndroidImeField {
        use crate::android::AndroidImeField;
        match self {
            Self::Text => AndroidImeField::Text,
            Self::Password => AndroidImeField::Password,
            Self::Multiline => AndroidImeField::Multiline,
            Self::Number => AndroidImeField::Number,
            Self::Search => AndroidImeField::Search,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub struct PendingIme {
    pub changed: bool,
    #[cfg(target_os = "android")]
    focused_before: bool,
    pub selection: Option<(usize, usize)>,
}

/// Reserva o mesmo id automático que o `TextEdit` usaria, para poder consultar
/// o foco e o cursor antes de desenhá-lo.
pub fn next_id(ui: &mut Ui) -> Id {
    let id = ui.next_auto_id();
    ui.skip_ahead_auto_ids(1);
    id
}

#[cfg(not(target_os = "android"))]
pub fn before(_ui: &Ui, _id: Id, _value: &mut String, _kind: FieldKind) -> PendingIme {
    PendingIme::default()
}

#[cfg(not(target_os = "android"))]
pub fn after(
    _ui: &Ui,
    _id: Id,
    _value: &str,
    _kind: FieldKind,
    _output: &mut egui::text_edit::TextEditOutput,
    _pending: PendingIme,
) {
}

#[cfg(target_os = "android")]
mod platform {
    use std::cell::RefCell;
    use std::time::{Duration, Instant};

    use egui::text::{CCursor, CCursorRange};
    use egui::text_edit::{TextEditOutput, TextEditState};
    use egui::{Id, Ui};

    use super::{FieldKind, PendingIme};
    use crate::android;

    const SYNC_TIMEOUT: Duration = Duration::from_millis(120);
    const FRAME_GAP: Duration = Duration::from_millis(400);
    const POLL_INTERVAL: Duration = Duration::from_millis(50);

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    struct Core {
        text: String,
        sel_start: usize,
        sel_end: usize,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    struct Raw {
        text: String,
        sel_start: usize,
        sel_end: usize,
        compose_start: i32,
        compose_end: i32,
    }

    impl Raw {
        fn from_android(state: android::AndroidImeState) -> Self {
            Self {
                text: state.text,
                sel_start: state.selection_start,
                sel_end: state.selection_end,
                compose_start: state.compose_start,
                compose_end: state.compose_end,
            }
        }

        fn core(&self) -> Core {
            Core {
                text: self.text.clone(),
                sel_start: self.sel_start,
                sel_end: self.sel_end,
            }
        }
    }

    #[derive(Default)]
    struct SyncState {
        active: Option<Id>,
        observed: Raw,
        sent: Core,
        awaiting: Option<Instant>,
        last_seen: Option<Instant>,
    }

    thread_local! {
        static SYNC: RefCell<SyncState> = RefCell::new(SyncState::default());
    }

    fn utf16_to_char(text: &str, utf16_index: usize) -> usize {
        let mut units = 0usize;
        for (index, ch) in text.chars().enumerate() {
            if units >= utf16_index {
                return index;
            }
            units += ch.len_utf16();
        }
        text.chars().count()
    }

    fn char_to_utf16(text: &str, char_index: usize) -> usize {
        text.chars().take(char_index).map(char::len_utf16).sum()
    }

    fn current_core(value: &str, state: &TextEditState) -> Core {
        let char_count = value.chars().count();
        let range = state
            .cursor
            .char_range()
            .unwrap_or_else(|| CCursorRange::one(CCursor::new(char_count)));
        let primary = usize::from(range.primary.index).min(char_count);
        let secondary = usize::from(range.secondary.index).min(char_count);
        Core {
            text: value.to_string(),
            sel_start: char_to_utf16(value, secondary),
            sel_end: char_to_utf16(value, primary),
        }
    }

    pub fn before(ui: &Ui, id: Id, value: &mut String, _kind: FieldKind) -> PendingIme {
        let focused_before = ui.memory(|memory| memory.has_focus(id));
        let empty = PendingIme {
            changed: false,
            focused_before,
            selection: None,
        };
        if !focused_before {
            return empty;
        }

        // O botão de ação do teclado (Done/Search) chega pelo listener Java.
        // Ao receber a ação, encerra o foco do campo para o egui esconder o
        // teclado virtual no próximo quadro.
        if android::take_ime_action().is_some() {
            ui.memory_mut(|memory| memory.surrender_focus(id));
            SYNC.with(|cell| {
                let mut sync = cell.borrow_mut();
                sync.active = None;
                sync.awaiting = None;
                sync.last_seen = None;
            });
            return PendingIme {
                changed: false,
                focused_before: false,
                selection: None,
            };
        }

        let raw = Raw::from_android(android::ime_state());
        SYNC.with(|cell| {
            let mut sync = cell.borrow_mut();
            before_inner(&mut sync, id, value, focused_before, raw).unwrap_or(empty)
        })
    }

    fn before_inner(
        sync: &mut SyncState,
        id: Id,
        value: &mut String,
        focused_before: bool,
        raw: Raw,
    ) -> Option<PendingIme> {
        if sync.active != Some(id) {
            return None;
        }

        let now = Instant::now();
        let apply;
        if let Some(since) = sync.awaiting {
            if raw.core() == sync.sent {
                sync.observed = raw;
                sync.awaiting = None;
                return None;
            } else if raw == sync.observed {
                return None;
            } else if raw.core() == sync.observed.core() {
                sync.observed = raw;
                return None;
            } else if now.duration_since(since) >= SYNC_TIMEOUT {
                sync.observed = raw;
                sync.awaiting = None;
                apply = true;
            } else {
                return None;
            }
        } else if raw != sync.observed {
            if raw.core() == sync.observed.core() {
                sync.observed = raw;
                return None;
            }
            let is_echo = raw.core() == sync.sent;
            sync.observed = raw;
            if is_echo {
                return None;
            }
            apply = true;
        } else {
            return None;
        }

        if !apply {
            return None;
        }
        let raw = sync.observed.clone();
        let text = raw.text;
        let primary = utf16_to_char(&text, raw.sel_end);
        let secondary = utf16_to_char(&text, raw.sel_start);
        let changed = *value != text;
        *value = text;
        Some(PendingIme {
            changed,
            focused_before,
            selection: Some((primary, secondary)),
        })
    }

    pub fn after(
        ui: &Ui,
        id: Id,
        value: &str,
        kind: FieldKind,
        output: &mut TextEditOutput,
        pending: PendingIme,
    ) {
        SYNC.with(|cell| {
            let mut sync = cell.borrow_mut();
            after_inner(&mut sync, ui, id, value, kind, output, pending);
        });
    }

    fn after_inner(
        sync: &mut SyncState,
        ui: &Ui,
        id: Id,
        value: &str,
        kind: FieldKind,
        output: &mut TextEditOutput,
        pending: PendingIme,
    ) {
        let ctx = ui.ctx();
        let has_focus = output.response.response.has_focus();

        if !has_focus {
            if sync.active == Some(id) {
                sync.active = None;
                sync.awaiting = None;
                sync.last_seen = None;
            }
            return;
        }

        if pending.changed {
            output.response.response.mark_changed();
        }

        let now = Instant::now();
        let stale = sync
            .last_seen
            .is_none_or(|seen| now.duration_since(seen) > FRAME_GAP);
        if sync.active != Some(id) || !pending.focused_before || stale {
            let cur = current_core(value, &output.state);
            android::ime_set_field(kind.android());
            let raw = Raw::from_android(android::ime_state());
            if raw.core() != cur {
                android::ime_set_state(&cur.text, cur.sel_start, cur.sel_end);
                sync.sent = cur;
                sync.awaiting = Some(now);
            } else {
                sync.sent = cur;
                sync.awaiting = None;
            }
            sync.observed = raw;
            sync.active = Some(id);
            sync.last_seen = Some(now);
            ctx.request_repaint_after(POLL_INTERVAL);
            return;
        }

        if let Some((primary, secondary)) = pending.selection {
            let range = CCursorRange {
                primary: CCursor::new(primary),
                secondary: CCursor::new(secondary),
                h_pos: None,
            };
            output.state.cursor.set_char_range(Some(range));
            output.state.clone().store(ctx, id);
            output.cursor_range = Some(range);
        }

        let cur = current_core(value, &output.state);
        if cur != sync.observed.core() && cur != sync.sent {
            android::ime_set_state(&cur.text, cur.sel_start, cur.sel_end);
            sync.sent = cur;
            sync.awaiting = Some(now);
        }
        sync.last_seen = Some(now);
        ctx.request_repaint_after(POLL_INTERVAL);
    }
}

#[cfg(target_os = "android")]
pub use platform::{after, before};
