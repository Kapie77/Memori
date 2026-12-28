// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - bandeja do sistema (sem equivalente no Android).

use egui::Context;

use crate::i18n::Tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Open,
    New,
    NewEvent,
    Quit,
}

pub struct TrayHandle;

impl TrayHandle {
    pub fn poll(&self) -> Vec<TrayCommand> {
        Vec::new()
    }

    pub fn set_badge(&self, _pending: usize) {}

    pub fn set_tooltip(&self, _tooltip: &str) {}
}

pub fn setup(_ctx: &Context, _icon_png: &[u8], _tr: &Tr) -> Option<TrayHandle> {
    None
}

pub fn render_icon_rgba(_png: &[u8], _size: u32, _badge: usize) -> Option<(Vec<u8>, u32, u32)> {
    None
}
