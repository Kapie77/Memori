// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - interface, lógica de execução e integração com o sistema.

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use chrono::{DateTime, Datelike, Duration as ChronoDuration, Local, NaiveDate, Utc};
use eframe::Frame;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    pos2, vec2, Align, Align2, Color32, Context, Id, Key, Label, Layout, Margin, Order, Rect,
    RichText, ScrollArea, Sense, Shadow, Stroke, TextureHandle, Ui, Vec2, ViewportCommand,
};
#[cfg(not(target_os = "android"))]
use egui_file_dialog::{DialogState, FileDialog, FileDialogLabels};
use uuid::Uuid;

use crate::autostart;
use crate::calendar::{self, CalendarPack};
use crate::freegames::{self, FreeGame, FreeGameKind};
use crate::i18n::{Language, Tr};
use crate::model::{
    days_in_month, CalendarEvent, CalendarRule, DateFormat, EventSort, Filter, IntervalUnit,
    NotificationDelivery, NotificationKind, NotificationRecord, NotificationSound, PlatformFilter,
    Reminder, Store, TimeFormat,
};
use crate::notify::{ActionCallback, Notifier, NotifyAction};
use crate::remote::{self, Channel};
use crate::storage;
use crate::theme::{self, ThemeMode};
use crate::tray::{self, TrayCommand, TrayHandle};
use crate::widgets::{self, ButtonKind, NavTone};
use crate::{
    DISCORD_PNG, EPIC_GAMES_DARK_PNG, EPIC_GAMES_PNG, GITHUB_DARK_PNG, GITHUB_PNG, GOG_DARK_PNG,
    GOG_PNG, ICON_PNG, ITCH_IO_DARK_PNG, ITCH_IO_PNG, LOGO_PNG, SIGNAL_PNG, STEAM_PNG,
    TELEGRAM_PNG, WHATSAPP_PNG,
};

#[cfg(not(target_os = "android"))]
const ICON_ICO: &[u8] = include_bytes!("../assets/icon.ico");

const GAME_IMAGE_WORKERS: usize = 4;
const GAME_CARD_IMAGE_W: f32 = 168.0;
const GAME_CARD_IMAGE_H: f32 = 94.0;
const GAME_POPUP_IMAGE_H: f32 = 210.0;

// ---------------------------------------------------------------------------
// Tipos auxiliares da interface
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogMode {
    Export(storage::BackupScope),
    Import(storage::BackupScope),
    ExportCalendar,
    ImportCalendar,
    EventImage,
    EventSound,
    SoundFile(NotificationKind),
}

#[cfg(target_os = "android")]
struct AndroidDialogState {
    request: i32,
    mode: DialogMode,
    temp_path: Option<PathBuf>,
}

#[cfg(target_os = "android")]
fn next_android_request() -> i32 {
    static NEXT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Calendar,
    Events,
    Calendars,
    Reminders,
    FreeGames,
    History,
}

/// Filtro por tipo na tela de histórico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryKindFilter {
    All,
    Kind(NotificationKind),
}

impl HistoryKindFilter {
    const ALL: [HistoryKindFilter; 4] = [
        HistoryKindFilter::All,
        HistoryKindFilter::Kind(NotificationKind::Reminder),
        HistoryKindFilter::Kind(NotificationKind::Calendar),
        HistoryKindFilter::Kind(NotificationKind::FreeGame),
    ];

    fn label(self, tr: &Tr) -> &'static str {
        match self {
            HistoryKindFilter::All => tr.history_kind_all,
            HistoryKindFilter::Kind(kind) => tr.notification_kind_label(kind),
        }
    }
}

/// Filtro por data na tela de histórico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryDateFilter {
    All,
    Today,
    Last7Days,
    Last30Days,
    ThisYear,
}

impl HistoryDateFilter {
    const ALL: [HistoryDateFilter; 5] = [
        HistoryDateFilter::All,
        HistoryDateFilter::Today,
        HistoryDateFilter::Last7Days,
        HistoryDateFilter::Last30Days,
        HistoryDateFilter::ThisYear,
    ];

    fn label(self, tr: &Tr) -> &'static str {
        match self {
            HistoryDateFilter::All => tr.history_date_all,
            HistoryDateFilter::Today => tr.history_date_today,
            HistoryDateFilter::Last7Days => tr.history_date_7d,
            HistoryDateFilter::Last30Days => tr.history_date_30d,
            HistoryDateFilter::ThisYear => tr.history_date_year,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    All,
    App,
    Calendar,
    Reminders,
    FreeGames,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorTarget {
    New,
    Existing(Uuid),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EventDateMode {
    Fixed,
    JulianFixed,
    Easter,
    OrthodoxEaster,
    NthWeekday,
    Hijri,
    ChineseLunar,
    Qingming,
}

impl EventDateMode {
    const ALL: [EventDateMode; 8] = [
        EventDateMode::Fixed,
        EventDateMode::JulianFixed,
        EventDateMode::Easter,
        EventDateMode::OrthodoxEaster,
        EventDateMode::NthWeekday,
        EventDateMode::Hijri,
        EventDateMode::ChineseLunar,
        EventDateMode::Qingming,
    ];
}

fn event_date_mode_label(tr: &Tr, mode: EventDateMode) -> &'static str {
    match mode {
        EventDateMode::Fixed => tr.event_date_mode_fixed_default,
        EventDateMode::JulianFixed => tr.event_date_mode_julian,
        EventDateMode::Easter => tr.event_date_mode_easter,
        EventDateMode::OrthodoxEaster => tr.event_date_mode_orthodox_easter,
        EventDateMode::NthWeekday => tr.event_date_mode_weekday,
        EventDateMode::Hijri => tr.event_date_mode_hijri,
        EventDateMode::ChineseLunar => tr.event_date_mode_chinese,
        EventDateMode::Qingming => tr.event_date_mode_qingming,
    }
}

fn matching_calendar_tags<'a>(tags: &'a [String], query: &str) -> Vec<&'a str> {
    let needle = query.trim().to_lowercase();
    tags.iter()
        .filter(|tag| needle.is_empty() || tag.to_lowercase().contains(&needle))
        .map(String::as_str)
        .collect()
}

struct EventEditorState {
    target: EditorTarget,
    session: u64,
    title: String,
    description: String,
    date_mode: EventDateMode,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    easter_offset: i32,
    weekday: u32,
    nth: i32,
    hijri_month: u32,
    hijri_day: u32,
    chinese_month: u32,
    chinese_day: u32,
    image: Option<String>,
    sound: Option<NotificationSound>,
    sound_custom: Option<String>,
    calendar: String,
    error: Option<String>,
    focus_title: bool,
}

impl EventEditorState {
    fn new(date: NaiveDate) -> Self {
        let (hijri_month, hijri_day) = crate::hijri::gregorian_to_hijri(date)
            .map(|(_, month, day)| (month, day))
            .unwrap_or((1, 1));
        let (chinese_month, chinese_day) = crate::chinese::gregorian_to_lunar(date)
            .map(|(_, month, day, _)| (month, day))
            .unwrap_or((1, 1));
        Self {
            target: EditorTarget::New,
            session: next_editor_session(),
            title: String::new(),
            description: String::new(),
            date_mode: EventDateMode::Fixed,
            month: date.month(),
            day: date.day(),
            hour: 9,
            minute: 0,
            easter_offset: 0,
            weekday: date.weekday().num_days_from_monday() as u32,
            nth: ((date.day() - 1) / 7 + 1) as i32,
            hijri_month,
            hijri_day,
            chinese_month,
            chinese_day,
            image: None,
            sound: None,
            sound_custom: None,
            calendar: String::new(),
            error: None,
            focus_title: true,
        }
    }

    fn from_event(event: &CalendarEvent) -> Self {
        let today = Local::now().date_naive();
        let (hijri_default_month, hijri_default_day) = crate::hijri::gregorian_to_hijri(today)
            .map(|(_, month, day)| (month, day))
            .unwrap_or((1, 1));
        let (chinese_default_month, chinese_default_day) =
            crate::chinese::gregorian_to_lunar(today)
                .map(|(_, month, day, _)| (month, day))
                .unwrap_or((1, 1));
        let fallback_date = event
            .date_in_year(today.year())
            .or_else(|| event.next_occurrence(today))
            .unwrap_or(today);
        let fallback_weekday = fallback_date.weekday().num_days_from_monday() as u32;
        let fallback_nth = ((fallback_date.day() - 1) / 7 + 1) as i32;
        let (
            date_mode,
            month,
            day,
            easter_offset,
            weekday,
            nth,
            hijri_month,
            hijri_day,
            chinese_month,
            chinese_day,
        ) = match event.rule {
            CalendarRule::Annual { month, day } => (
                EventDateMode::Fixed,
                month,
                day,
                0,
                fallback_weekday,
                fallback_nth,
                hijri_default_month,
                hijri_default_day,
                chinese_default_month,
                chinese_default_day,
            ),
            CalendarRule::JulianAnnual { month, day } => (
                EventDateMode::JulianFixed,
                month,
                day,
                0,
                fallback_weekday,
                fallback_nth,
                hijri_default_month,
                hijri_default_day,
                chinese_default_month,
                chinese_default_day,
            ),
            CalendarRule::Easter { offset_days } => (
                EventDateMode::Easter,
                fallback_date.month(),
                fallback_date.day(),
                offset_days,
                fallback_weekday,
                fallback_nth,
                hijri_default_month,
                hijri_default_day,
                chinese_default_month,
                chinese_default_day,
            ),
            CalendarRule::OrthodoxEaster { offset_days } => (
                EventDateMode::OrthodoxEaster,
                fallback_date.month(),
                fallback_date.day(),
                offset_days,
                fallback_weekday,
                fallback_nth,
                hijri_default_month,
                hijri_default_day,
                chinese_default_month,
                chinese_default_day,
            ),
            CalendarRule::NthWeekday {
                month,
                weekday,
                nth,
            } => (
                EventDateMode::NthWeekday,
                month,
                fallback_date.day(),
                0,
                weekday,
                nth,
                hijri_default_month,
                hijri_default_day,
                chinese_default_month,
                chinese_default_day,
            ),
            CalendarRule::Hijri { month, day } => (
                EventDateMode::Hijri,
                fallback_date.month(),
                fallback_date.day(),
                0,
                fallback_weekday,
                fallback_nth,
                month,
                day,
                chinese_default_month,
                chinese_default_day,
            ),
            CalendarRule::ChineseLunar { month, day } => (
                EventDateMode::ChineseLunar,
                fallback_date.month(),
                fallback_date.day(),
                0,
                fallback_weekday,
                fallback_nth,
                hijri_default_month,
                hijri_default_day,
                month,
                day,
            ),
            CalendarRule::Qingming => (
                EventDateMode::Qingming,
                fallback_date.month(),
                fallback_date.day(),
                0,
                fallback_weekday,
                fallback_nth,
                hijri_default_month,
                hijri_default_day,
                chinese_default_month,
                chinese_default_day,
            ),
        };
        Self {
            target: EditorTarget::Existing(event.id),
            session: next_editor_session(),
            title: event.title.clone(),
            description: event.description.clone(),
            date_mode,
            month,
            day,
            hour: event.hour.min(23),
            minute: event.minute.min(59),
            easter_offset,
            weekday,
            nth,
            hijri_month,
            hijri_day,
            chinese_month,
            chinese_day,
            image: event.image.clone(),
            sound: event.sound,
            sound_custom: event.sound_custom.clone(),
            calendar: event.calendar.clone().unwrap_or_default(),
            error: None,
            focus_title: true,
        }
    }

    fn rule(&self) -> CalendarRule {
        match self.date_mode {
            EventDateMode::Fixed => {
                let month = self.month.clamp(1, 12);
                let max_day = days_in_month(2024, month);
                CalendarRule::Annual {
                    month,
                    day: self.day.clamp(1, max_day),
                }
            }
            EventDateMode::JulianFixed => {
                let month = self.month.clamp(1, 12);
                let max_day = days_in_month(2024, month);
                CalendarRule::JulianAnnual {
                    month,
                    day: self.day.clamp(1, max_day),
                }
            }
            EventDateMode::Easter => CalendarRule::Easter {
                offset_days: self.easter_offset.clamp(-366, 366),
            },
            EventDateMode::OrthodoxEaster => CalendarRule::OrthodoxEaster {
                offset_days: self.easter_offset.clamp(-366, 366),
            },
            EventDateMode::NthWeekday => CalendarRule::NthWeekday {
                month: self.month.clamp(1, 12),
                weekday: self.weekday.min(6),
                nth: match self.nth {
                    -1 => -1,
                    1..=5 => self.nth,
                    _ => 1,
                },
            },
            EventDateMode::Hijri => CalendarRule::Hijri {
                month: self.hijri_month.clamp(1, 12),
                day: self.hijri_day.clamp(1, 30),
            },
            EventDateMode::ChineseLunar => CalendarRule::ChineseLunar {
                month: self.chinese_month.clamp(1, 12),
                day: self.chinese_day.clamp(1, 30),
            },
            EventDateMode::Qingming => CalendarRule::Qingming,
        }
    }
}

#[derive(Default)]
struct ChannelIcons {
    telegram: Option<TextureHandle>,
    discord: Option<TextureHandle>,
    whatsapp: Option<TextureHandle>,
    signal: Option<TextureHandle>,
}

#[derive(Default)]
struct BrandIcons {
    github: Option<TextureHandle>,
    github_dark: Option<TextureHandle>,
    epic_games: Option<TextureHandle>,
    epic_games_dark: Option<TextureHandle>,
    steam: Option<TextureHandle>,
    gog: Option<TextureHandle>,
    gog_dark: Option<TextureHandle>,
    itch_io: Option<TextureHandle>,
    itch_io_dark: Option<TextureHandle>,
}

impl BrandIcons {
    fn github(&self) -> Option<&TextureHandle> {
        if theme::p().dark {
            self.github_dark.as_ref().or(self.github.as_ref())
        } else {
            self.github.as_ref()
        }
    }

    fn store(&self, store: &str) -> Option<&TextureHandle> {
        let lower = store.to_lowercase();
        let dark = theme::p().dark;
        if lower.contains("epic") {
            if dark {
                self.epic_games_dark.as_ref().or(self.epic_games.as_ref())
            } else {
                self.epic_games.as_ref()
            }
        } else if lower.contains("steam") {
            self.steam.as_ref()
        } else if lower.contains("gog") {
            if dark {
                self.gog_dark.as_ref().or(self.gog.as_ref())
            } else {
                self.gog.as_ref()
            }
        } else if lower.contains("itch") {
            if dark {
                self.itch_io_dark.as_ref().or(self.itch_io.as_ref())
            } else {
                self.itch_io.as_ref()
            }
        } else {
            None
        }
    }
}

struct PendingEventImport {
    name: Option<String>,
    events: Vec<CalendarEvent>,
}

enum CalendarFetchResult {
    Done(String),
    Failed(calendar::FetchError),
}

enum FreeGamesFetchResult {
    Done(Vec<FreeGame>),
    Failed,
}

enum GameImageResult {
    Done {
        id: String,
        url: String,
        image: egui::ColorImage,
    },
    Failed {
        id: String,
        url: String,
    },
}

static EDITOR_SESSION: AtomicU64 = AtomicU64::new(1);

fn next_editor_session() -> u64 {
    EDITOR_SESSION.fetch_add(1, Ordering::Relaxed)
}

struct EditorState {
    target: EditorTarget,
    session: u64,
    title: String,
    notes: String,
    link: String,
    interval_value: u32,
    interval_unit: IntervalUnit,
    one_time: bool,
    repeat_enabled: bool,
    repeat_every_minutes: u32,
    repeat_extra: u32,
    error: Option<String>,
    focus_title: bool,
}

impl EditorState {
    fn new(now: DateTime<Utc>) -> Self {
        let _ = now;
        Self {
            target: EditorTarget::New,
            session: next_editor_session(),
            title: String::new(),
            notes: String::new(),
            link: String::new(),
            interval_value: 6,
            interval_unit: IntervalUnit::Months,
            one_time: false,
            repeat_enabled: false,
            repeat_every_minutes: 15,
            repeat_extra: 3,
            error: None,
            focus_title: true,
        }
    }

    fn from_reminder(reminder: &Reminder) -> Self {
        let repeat_enabled = reminder.repeat_every_minutes > 0 && reminder.repeat_max > 0;
        Self {
            target: EditorTarget::Existing(reminder.id),
            session: next_editor_session(),
            title: reminder.title.clone(),
            notes: reminder.notes.clone(),
            link: reminder.link.clone(),
            interval_value: reminder.interval_value.max(1),
            interval_unit: reminder.interval_unit,
            one_time: reminder.one_time,
            repeat_enabled,
            repeat_every_minutes: if repeat_enabled {
                reminder.repeat_every_minutes.max(1)
            } else {
                15
            },
            repeat_extra: if repeat_enabled {
                reminder.repeat_max.max(1)
            } else {
                3
            },
            error: None,
            focus_title: true,
        }
    }
}

struct PendingImport {
    path: PathBuf,
    scope: storage::BackupScope,
    reminders: Vec<Reminder>,
    calendar_events: Vec<CalendarEvent>,
    reminder_sound: Option<String>,
    calendar_sound: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Success,
    Info,
    Error,
}

impl ToastKind {
    fn color(self) -> Color32 {
        match self {
            ToastKind::Success => theme::p().success,
            ToastKind::Info => theme::p().accent_hover,
            ToastKind::Error => theme::p().danger,
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            ToastKind::Success => "✔",
            ToastKind::Info => "ℹ",
            ToastKind::Error => "⚠",
        }
    }

    fn lifetime(self) -> Duration {
        match self {
            ToastKind::Success => Duration::from_millis(4500),
            ToastKind::Info => Duration::from_millis(5000),
            ToastKind::Error => Duration::from_millis(8000),
        }
    }
}

struct Toast {
    kind: ToastKind,
    message: String,
    created: Instant,
}

enum CardAction {
    Check(Uuid),
    Edit(Uuid),
    Delete(Uuid),
    Toggle(Uuid),
    OpenLink(String),
}

enum ImportChoice {
    Merge,
    Replace,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CalendarExportFilter {
    All,
    Label(String),
    Untagged,
}

#[derive(Clone)]
struct Fired {
    id: Uuid,
    title: String,
    body: String,
    notes: String,
    link: String,
    seq: u32,
}

/// Ação disparada por um cartão da lista de notificações pendentes.
enum PopupAction {
    CloseAll,
    DismissEvent(Uuid),
    OpenEvent(Uuid),
    DismissReminder { id: Uuid, seq: u32 },
    DoneReminder(Uuid),
    OpenReminder(Uuid),
    DismissGame(String),
    OpenGame(String),
    OpenLink(String),
    PreviewImage(ImagePreview),
}

/// Imagem aberta no visualizador ampliado.
#[derive(Clone)]
struct ImagePreview {
    texture: TextureHandle,
    title: String,
}

/// Configuração de inicialização/segundo plano que pede confirmação ao desligar.
#[cfg(not(target_os = "android"))]
#[derive(Clone, Copy, PartialEq, Eq)]
enum StartupSetting {
    Autostart,
    CloseToTray,
}

enum RemoteEvent {
    Test {
        channel: Channel,
        result: Result<(), String>,
    },
    Delivery {
        channel: Channel,
        result: Result<(), String>,
    },
}

// ---------------------------------------------------------------------------
// Aplicativo
// ---------------------------------------------------------------------------

/// Transição visual exibida quando o ano do calendário muda.
#[derive(Debug, Clone, Copy)]
struct YearTransition {
    old_year: i32,
    direction: i32,
    started: Instant,
}

pub struct RemindersApp {
    store: Store,
    data_path: PathBuf,
    view: View,
    calendar_expanded: bool,
    reminders_expanded: bool,
    history_expanded: bool,
    history_kind: HistoryKindFilter,
    history_date: HistoryDateFilter,
    confirm_clear_history: bool,
    event_sort: EventSort,
    calendar_year: i32,
    last_year: i32,
    year_transition: Option<YearTransition>,
    calendar_month: u32,
    calendar_picker_open: bool,
    calendar_picker_year: i32,
    calendar_picker_transition: Option<YearTransition>,
    selected_date: NaiveDate,
    event_editor: Option<EventEditorState>,
    confirm_delete_event: Option<Uuid>,
    confirm_remove_pack: Option<String>,
    pending_event_import: Option<PendingEventImport>,
    calendar_export_picker: bool,
    calendar_export_filter: Option<CalendarExportFilter>,
    event_popups: VecDeque<Uuid>,
    reminder_popups: VecDeque<Fired>,
    calendar_url: String,
    calendar_fetching: bool,
    calendar_tx: Sender<CalendarFetchResult>,
    calendar_rx: Receiver<CalendarFetchResult>,
    free_games_expanded: bool,
    free_games: Vec<FreeGame>,
    free_games_fetching: bool,
    free_games_error: bool,
    free_games_last_checked: Option<DateTime<Utc>>,
    free_games_last_attempt: Option<Instant>,
    free_games_manual: bool,
    free_games_online_open: bool,
    free_games_last_checked_open: bool,
    free_games_tx: Sender<FreeGamesFetchResult>,
    free_games_rx: Receiver<FreeGamesFetchResult>,
    free_games_popups: VecDeque<FreeGame>,
    game_images: HashMap<String, (String, TextureHandle)>,
    history_images: HashMap<String, (String, TextureHandle)>,
    image_preview: Option<ImagePreview>,
    game_image_pending: HashMap<String, String>,
    game_image_failed: HashSet<String>,
    game_image_queue: VecDeque<(String, String)>,
    game_image_in_flight: usize,
    game_image_tx: Sender<GameImageResult>,
    game_image_rx: Receiver<GameImageResult>,
    builtin_packs: Vec<CalendarPack>,
    expanded_packs: HashSet<String>,
    image_textures: HashMap<u64, TextureHandle>,
    channel_icons: ChannelIcons,
    brand_icons: BrandIcons,
    filter: Filter,
    search: String,
    editor: Option<EditorState>,
    confirm_delete: Option<Uuid>,
    pending_import: Option<PendingImport>,
    settings_open: bool,
    settings_tab: SettingsTab,
    #[cfg(not(target_os = "android"))]
    confirm_disable_startup: Option<StartupSetting>,
    toasts: Vec<Toast>,
    #[cfg(not(target_os = "android"))]
    file_dialog: Option<FileDialog>,
    #[cfg(not(target_os = "android"))]
    dialog_mode: Option<DialogMode>,
    #[cfg(target_os = "android")]
    android_dialog: Option<AndroidDialogState>,
    mobile_menu_open: bool,
    now: DateTime<Utc>,
    tick_wake: Arc<(Mutex<Duration>, Condvar)>,
    autostart_enabled: bool,
    notifier: Notifier,
    tray: Option<TrayHandle>,
    action_tx: Sender<NotifyAction>,
    action_rx: Receiver<NotifyAction>,
    remote_tx: Sender<RemoteEvent>,
    remote_rx: Receiver<RemoteEvent>,
    remote_testing: [bool; 2],
    remote_status: [Option<Result<(), String>>; 2],
    remote_help: [bool; 2],
    allow_close: bool,
    start_hidden: bool,
    icon_texture: Option<TextureHandle>,
    badge_count: Option<usize>,
    window_title: Option<String>,
}

fn event_calendar_label(tr: &Tr, event: &CalendarEvent) -> Option<String> {
    if let Some(tag) = event
        .calendar
        .as_deref()
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
    {
        return Some(tag.to_string());
    }
    event
        .source
        .as_deref()
        .and_then(|source| tr.event_source(Some(source)))
}

fn filter_calendar_events(
    events: &[CalendarEvent],
    filter: &CalendarExportFilter,
    tr: &Tr,
) -> Vec<CalendarEvent> {
    match filter {
        CalendarExportFilter::All => events.to_vec(),
        CalendarExportFilter::Label(label) => {
            let wanted = label.to_lowercase();
            events
                .iter()
                .filter(|event| {
                    event_calendar_label(tr, event)
                        .map(|current| current.to_lowercase() == wanted)
                        .unwrap_or(false)
                })
                .cloned()
                .collect()
        }
        CalendarExportFilter::Untagged => events
            .iter()
            .filter(|event| event_calendar_label(tr, event).is_none())
            .cloned()
            .collect(),
    }
}

fn calendar_export_groups(events: &[CalendarEvent], tr: &Tr) -> (Vec<(String, usize)>, usize) {
    let mut map: HashMap<String, (String, usize)> = HashMap::new();
    let mut untagged = 0usize;
    for event in events {
        match event_calendar_label(tr, event) {
            Some(label) => {
                let key = label.to_lowercase();
                map.entry(key)
                    .and_modify(|(_, count)| *count += 1)
                    .or_insert((label, 1));
            }
            None => untagged += 1,
        }
    }
    let mut groups: Vec<(String, usize)> = map.into_values().collect();
    groups.sort_by(|a, b| {
        a.0.to_lowercase()
            .cmp(&b.0.to_lowercase())
            .then_with(|| a.0.cmp(&b.0))
    });
    (groups, untagged)
}

fn slugify_calendar_name(label: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in label.chars() {
        if ch.is_alphanumeric() {
            out.extend(ch.to_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
        if out.chars().count() >= 32 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "calendar".to_string()
    } else {
        trimmed
    }
}

fn backup_scope_label(tr: &Tr, scope: storage::BackupScope) -> &'static str {
    match scope {
        storage::BackupScope::Everything => tr.backup_scope_everything,
        storage::BackupScope::Calendar => tr.backup_scope_calendar,
        storage::BackupScope::Reminders => tr.backup_scope_reminders,
    }
}

fn backup_scope_counts(
    tr: &Tr,
    scope: storage::BackupScope,
    reminders: usize,
    events: usize,
) -> String {
    match scope {
        storage::BackupScope::Everything => tr.counts_pair(reminders, events),
        storage::BackupScope::Calendar => tr.events_count(events),
        storage::BackupScope::Reminders => tr.reminders_count(reminders),
    }
}

/// Moldura de popup no mesmo estilo dos grupos da navegação lateral
/// (`Calendars`, `Reminders`, `Free games`, `History`).
fn sidebar_group_popup_frame(ui: &Ui) -> egui::Frame {
    let palette = theme::p();
    egui::Frame::menu(ui.style())
        .fill(palette.nav_bg)
        .corner_radius(theme::rounded(11))
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(Margin::symmetric(6, 5))
}

/// Menu suspenso com os escopos de backup, aberto enquanto o ponteiro estiver
/// sobre o botão ou sobre o próprio menu.
#[cfg(not(target_os = "android"))]
fn backup_scope_menu(
    ui: &Ui,
    response: &egui::Response,
    tr: &Tr,
    align: egui::RectAlign,
    gap: f32,
    width: f32,
) -> Option<storage::BackupScope> {
    let ctx = response.ctx.clone();
    let popup_id = egui::Popup::default_response_id(response);
    let rect_key = popup_id.with("hover-rect");
    let pointer = ctx.pointer_hover_pos();
    let stored_rect = ctx.data(|d| d.get_temp::<Rect>(rect_key));
    let over_popup = match (pointer, stored_rect) {
        (Some(pos), Some(rect)) => rect.expand(gap + 4.0).contains(pos),
        _ => false,
    };
    let mut open = response.hovered() || over_popup;
    let mut chosen = None;
    let menu_frame = sidebar_group_popup_frame(ui);
    if let Some(inner) = egui::Popup::from_response(response)
        .id(popup_id)
        .align(align)
        .gap(gap)
        .open_bool(&mut open)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(menu_frame)
        .width(width)
        .show(|ui| {
            ui.set_min_width((width - 12.0).max(80.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            let scopes = storage::BackupScope::ALL;
            for scope in scopes {
                if widgets::nav_sub_item(
                    ui,
                    backup_scope_label(tr, scope),
                    None,
                    false,
                    NavTone::Neutral,
                )
                .clicked()
                {
                    chosen = Some(scope);
                }
            }
        })
    {
        ctx.data_mut(|d| d.insert_temp(rect_key, inner.response.rect));
    } else {
        ctx.data_mut(|d| d.remove::<Rect>(rect_key));
    }
    if chosen.is_some() {
        ctx.data_mut(|d| d.remove::<Rect>(rect_key));
        egui::Popup::close_id(&ctx, popup_id);
    }
    chosen
}

/// No Android não há hover: tocar no botão abre o menu de escopos e a escolha
/// acontece no toque seguinte.
#[cfg(target_os = "android")]
fn backup_scope_menu(
    ui: &Ui,
    response: &egui::Response,
    tr: &Tr,
    align: egui::RectAlign,
    gap: f32,
    width: f32,
) -> Option<storage::BackupScope> {
    // Usa um booleano próprio em vez de popup por memória: o egui mantém
    // apenas um popup por viewport, então abrir o submenu pelo estado de
    // memória fecharia o menu pai de três pontinhos.
    let ctx = response.ctx.clone();
    let popup_id = egui::Popup::default_response_id(response);
    let open_key = popup_id.with("open");
    let mut open = ctx.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
    if response.clicked() {
        open = !open;
    }
    let mut chosen = None;
    let menu_frame = sidebar_group_popup_frame(ui);
    if open {
        egui::Popup::from_response(response)
            .id(popup_id)
            .align(align)
            .gap(gap)
            .open_bool(&mut open)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .frame(menu_frame)
            .width(width)
            .show(|ui| {
                ui.set_min_width((width - 12.0).max(80.0));
                ui.spacing_mut().item_spacing.y = 2.0;
                let scopes = storage::BackupScope::ALL;
                for scope in scopes {
                    if widgets::nav_sub_item(
                        ui,
                        backup_scope_label(tr, scope),
                        None,
                        false,
                        NavTone::Neutral,
                    )
                    .clicked()
                    {
                        chosen = Some(scope);
                    }
                }
            });
    }
    if chosen.is_some() {
        open = false;
    }
    ctx.data_mut(|d| d.insert_temp(open_key, open));
    chosen
}

impl RemindersApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        start_minimized: bool,
        initial_action: Option<NotifyAction>,
    ) -> Self {
        let ctx = &cc.egui_ctx;

        let data_path = storage::data_file();
        let storage::LoadOutcome { mut store, warning } = storage::load(&data_path);
        theme::setup(ctx, store.settings.theme);

        // Na primeira execução da versão com calendário, ativa o calendário ocidental.
        if !store.settings.calendar_seeded {
            store.settings.calendar_seeded = true;
            let packs = calendar::builtin_packs(store.settings.language);
            if let Some(western) = packs.iter().find(|p| p.id == calendar::WESTERN_PACK) {
                calendar::activate_pack(&mut store.calendar_events, western, Local::now());
            }
            let _ = storage::save(&data_path, &store);
        }

        // Garante o diretório de dados e grava o ícone usado pelas notificações do Windows.
        #[cfg(not(target_os = "android"))]
        let ico_path = {
            let ico_path = storage::asset_file("icon.ico");
            if let Some(parent) = ico_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&ico_path, ICON_ICO);
            ico_path
        };

        // Iniciar com o sistema é o padrão: a cada execução, sincroniza o caminho
        // do executável no registro/atalho de inicialização automática.
        #[cfg(not(target_os = "android"))]
        {
            autostart::migrate_legacy();
            if store.settings.autostart {
                let _ = autostart::set_enabled(true);
            }
        }
        let autostart_enabled = autostart::is_enabled();

        #[cfg(not(target_os = "android"))]
        let notifier = Notifier::new(Some(ico_path));
        #[cfg(target_os = "android")]
        let notifier = Notifier::new(None);
        let tray = tray::setup(ctx, ICON_PNG, store.settings.language.tr());

        let (action_tx, action_rx) = channel::<NotifyAction>();
        if let Some(action) = initial_action {
            let _ = action_tx.send(action);
        }
        // Escuta comandos de ativação (instância única / botões das notificações).
        crate::instance::start_listener(action_tx.clone(), ctx.clone());

        let (remote_tx, remote_rx) = channel::<RemoteEvent>();
        let (calendar_tx, calendar_rx) = channel::<CalendarFetchResult>();
        let (free_games_tx, free_games_rx) = channel::<FreeGamesFetchResult>();
        let (game_image_tx, game_image_rx) = channel::<GameImageResult>();
        let icon_texture = load_icon_texture(ctx);
        let channel_icons = ChannelIcons {
            telegram: load_texture_from_bytes(ctx, "channel-telegram", TELEGRAM_PNG),
            discord: load_texture_from_bytes(ctx, "channel-discord", DISCORD_PNG),
            whatsapp: load_texture_from_bytes(ctx, "channel-whatsapp", WHATSAPP_PNG),
            signal: load_texture_from_bytes(ctx, "channel-signal", SIGNAL_PNG),
        };
        let brand_icons = BrandIcons {
            github: load_texture_from_bytes(ctx, "brand-github", GITHUB_PNG),
            github_dark: load_texture_from_bytes(ctx, "brand-github-dark", GITHUB_DARK_PNG),
            epic_games: load_texture_from_bytes(ctx, "brand-epic-games", EPIC_GAMES_PNG),
            epic_games_dark: load_texture_from_bytes(
                ctx,
                "brand-epic-games-dark",
                EPIC_GAMES_DARK_PNG,
            ),
            steam: load_texture_from_bytes(ctx, "brand-steam", STEAM_PNG),
            gog: load_texture_from_bytes(ctx, "brand-gog", GOG_PNG),
            gog_dark: load_texture_from_bytes(ctx, "brand-gog-dark", GOG_DARK_PNG),
            itch_io: load_texture_from_bytes(ctx, "brand-itch-io", ITCH_IO_PNG),
            itch_io_dark: load_texture_from_bytes(ctx, "brand-itch-io-dark", ITCH_IO_DARK_PNG),
        };
        let today = Local::now().date_naive();
        let builtin_packs = calendar::builtin_packs(store.settings.language);

        // Thread que "acorda" a lógica periodicamente, mesmo com a janela escondida.
        let tick_wake = Arc::new((Mutex::new(Duration::from_secs(5)), Condvar::new()));
        {
            let ctx = ctx.clone();
            let tick_wake = Arc::clone(&tick_wake);
            std::thread::Builder::new()
                .name("reminders-tick".to_string())
                .spawn(move || loop {
                    {
                        let (lock, cvar) = &*tick_wake;
                        let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                        let duration = *guard;
                        let _ = cvar
                            .wait_timeout(guard, duration)
                            .unwrap_or_else(|e| e.into_inner());
                    }
                    ctx.request_repaint();
                })
                .ok();
        }

        let mut app = Self {
            store,
            data_path,
            view: View::Calendar,
            calendar_expanded: true,
            reminders_expanded: true,
            history_expanded: true,
            history_kind: HistoryKindFilter::All,
            history_date: HistoryDateFilter::All,
            confirm_clear_history: false,
            event_sort: EventSort::Upcoming,
            calendar_year: today.year(),
            last_year: today.year(),
            year_transition: None,
            calendar_month: today.month(),
            calendar_picker_open: false,
            calendar_picker_year: today.year(),
            calendar_picker_transition: None,
            selected_date: today,
            event_editor: None,
            confirm_delete_event: None,
            confirm_remove_pack: None,
            pending_event_import: None,
            calendar_export_picker: false,
            calendar_export_filter: None,
            event_popups: VecDeque::new(),
            reminder_popups: VecDeque::new(),
            calendar_url: String::new(),
            calendar_fetching: false,
            calendar_tx,
            calendar_rx,
            free_games_expanded: true,
            free_games: Vec::new(),
            free_games_fetching: false,
            free_games_error: false,
            free_games_last_checked: None,
            free_games_last_attempt: None,
            free_games_manual: false,
            free_games_online_open: false,
            free_games_last_checked_open: false,
            free_games_tx,
            free_games_rx,
            free_games_popups: VecDeque::new(),
            game_images: HashMap::new(),
            history_images: HashMap::new(),
            image_preview: None,
            game_image_pending: HashMap::new(),
            game_image_failed: HashSet::new(),
            game_image_queue: VecDeque::new(),
            game_image_in_flight: 0,
            game_image_tx,
            game_image_rx,
            builtin_packs,
            expanded_packs: HashSet::new(),
            image_textures: HashMap::new(),
            channel_icons,
            brand_icons,
            filter: Filter::All,
            search: String::new(),
            editor: None,
            confirm_delete: None,
            pending_import: None,
            settings_open: false,
            settings_tab: SettingsTab::All,
            #[cfg(not(target_os = "android"))]
            confirm_disable_startup: None,
            toasts: Vec::new(),
            #[cfg(not(target_os = "android"))]
            file_dialog: None,
            #[cfg(not(target_os = "android"))]
            dialog_mode: None,
            #[cfg(target_os = "android")]
            android_dialog: None,
            mobile_menu_open: false,
            now: Utc::now(),
            tick_wake,
            autostart_enabled,
            notifier,
            tray,
            action_tx,
            action_rx,
            remote_tx,
            remote_rx,
            remote_testing: [false; 2],
            remote_status: [None, None],
            remote_help: [false; 2],
            allow_close: false,
            start_hidden: start_minimized,
            icon_texture,
            badge_count: None,
            window_title: None,
        };

        if let Some(warning) = warning {
            let tr = app.tr();
            let message = match warning {
                storage::LoadWarning::Corrupt { detail, backup } => {
                    let backup_text = backup
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| tr.local_backup.to_string());
                    tr.warning_corrupt(&detail, &backup_text)
                }
                storage::LoadWarning::ReadError(err) => tr.warning_read(&err),
            };
            app.toast(ToastKind::Error, message);
        }

        // Se o app foi aberto minimizado mas não há bandeja, mostra a janela normalmente.
        if app.start_hidden && app.tray.is_none() {
            app.start_hidden = false;
        }

        #[cfg(target_os = "android")]
        crate::background::reschedule(&app.store);

        app
    }

    // ----- utilidades internas ------------------------------------------------

    fn tr(&self) -> &'static Tr {
        self.store.settings.language.tr()
    }

    fn rebuild_tray(&mut self, ctx: &Context) {
        let tr = self.tr();
        self.tray = None;
        self.tray = tray::setup(ctx, ICON_PNG, tr);
        self.badge_count = None;
        self.sync_notification_indicators(ctx);
    }

    fn toast(&mut self, kind: ToastKind, message: impl Into<String>) {
        let toast = Toast {
            kind,
            message: message.into(),
            created: Instant::now(),
        };
        self.toasts.push(toast);
        if self.toasts.len() > 5 {
            let extra = self.toasts.len() - 5;
            self.toasts.drain(0..extra);
        }
    }

    fn persist(&mut self) {
        if let Err(err) = storage::save(&self.data_path, &self.store) {
            let message = self.tr().save_failed(&err.to_string());
            self.toast(ToastKind::Error, message);
        }
        #[cfg(target_os = "android")]
        crate::background::reschedule(&self.store);
        self.sync_tick_interval(Utc::now());
    }

    fn next_tick_interval(&self, now: DateTime<Utc>) -> Duration {
        const FAST: Duration = Duration::from_millis(250);
        const SLOW: Duration = Duration::from_secs(5);
        let horizon = ChronoDuration::seconds(10);
        let imminent = self.store.reminders.iter().any(|reminder| {
            if !reminder.active || reminder.is_completed() {
                return false;
            }
            let due = reminder.next_due();
            if due <= now && reminder.notified == 0 {
                return true;
            }
            if due > now && due - now <= horizon {
                return true;
            }
            match reminder.next_notification_at {
                Some(at) => at <= now || at - now <= horizon,
                None => false,
            }
        });
        if imminent {
            FAST
        } else {
            SLOW
        }
    }

    fn sync_tick_interval(&self, now: DateTime<Utc>) -> Duration {
        let interval = self.next_tick_interval(now);
        let (lock, cvar) = &*self.tick_wake;
        let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        if *guard != interval {
            *guard = interval;
            cvar.notify_all();
        }
        interval
    }

    fn dialog_open(&self) -> bool {
        if self.image_preview.is_some()
            || self.free_games_online_open
            || self.free_games_last_checked_open
            || self.calendar_export_picker
            || self.pending_import.is_some()
            || self.pending_event_import.is_some()
        {
            return true;
        }
        #[cfg(not(target_os = "android"))]
        {
            self.confirm_disable_startup.is_some() || self.file_dialog.is_some()
        }
        #[cfg(target_os = "android")]
        {
            self.android_dialog.is_some()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_history(
        &mut self,
        kind: NotificationKind,
        title: String,
        body: String,
        image_url: Option<String>,
        link: Option<String>,
    ) {
        let record = NotificationRecord {
            id: Uuid::new_v4(),
            kind,
            title,
            body,
            occurred_at: Utc::now(),
            image_url,
            link,
        };
        self.store.record_notification(record);
    }

    fn show_window(&mut self, ctx: &Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    fn handle_notify_action(&mut self, ctx: &Context, action: NotifyAction) {
        match action {
            NotifyAction::Open => self.show_window(ctx),
            NotifyAction::Check(id) => {
                self.now = Utc::now();
                self.check_reminder(id);
            }
        }
    }

    /// Abre a janela ao notificar somente quando o app está incluído na entrega
    /// e a opção correspondente nas Configurações está ligada.
    fn reveal_on_notify_if_enabled(&mut self, ctx: &Context) {
        let settings = &self.store.settings;
        if settings.notification_delivery.includes_app() && settings.show_window_on_notify {
            self.show_window(ctx);
        }
    }

    /// Total de popups de notificação aguardando (calendário, lembretes e jogos).
    fn pending_popups(&self) -> usize {
        self.event_popups.len() + self.reminder_popups.len() + self.free_games_popups.len()
    }

    fn clear_pending_popups(&mut self) {
        self.event_popups.clear();
        self.reminder_popups.clear();
        self.free_games_popups.clear();
    }

    /// Mantém título da janela, ícone da bandeja, tooltip e ícone da janela
    /// sincronizados com a quantidade de notificações pendentes.
    fn sync_notification_indicators(&mut self, ctx: &Context) {
        let pending = self.pending_popups();
        let tr = self.tr();
        let title = tr.app_title(pending);
        if self.window_title.as_deref() != Some(title.as_str()) {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            if let Some(icon) = window_icon_data(pending) {
                ctx.send_viewport_cmd(ViewportCommand::Icon(Some(icon)));
            }
            self.window_title = Some(title);
        }
        if self.badge_count != Some(pending) {
            if let Some(tray) = &self.tray {
                tray.set_badge(pending);
                tray.set_tooltip(&tr.tray_tooltip(pending));
            }
            self.badge_count = Some(pending);
        }
    }

    fn open_new_editor(&mut self) {
        self.mobile_menu_open = false;
        self.editor = Some(EditorState::new(self.now));
    }

    fn open_edit_editor(&mut self, id: Uuid) {
        if let Some(reminder) = self.store.reminders.iter().find(|r| r.id == id) {
            self.editor = Some(EditorState::from_reminder(reminder));
        }
    }

    // ----- calendário ---------------------------------------------------------

    fn open_new_event_editor(&mut self, date: NaiveDate) {
        self.mobile_menu_open = false;
        self.event_editor = Some(EventEditorState::new(date));
    }

    fn open_edit_event_editor(&mut self, id: Uuid) {
        if let Some(event) = self.store.calendar_events.iter().find(|e| e.id == id) {
            self.event_editor = Some(EventEditorState::from_event(event));
        }
    }

    fn texture_for_image(&mut self, ctx: &Context, data_url: &str) -> Option<TextureHandle> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        data_url.hash(&mut hasher);
        let key = hasher.finish();
        if let Some(texture) = self.image_textures.get(&key) {
            return Some(texture.clone());
        }
        let image = calendar::decode_image(data_url)?;
        let texture = ctx.load_texture(
            format!("event-image-{key}"),
            image,
            egui::TextureOptions::LINEAR,
        );
        self.image_textures.insert(key, texture.clone());
        Some(texture)
    }

    fn delete_event(&mut self, id: Uuid) {
        let Some(position) = self.store.calendar_events.iter().position(|e| e.id == id) else {
            return;
        };
        let removed = self.store.calendar_events.remove(position);
        self.event_popups.retain(|queued| *queued != id);
        self.persist();
        let message = self.tr().event_deleted_toast(&removed.title);
        self.toast(ToastKind::Info, message);
    }

    fn activate_builtin(&mut self, pack_id: &str) {
        self.store
            .settings
            .disabled_calendar_packs
            .retain(|id| id != pack_id);
        self.store
            .settings
            .removed_calendar_packs
            .retain(|id| id != pack_id);
        let Some(pack) = self.builtin_packs.iter().find(|p| p.id == pack_id).cloned() else {
            self.persist();
            return;
        };
        if calendar::pack_active(&self.store.calendar_events, pack_id) {
            self.persist();
            return;
        }
        let added = calendar::activate_pack(&mut self.store.calendar_events, &pack, Local::now());
        self.persist();
        let tr = self.tr();
        let message = tr.pack_activated_toast(pack.name, &tr.events_count(added));
        self.toast(ToastKind::Success, message);
    }

    fn deactivate_builtin(&mut self, pack_id: &str) {
        let name = self
            .builtin_packs
            .iter()
            .find(|p| p.id == pack_id)
            .map(|p| p.name)
            .unwrap_or(pack_id)
            .to_string();
        let removed = calendar::remove_pack(&mut self.store.calendar_events, pack_id);
        let existing: Vec<Uuid> = self.store.calendar_events.iter().map(|e| e.id).collect();
        self.event_popups.retain(|id| existing.contains(id));
        let disabled = &mut self.store.settings.disabled_calendar_packs;
        if !disabled.iter().any(|id| id == pack_id) {
            disabled.push(pack_id.to_string());
        }
        self.store
            .settings
            .removed_calendar_packs
            .retain(|id| id != pack_id);
        self.persist();
        let tr = self.tr();
        let message = tr.pack_deactivated_toast(&name, &tr.events_count(removed));
        self.toast(ToastKind::Info, message);
    }

    fn remove_builtin(&mut self, pack_id: &str) {
        let name = self
            .builtin_packs
            .iter()
            .find(|p| p.id == pack_id)
            .map(|p| p.name)
            .unwrap_or(pack_id)
            .to_string();
        let removed = calendar::remove_pack(&mut self.store.calendar_events, pack_id);
        let existing: Vec<Uuid> = self.store.calendar_events.iter().map(|e| e.id).collect();
        self.event_popups.retain(|id| existing.contains(id));
        self.store
            .settings
            .disabled_calendar_packs
            .retain(|id| id != pack_id);
        let removed_packs = &mut self.store.settings.removed_calendar_packs;
        if !removed_packs.iter().any(|id| id == pack_id) {
            removed_packs.push(pack_id.to_string());
        }
        self.persist();
        let tr = self.tr();
        let message = tr.pack_removed_toast(&name, &tr.events_count(removed));
        self.toast(ToastKind::Info, message);
    }

    fn submit_event_editor(&mut self) {
        let tr = self.tr();
        let now_local = Local::now();
        let prepared = {
            let Some(editor) = self.event_editor.as_mut() else {
                return;
            };
            let title = editor.title.trim().to_string();
            if title.is_empty() {
                editor.error = Some(tr.error_event_title_required.to_string());
                return;
            }
            let rule = editor.rule();
            let calendar = {
                let trimmed = editor.calendar.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.chars().take(64).collect::<String>())
                }
            };
            editor.error = None;
            (
                editor.target,
                title,
                editor.description.trim().to_string(),
                rule,
                editor.hour.min(23),
                editor.minute.min(59),
                editor.image.clone(),
                editor.sound,
                editor.sound_custom.clone(),
                calendar,
            )
        };

        let (target, title, description, rule, hour, minute, image, sound, sound_custom, calendar) =
            prepared;
        let mut toast_message: Option<String> = None;

        match target {
            EditorTarget::New => {
                let mut event = CalendarEvent {
                    id: Uuid::new_v4(),
                    title: title.clone(),
                    description,
                    rule,
                    hour,
                    minute,
                    image,
                    sound,
                    sound_custom,
                    sound_custom_data: None,
                    last_fired_year: None,
                    last_fired_on: None,
                    source: None,
                    calendar,
                    created_at: self.now,
                };
                event.suppress_if_passed_today(now_local);
                self.store.calendar_events.push(event);
                toast_message = Some(tr.event_created_toast(&title));
            }
            EditorTarget::Existing(id) => {
                if let Some(event) = self.store.calendar_events.iter_mut().find(|e| e.id == id) {
                    let schedule_changed =
                        event.rule != rule || event.hour != hour || event.minute != minute;
                    event.title = title.clone();
                    event.description = description;
                    event.rule = rule;
                    event.hour = hour;
                    event.minute = minute;
                    event.image = image;
                    event.sound = sound;
                    event.sound_custom = sound_custom;
                    event.calendar = calendar;
                    if schedule_changed {
                        event.last_fired_year = None;
                        event.last_fired_on = None;
                        event.suppress_if_passed_today(now_local);
                    }
                    toast_message = Some(tr.event_updated_toast(&title));
                }
            }
        }

        self.event_editor = None;
        self.persist();
        if let Some(message) = toast_message {
            self.toast(ToastKind::Success, message);
        }
    }

    fn queue_imported_calendar(&mut self, name: Option<String>, events: Vec<CalendarEvent>) {
        if events.is_empty() {
            let message = self.tr().calendar_invalid;
            self.toast(ToastKind::Error, message);
            return;
        }
        self.pending_event_import = Some(PendingEventImport { name, events });
    }

    fn filtered_calendar_events(&self, filter: &CalendarExportFilter) -> Vec<CalendarEvent> {
        filter_calendar_events(&self.store.calendar_events, filter, &self.tr())
    }

    fn calendar_export_groups(&self) -> (Vec<(String, usize)>, usize) {
        calendar_export_groups(&self.store.calendar_events, &self.tr())
    }

    fn calendar_export_label(&self, filter: &CalendarExportFilter) -> String {
        let tr = self.tr();
        match filter {
            CalendarExportFilter::All => tr.calendar_title.to_string(),
            CalendarExportFilter::Label(label) => label.clone(),
            CalendarExportFilter::Untagged => tr.label_event_calendar_none.to_string(),
        }
    }

    fn open_calendar_export_picker(&mut self) {
        if self.store.calendar_events.is_empty() {
            let message = self.tr().no_events_to_export;
            self.toast(ToastKind::Info, message);
            return;
        }
        self.calendar_export_picker = true;
    }

    fn begin_calendar_export(&mut self, filter: CalendarExportFilter) {
        let tr = self.tr();
        let events = self.filtered_calendar_events(&filter);
        if events.is_empty() {
            let message = tr.no_events_to_export;
            self.toast(ToastKind::Info, message);
            return;
        }
        let label = self.calendar_export_label(&filter);
        let date = Local::now().format("%Y-%m-%d");
        let name = match &filter {
            CalendarExportFilter::All => format!("memori-calendar-{date}.json"),
            _ => format!(
                "memori-calendar-{}-{date}.json",
                slugify_calendar_name(&label)
            ),
        };
        self.calendar_export_filter = Some(filter);
        #[cfg(not(target_os = "android"))]
        {
            let dialog = FileDialog::new()
                .id(Id::unique("reminders-file-dialog"))
                .default_size([900.0, 620.0])
                .min_size([680.0, 460.0])
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .title(tr.calendar_export_dialog_title)
                .default_file_name(&name)
                .add_file_filter_extensions(tr.calendar_file_filter, vec!["json"])
                .default_file_filter(tr.calendar_file_filter)
                .add_save_extension(tr.json_file_type, "json")
                .default_save_extension(tr.json_file_type)
                .labels(file_dialog_labels(tr));
            self.file_dialog = Some(dialog);
            self.dialog_mode = Some(DialogMode::ExportCalendar);
            if let Some(dialog) = self.file_dialog.as_mut() {
                dialog.save_file();
            }
        }
        #[cfg(target_os = "android")]
        {
            self.mobile_menu_open = false;
            let temp = android_temp_path(&name);
            match calendar::export_events(&temp, &events, Some(label.as_str())) {
                Ok(_) => {
                    self.android_save(DialogMode::ExportCalendar, &name, "application/json", temp)
                }
                Err(err) => {
                    self.calendar_export_filter = None;
                    let _ = std::fs::remove_file(&temp);
                    let message = tr.calendar_export_failed(&err);
                    self.toast(ToastKind::Error, message);
                }
            }
        }
    }

    fn begin_calendar_import_file(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            let tr = self.tr();
            let dialog = FileDialog::new()
                .id(Id::unique("reminders-file-dialog"))
                .default_size([900.0, 620.0])
                .min_size([680.0, 460.0])
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .title(tr.calendar_import_dialog_title)
                .add_file_filter_extensions(tr.calendar_file_filter, vec!["json", "ics"])
                .default_file_filter(tr.calendar_file_filter)
                .labels(file_dialog_labels(tr));
            self.file_dialog = Some(dialog);
            self.dialog_mode = Some(DialogMode::ImportCalendar);
            if let Some(dialog) = self.file_dialog.as_mut() {
                dialog.pick_file();
            }
        }
        #[cfg(target_os = "android")]
        {
            self.mobile_menu_open = false;
            self.android_pick(DialogMode::ImportCalendar, "*/*");
        }
    }

    fn begin_event_image_pick(&mut self) {
        let tr = self.tr();
        #[cfg(not(target_os = "android"))]
        {
            let dialog = FileDialog::new()
                .id(Id::unique("reminders-file-dialog"))
                .default_size([900.0, 620.0])
                .min_size([680.0, 460.0])
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .title(tr.image_dialog_title)
                .add_file_filter_extensions(tr.image_filter_name, vec!["png", "jpg", "jpeg"])
                .default_file_filter(tr.image_filter_name)
                .labels(file_dialog_labels(tr));
            self.file_dialog = Some(dialog);
            self.dialog_mode = Some(DialogMode::EventImage);
            if let Some(dialog) = self.file_dialog.as_mut() {
                dialog.pick_file();
            }
        }
        #[cfg(target_os = "android")]
        {
            let _ = tr;
            self.android_pick(DialogMode::EventImage, "image/*");
        }
    }

    fn begin_event_sound_pick(&mut self) {
        let tr = self.tr();
        #[cfg(not(target_os = "android"))]
        {
            let dialog = FileDialog::new()
                .id(Id::unique("reminders-file-dialog"))
                .default_size([900.0, 620.0])
                .min_size([680.0, 460.0])
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .title(tr.sound_file_dialog_title)
                .add_file_filter_extensions(
                    tr.sound_file_filter,
                    vec![
                        "wav", "wave", "mp3", "ogg", "oga", "flac", "m4a", "aac", "wma", "opus",
                        "mid", "midi",
                    ],
                )
                .default_file_filter(tr.sound_file_filter)
                .labels(file_dialog_labels(tr));
            self.file_dialog = Some(dialog);
            self.dialog_mode = Some(DialogMode::EventSound);
            if let Some(dialog) = self.file_dialog.as_mut() {
                dialog.pick_file();
            }
        }
        #[cfg(target_os = "android")]
        {
            let _ = tr;
            self.android_pick(DialogMode::EventSound, "audio/*");
        }
    }

    fn begin_sound_pick(&mut self, kind: NotificationKind) {
        let tr = self.tr();
        #[cfg(not(target_os = "android"))]
        {
            let dialog = FileDialog::new()
                .id(Id::unique("reminders-file-dialog"))
                .default_size([900.0, 620.0])
                .min_size([680.0, 460.0])
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .title(tr.sound_file_dialog_title)
                .add_file_filter_extensions(
                    tr.sound_file_filter,
                    vec![
                        "wav", "wave", "mp3", "ogg", "oga", "flac", "m4a", "aac", "wma", "opus",
                        "mid", "midi",
                    ],
                )
                .default_file_filter(tr.sound_file_filter)
                .labels(file_dialog_labels(tr));
            self.file_dialog = Some(dialog);
            self.dialog_mode = Some(DialogMode::SoundFile(kind));
            if let Some(dialog) = self.file_dialog.as_mut() {
                dialog.pick_file();
            }
        }
        #[cfg(target_os = "android")]
        {
            let _ = tr;
            self.android_pick(DialogMode::SoundFile(kind), "audio/*");
        }
    }

    fn finish_calendar_export(&mut self, path: &Path) {
        let filter = self
            .calendar_export_filter
            .take()
            .unwrap_or(CalendarExportFilter::All);
        let events = self.filtered_calendar_events(&filter);
        let label = self.calendar_export_label(&filter);
        match calendar::export_events(path, &events, Some(&label)) {
            Ok(count) => {
                let tr = self.tr();
                let message = tr
                    .calendar_exported_toast(&tr.events_count(count), &path.display().to_string());
                self.toast(ToastKind::Success, message);
            }
            Err(err) => {
                let message = self.tr().calendar_export_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_calendar_import_file(&mut self, path: &Path) {
        let tr = self.tr();
        match calendar::import_calendar_file(path, tr) {
            Ok(imported) => self.queue_imported_calendar(imported.name, imported.events),
            Err(err) => {
                let message = tr.calendar_import_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_event_image(&mut self, path: &Path) {
        match calendar::load_image_file(path) {
            Ok(data_url) => {
                if let Some(editor) = self.event_editor.as_mut() {
                    editor.image = Some(data_url);
                    editor.error = None;
                }
            }
            Err(err) => {
                let message = self.tr().event_image_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_event_sound(&mut self, path: &Path) {
        if !path.is_file() {
            let message = self.tr().sound_custom_missing;
            self.toast(ToastKind::Error, message);
            return;
        }
        let path_text = match storage::store_custom_sound(path) {
            Ok(path) => path,
            Err(storage::StoreSoundError::TooLarge) => {
                let message = self.tr().sound_custom_too_large;
                self.toast(ToastKind::Error, message);
                return;
            }
            Err(storage::StoreSoundError::Unreadable) => {
                let message = self.tr().sound_custom_unreadable;
                self.toast(ToastKind::Error, message);
                return;
            }
        };
        if let Some(editor) = self.event_editor.as_mut() {
            editor.sound = None;
            editor.sound_custom = Some(path_text.clone());
            editor.error = None;
        }
        let volume = self.store.settings.notification_sounds.volume;
        crate::notify::play_sound(NotificationSound::Silent, Some(&path_text), volume);
        let message = self.tr().sound_custom_saved;
        self.toast(ToastKind::Success, message);
    }

    fn finish_sound_pick(&mut self, kind: NotificationKind, path: &Path) {
        if !path.is_file() {
            let message = self.tr().sound_custom_missing;
            self.toast(ToastKind::Error, message);
            return;
        }
        let path_text = match storage::store_custom_sound(path) {
            Ok(path) => path,
            Err(storage::StoreSoundError::TooLarge) => {
                let message = self.tr().sound_custom_too_large;
                self.toast(ToastKind::Error, message);
                return;
            }
            Err(storage::StoreSoundError::Unreadable) => {
                let message = self.tr().sound_custom_unreadable;
                self.toast(ToastKind::Error, message);
                return;
            }
        };
        let sound = {
            let (value, custom) = self.store.settings.notification_sounds.slot_mut(kind);
            *custom = Some(path_text.clone());
            *value
        };
        let volume = self.store.settings.notification_sounds.volume;
        crate::notify::play_sound(sound, Some(&path_text), volume);
        self.persist();
        let message = self.tr().sound_custom_saved;
        self.toast(ToastKind::Success, message);
    }

    fn start_calendar_fetch(&mut self, ctx: &Context) {
        if self.calendar_fetching {
            return;
        }
        let tr = self.tr();
        let url = self.calendar_url.trim().to_string();
        if url.is_empty() {
            self.toast(ToastKind::Info, tr.import_url_empty);
            return;
        }
        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://"))
            || url.chars().any(|c| c.is_whitespace())
        {
            self.toast(ToastKind::Error, tr.import_url_invalid);
            return;
        }
        let tx = self.calendar_tx.clone();
        let repaint_ctx = ctx.clone();
        self.calendar_fetching = true;
        let spawned = std::thread::Builder::new()
            .name("reminders-calendar-fetch".to_string())
            .spawn(move || {
                let result = match calendar::fetch_calendar(&url) {
                    Ok(text) => CalendarFetchResult::Done(text),
                    Err(err) => CalendarFetchResult::Failed(err),
                };
                let _ = tx.send(result);
                repaint_ctx.request_repaint();
            });
        if spawned.is_err() {
            self.calendar_fetching = false;
            self.toast(ToastKind::Error, tr.import_fetch_failed);
        }
    }

    fn process_calendar_fetch(&mut self) {
        while let Ok(result) = self.calendar_rx.try_recv() {
            self.calendar_fetching = false;
            match result {
                CalendarFetchResult::Done(text) => {
                    let tr = self.tr();
                    match calendar::parse_calendar_text(&text, tr) {
                        Ok(parsed) => {
                            self.calendar_url.clear();
                            self.queue_imported_calendar(parsed.name, parsed.events);
                        }
                        Err(err) => {
                            let message = tr.calendar_import_failed(&err);
                            self.toast(ToastKind::Error, message);
                        }
                    }
                }
                CalendarFetchResult::Failed(err) => {
                    let tr = self.tr();
                    let message = match err {
                        calendar::FetchError::InvalidUrl => tr.import_url_invalid,
                        calendar::FetchError::Network => tr.import_fetch_failed,
                        calendar::FetchError::TooLarge => tr.import_fetch_too_large,
                        calendar::FetchError::Empty => tr.import_fetch_empty,
                    };
                    self.toast(ToastKind::Error, message);
                }
            }
        }
    }

    fn process_calendar_due(&mut self, ctx: &Context) {
        let now_local = Local::now();
        let mut due_ids: Vec<Uuid> = Vec::new();
        for event in &mut self.store.calendar_events {
            if event.take_due(now_local) {
                due_ids.push(event.id);
            }
        }
        if due_ids.is_empty() {
            return;
        }
        let tr = self.tr();
        let delivery = self.store.settings.notification_delivery;
        let sounds = self.store.settings.notification_sounds.clone();
        let mut resolved_sound: Option<(NotificationSound, Option<String>)> = None;
        for id in due_ids {
            if delivery.includes_app() && !self.event_popups.contains(&id) {
                self.event_popups.push_back(id);
            }
            let info = self
                .store
                .calendar_events
                .iter()
                .find(|e| e.id == id)
                .map(|event| {
                    let custom = event
                        .sound_custom
                        .as_deref()
                        .map(str::trim)
                        .filter(|path| !path.is_empty())
                        .map(str::to_string);
                    let sound = match (event.sound, custom) {
                        (sound, Some(custom)) => (
                            sound
                                .unwrap_or(sounds.calendar)
                                .normalized_for(NotificationKind::Calendar),
                            Some(custom),
                        ),
                        (Some(sound), None) => {
                            (sound.normalized_for(NotificationKind::Calendar), None)
                        }
                        (None, None) => (sounds.calendar, sounds.calendar_custom.clone()),
                    };
                    (
                        event.title.clone(),
                        event.description.clone(),
                        event.image.clone(),
                        sound,
                    )
                });
            if let Some((title, description, image, sound)) = info {
                if resolved_sound.is_none() {
                    resolved_sound = Some(sound);
                }
                let body = if description.is_empty() {
                    tr.popup_calendar_badge.to_string()
                } else {
                    description
                };
                if delivery.includes_system() {
                    let _ = self.notifier.notify_message(
                        tr.notify_category_calendar,
                        &title,
                        &body,
                        image.as_deref(),
                        tr,
                    );
                }
                self.record_history(NotificationKind::Calendar, title, body, image, None);
            }
        }
        self.persist();
        if let Some((sound, custom)) = resolved_sound {
            crate::notify::play_sound(sound, custom.as_deref(), sounds.volume);
        }
        self.reveal_on_notify_if_enabled(ctx);
    }

    // ----- free games ---------------------------------------------------------

    fn start_free_games_fetch(&mut self, ctx: &Context, manual: bool) {
        if self.free_games_fetching {
            return;
        }
        let tx = self.free_games_tx.clone();
        let repaint_ctx = ctx.clone();
        self.free_games_fetching = true;
        self.free_games_manual = manual;
        self.free_games_last_attempt = Some(Instant::now());
        let spawned = std::thread::Builder::new()
            .name("reminders-free-games-fetch".to_string())
            .spawn(move || {
                let result = match freegames::fetch_games() {
                    Ok(games) => FreeGamesFetchResult::Done(games),
                    Err(_) => FreeGamesFetchResult::Failed,
                };
                let _ = tx.send(result);
                repaint_ctx.request_repaint();
            });
        if spawned.is_err() {
            self.free_games_fetching = false;
            self.free_games_manual = false;
            self.free_games_error = true;
            if manual {
                let message = self.tr().free_games_fetch_failed;
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn tick_free_games(&mut self, ctx: &Context) {
        if !self.store.settings.free_games.enabled || self.free_games_fetching {
            return;
        }
        let interval =
            freegames::poll_interval(self.store.settings.free_games.check_interval_minutes);
        let due = self
            .free_games_last_attempt
            .is_none_or(|at| at.elapsed() >= interval);
        if due {
            self.start_free_games_fetch(ctx, false);
        }
    }

    fn process_free_games(&mut self, ctx: &Context, now: DateTime<Utc>) {
        while let Ok(result) = self.free_games_rx.try_recv() {
            self.free_games_fetching = false;
            let manual = self.free_games_manual;
            self.free_games_manual = false;
            match result {
                FreeGamesFetchResult::Done(games) => {
                    self.free_games = games;
                    self.free_games_error = false;
                    self.free_games_last_checked = Some(now);
                    self.prune_game_images();
                    self.queue_game_images(ctx);
                    if self.store.settings.free_games.enabled {
                        let batch = freegames::collect_alerts(
                            &mut self.store.settings.free_games,
                            &self.free_games,
                            now,
                        );
                        if batch.baselined || !batch.new_alerts.is_empty() {
                            self.persist();
                        }
                        if !batch.new_alerts.is_empty() {
                            self.dispatch_free_game_alerts(ctx, batch.new_alerts);
                        }
                    }
                }
                FreeGamesFetchResult::Failed => {
                    self.free_games_error = true;
                    if manual {
                        let message = self.tr().free_games_fetch_failed;
                        self.toast(ToastKind::Error, message);
                    }
                }
            }
        }
    }

    fn queue_game_images(&mut self, ctx: &Context) {
        let requests: Vec<(String, String)> = self
            .free_games
            .iter()
            .filter_map(|game| {
                game.image_url
                    .as_ref()
                    .map(|url| (game.id.clone(), url.clone()))
            })
            .collect();
        for (id, url) in requests {
            self.request_game_image(ctx, &id, &url);
        }
    }

    fn request_game_image(&mut self, ctx: &Context, id: &str, url: &str) {
        if !freegames::is_safe_http_url(url)
            || self
                .game_images
                .get(id)
                .is_some_and(|(cached, _)| cached == url)
            || self.game_image_failed.contains(url)
            || self
                .game_image_pending
                .get(id)
                .is_some_and(|pending| pending == url)
        {
            return;
        }
        self.game_image_pending
            .insert(id.to_string(), url.to_string());
        self.game_image_queue
            .push_back((id.to_string(), url.to_string()));
        self.pump_game_image_queue(ctx);
    }

    /// Baixa a imagem de capa de um registro do histórico de notificações.
    fn request_history_image(&mut self, ctx: &Context, id: Uuid, url: &str) {
        if !freegames::is_safe_http_url(url) {
            return;
        }
        let key = history_image_key(id);
        if self
            .history_images
            .get(&key)
            .is_some_and(|(cached, _)| cached == url)
            || self.game_image_failed.contains(url)
            || self
                .game_image_pending
                .get(&key)
                .is_some_and(|pending| pending == url)
        {
            return;
        }
        self.game_image_pending.insert(key.clone(), url.to_string());
        self.game_image_queue.push_back((key, url.to_string()));
        self.pump_game_image_queue(ctx);
    }

    fn history_image_still_needed(&self, id: &str, url: &str) -> bool {
        self.store.notifications_history.iter().any(|record| {
            history_image_key(record.id) == id && record.image_url.as_deref() == Some(url)
        })
    }

    fn pump_game_image_queue(&mut self, ctx: &Context) {
        while self.game_image_in_flight < GAME_IMAGE_WORKERS {
            let Some((id, url)) = self.game_image_queue.pop_front() else {
                break;
            };
            if self.game_image_pending.get(&id) != Some(&url)
                || self.game_image_failed.contains(&url)
                || self
                    .game_images
                    .get(&id)
                    .is_some_and(|(cached, _)| cached == &url)
                || self
                    .history_images
                    .get(&id)
                    .is_some_and(|(cached, _)| cached == &url)
            {
                if self.game_image_pending.get(&id) == Some(&url) {
                    self.game_image_pending.remove(&id);
                }
                continue;
            }
            let tx = self.game_image_tx.clone();
            let repaint_ctx = ctx.clone();
            self.game_image_in_flight += 1;
            let worker_id = id.clone();
            let worker_url = url.clone();
            let spawned = std::thread::Builder::new()
                .name("reminders-free-games-image".to_string())
                .spawn(move || {
                    let result = match freegames::fetch_thumbnail(&worker_url) {
                        Ok(image) => GameImageResult::Done {
                            id: worker_id,
                            url: worker_url,
                            image,
                        },
                        Err(_) => GameImageResult::Failed {
                            id: worker_id,
                            url: worker_url,
                        },
                    };
                    let _ = tx.send(result);
                    repaint_ctx.request_repaint();
                });
            if spawned.is_err() {
                self.game_image_in_flight = self.game_image_in_flight.saturating_sub(1);
                self.game_image_pending.remove(&id);
                self.game_image_failed.insert(url);
            }
        }
    }

    fn process_game_images(&mut self, ctx: &Context) {
        while let Ok(result) = self.game_image_rx.try_recv() {
            self.game_image_in_flight = self.game_image_in_flight.saturating_sub(1);
            match result {
                GameImageResult::Done { id, url, image } => {
                    let is_current = self.game_image_pending.get(&id) == Some(&url);
                    if is_current {
                        self.game_image_pending.remove(&id);
                    }
                    let is_history = id.starts_with("history-");
                    let still_needed = if is_history {
                        self.history_image_still_needed(&id, &url)
                    } else {
                        self.free_games.iter().any(|game| {
                            game.id == id && game.image_url.as_deref() == Some(url.as_str())
                        })
                    };
                    if is_current && still_needed {
                        let texture = ctx.load_texture(
                            format!("notification-image-{id}"),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.game_image_failed.remove(&url);
                        if is_history {
                            self.history_images.insert(id, (url, texture));
                        } else {
                            self.game_images.insert(id, (url, texture));
                        }
                    }
                }
                GameImageResult::Failed { id, url } => {
                    if self.game_image_pending.get(&id) == Some(&url) {
                        self.game_image_pending.remove(&id);
                        let is_history = id.starts_with("history-");
                        let still_needed = if is_history {
                            self.history_image_still_needed(&id, &url)
                        } else {
                            self.free_games.iter().any(|game| {
                                game.id == id && game.image_url.as_deref() == Some(url.as_str())
                            })
                        };
                        if still_needed {
                            self.game_image_failed.insert(url);
                        }
                    }
                }
            }
        }
        self.pump_game_image_queue(ctx);
    }

    fn prune_game_images(&mut self) {
        let current: HashMap<String, String> = self
            .free_games
            .iter()
            .filter_map(|game| {
                game.image_url
                    .as_ref()
                    .map(|url| (game.id.clone(), url.clone()))
            })
            .collect();
        let history_current: HashMap<String, String> = self
            .store
            .notifications_history
            .iter()
            .filter_map(|record| {
                record
                    .image_url
                    .as_ref()
                    .map(|url| (history_image_key(record.id), url.clone()))
            })
            .collect();
        let matches = |map: &HashMap<String, String>, id: &str, url: &str| {
            map.get(id).is_some_and(|current_url| current_url == url)
        };
        self.game_images
            .retain(|id, value| matches(&current, id, &value.0));
        self.history_images
            .retain(|id, value| matches(&history_current, id, &value.0));
        self.game_image_pending
            .retain(|id, url| matches(&current, id, url) || matches(&history_current, id, url));
        self.game_image_queue
            .retain(|(id, url)| matches(&current, id, url) || matches(&history_current, id, url));
        self.game_image_failed.retain(|url| {
            current.values().any(|current_url| current_url == url)
                || history_current
                    .values()
                    .any(|current_url| current_url == url)
        });
    }

    fn dispatch_free_game_alerts(&mut self, ctx: &Context, alerts: Vec<FreeGame>) {
        let tr = self.tr();
        let delivery = self.store.settings.notification_delivery;
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let sounds = self.store.settings.notification_sounds.clone();
        let sound = sounds.free_game;
        let custom = sounds.free_game_custom.clone();
        let mut should_show = false;
        for game in alerts {
            if delivery.includes_app()
                && !self
                    .free_games_popups
                    .iter()
                    .any(|queued| queued.id == game.id)
            {
                self.free_games_popups.push_back(game.clone());
            }
            let ends = game
                .end_at
                .map(|end| tr.format_local_full_with(end, date_format, time_format));
            let category = tr.free_game_category_title();
            let title = tr.free_game_alert_title(&game.title);
            // A notificação mostra apenas a loja e a data de término.
            let body = tr.free_game_details_line(game.store, None, ends.as_deref());
            let image_url = game
                .image_url
                .as_deref()
                .filter(|url| freegames::is_safe_http_url(url));
            if delivery.includes_system() {
                let _ = self
                    .notifier
                    .notify_message(&category, &title, &body, image_url, tr);
            }
            let history_link = freegames::is_safe_http_url(&game.url).then(|| game.url.clone());
            self.record_history(
                NotificationKind::FreeGame,
                title,
                body,
                image_url.map(str::to_string),
                history_link,
            );
            self.dispatch_free_game_remote(ctx, &game);
            should_show = true;
        }
        if should_show {
            self.persist();
            crate::notify::play_sound(sound, custom.as_deref(), sounds.volume);
            self.reveal_on_notify_if_enabled(ctx);
        }
    }

    fn dispatch_free_game_remote(&mut self, ctx: &Context, game: &FreeGame) {
        let settings = self.store.settings.remote.clone();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let tr = self.tr();
        let ends = game
            .end_at
            .map(|end| tr.format_local_full_with(end, date_format, time_format));
        let text = tr.free_game_remote_text(
            &game.title,
            game.store,
            game.worth.as_deref(),
            ends.as_deref(),
            &game.url,
        );
        for channel in Channel::ALL {
            let ready = match channel {
                Channel::Telegram => settings.telegram.is_ready(),
                Channel::Discord => settings.discord.is_ready(),
            };
            if !ready {
                continue;
            }
            let tx = self.remote_tx.clone();
            let repaint_ctx = ctx.clone();
            let text = text.clone();
            let settings = settings.clone();
            self.remote_testing[channel.index()] = true;
            let spawned = std::thread::Builder::new()
                .name(format!("reminders-free-games-remote-{}", channel.index()))
                .spawn(move || {
                    let result = match channel {
                        Channel::Telegram => remote::send_telegram(&settings.telegram, &text),
                        Channel::Discord => remote::send_discord(&settings.discord, &text),
                    };
                    let _ = tx.send(RemoteEvent::Delivery { channel, result });
                    repaint_ctx.request_repaint();
                });
            if spawned.is_err() {
                self.remote_testing[channel.index()] = false;
                let message = tr.remote_delivery_failed(channel.label(tr), "thread error");
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn apply_free_games_enabled(&mut self, ctx: &Context, enabled: bool) {
        if self.store.settings.free_games.enabled == enabled {
            return;
        }
        self.store.settings.free_games.enabled = enabled;
        if enabled {
            self.store.settings.free_games.initialized = false;
            self.free_games_last_attempt = None;
        } else {
            self.free_games_popups.clear();
        }
        self.persist();
        let tr = self.tr();
        if enabled {
            self.toast(ToastKind::Success, tr.free_games_alerts_on);
            if !self.free_games_fetching {
                self.start_free_games_fetch(ctx, false);
            }
        } else {
            self.toast(ToastKind::Info, tr.free_games_alerts_off);
        }
    }

    fn check_reminder(&mut self, id: Uuid) {
        let now = self.now;
        let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) else {
            return;
        };
        reminder.check(now);
        let completed = reminder.is_completed();
        let title = reminder.title.clone();
        let next_due = reminder.next_due();
        self.reminder_popups.retain(|queued| queued.id != id);
        #[cfg(target_os = "android")]
        crate::android::cancel_notification(&id.to_string());
        self.persist();
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let message = if completed {
            tr.completed_toast(&title)
        } else {
            tr.checked_toast(
                &title,
                &tr.format_local_full_with(next_due, date_format, time_format),
            )
        };
        self.toast(ToastKind::Success, message);
    }

    fn toggle_active(&mut self, id: Uuid) {
        let now = self.now;
        let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) else {
            return;
        };
        reminder.active = !reminder.active;
        let active = reminder.active;
        let title = reminder.title.clone();
        let next_due = reminder.next_due();
        let due_now = reminder.is_due(now);
        self.persist();
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        if active {
            let message = if due_now {
                tr.resumed_due(&title)
            } else {
                tr.resumed(
                    &title,
                    &tr.format_local_full_with(next_due, date_format, time_format),
                )
            };
            self.toast(ToastKind::Info, message);
        } else {
            let message = tr.paused_toast(&title);
            self.toast(ToastKind::Info, message);
        }
    }

    fn delete_reminder(&mut self, id: Uuid) {
        let Some(position) = self.store.reminders.iter().position(|r| r.id == id) else {
            return;
        };
        let removed = self.store.reminders.remove(position);
        self.reminder_popups.retain(|queued| queued.id != id);
        #[cfg(target_os = "android")]
        crate::android::cancel_notification(&id.to_string());
        self.persist();
        let message = self.tr().deleted_toast(&removed.title);
        self.toast(ToastKind::Info, message);
    }

    fn open_link(&mut self, link: &str) {
        let url = link_url(link);
        if let Err(err) = open_external(&url) {
            let message = self.tr().open_link_failed(&err);
            self.toast(ToastKind::Error, message);
        }
    }

    // ----- notificações remotas ----------------------------------------------

    fn spawn_remote_test(&mut self, ctx: &Context, channel: Channel) {
        let settings = self.store.settings.remote.clone();
        let text = self.tr().test_message.to_string();
        let tx = self.remote_tx.clone();
        let repaint_ctx = ctx.clone();
        self.remote_testing[channel.index()] = true;
        self.remote_status[channel.index()] = None;
        let spawned = std::thread::Builder::new()
            .name(format!("reminders-remote-test-{}", channel.index()))
            .spawn(move || {
                let result = match channel {
                    Channel::Telegram => remote::send_telegram(&settings.telegram, &text),
                    Channel::Discord => remote::send_discord(&settings.discord, &text),
                };
                let _ = tx.send(RemoteEvent::Test { channel, result });
                repaint_ctx.request_repaint();
            });
        if spawned.is_err() {
            self.remote_testing[channel.index()] = false;
            self.remote_status[channel.index()] = Some(Err("thread error".to_string()));
        }
    }

    fn dispatch_remote(&mut self, ctx: &Context, item: &Fired) {
        let settings = self.store.settings.remote.clone();
        let tr = self.tr();
        let mut text = format!("⏰ {}\n\n{}", item.title, item.body);
        if !item.notes.is_empty() {
            text.push_str("\n\n");
            text.push_str(&item.notes);
        }
        if !item.link.is_empty() {
            text.push_str("\n\n🔗 ");
            text.push_str(&item.link);
        }
        for channel in Channel::ALL {
            let ready = match channel {
                Channel::Telegram => settings.telegram.is_ready(),
                Channel::Discord => settings.discord.is_ready(),
            };
            if !ready {
                continue;
            }
            let tx = self.remote_tx.clone();
            let repaint_ctx = ctx.clone();
            let text = text.clone();
            let settings = settings.clone();
            self.remote_testing[channel.index()] = true;
            let spawned = std::thread::Builder::new()
                .name(format!("reminders-remote-{}", channel.index()))
                .spawn(move || {
                    let result = match channel {
                        Channel::Telegram => remote::send_telegram(&settings.telegram, &text),
                        Channel::Discord => remote::send_discord(&settings.discord, &text),
                    };
                    let _ = tx.send(RemoteEvent::Delivery { channel, result });
                    repaint_ctx.request_repaint();
                });
            if spawned.is_err() {
                self.remote_testing[channel.index()] = false;
                let message = tr.remote_delivery_failed(channel.label(tr), "thread error");
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn process_remote_events(&mut self) {
        while let Ok(event) = self.remote_rx.try_recv() {
            match event {
                RemoteEvent::Test { channel, result } => {
                    self.remote_testing[channel.index()] = false;
                    match &result {
                        Ok(()) => {
                            let message = self.tr().status_ok;
                            self.toast(ToastKind::Success, message);
                        }
                        Err(err) => {
                            let message = self.tr().status_failed(err);
                            self.toast(ToastKind::Error, message);
                        }
                    }
                    self.remote_status[channel.index()] = Some(result);
                }
                RemoteEvent::Delivery { channel, result } => {
                    self.remote_testing[channel.index()] = false;
                    if let Err(err) = &result {
                        let tr = self.tr();
                        let message = tr.remote_delivery_failed(channel.label(tr), err);
                        self.toast(ToastKind::Error, message);
                    }
                    self.remote_status[channel.index()] = Some(result);
                }
            }
        }
    }

    // ----- lógica periódica ---------------------------------------------------

    fn process_due(&mut self, ctx: &Context, now: DateTime<Utc>) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let mut fired: Vec<Fired> = Vec::new();
        for reminder in &mut self.store.reminders {
            if let Some(seq) = reminder.take_due_notification(now) {
                let total = reminder.notifications_per_cycle();
                let due = reminder.next_due();
                let due_text = tr.format_local_full_with(due, date_format, time_format);
                let body = tr.due_body(&due_text, seq, total);
                fired.push(Fired {
                    id: reminder.id,
                    title: reminder.title.clone(),
                    body,
                    notes: reminder.notes.clone(),
                    link: reminder.link.clone(),
                    seq,
                });
            }
        }

        if fired.is_empty() {
            return;
        }

        let delivery = self.store.settings.notification_delivery;
        let sounds = self.store.settings.notification_sounds.clone();
        let sound = sounds.reminder;
        let custom = sounds.reminder_custom.clone();
        let mut fired_any = false;
        for item in fired {
            fired_any = true;
            if delivery.includes_app()
                && !self
                    .reminder_popups
                    .iter()
                    .any(|queued| queued.id == item.id && queued.seq == item.seq)
            {
                self.reminder_popups.push_back(item.clone());
            }

            if delivery.includes_system() {
                let tx = self.action_tx.clone();
                let repaint_ctx = ctx.clone();
                let callback: ActionCallback = Arc::new(move |action| {
                    let _ = tx.send(action);
                    repaint_ctx.request_repaint();
                });

                if let Err(err) = self.notifier.notify(
                    item.id,
                    tr.notify_category_reminder,
                    &item.title,
                    &item.body,
                    callback,
                    tr,
                ) {
                    let message = tr.notify_failed(&err);
                    self.toast(ToastKind::Error, message);
                }
            }

            let history_body = if item.notes.trim().is_empty() {
                item.body.clone()
            } else {
                format!("{}\n{}", item.body, item.notes)
            };
            let history_link = if item.link.trim().is_empty() {
                None
            } else {
                Some(item.link.clone())
            };
            self.record_history(
                NotificationKind::Reminder,
                item.title.clone(),
                history_body,
                None,
                history_link,
            );

            self.dispatch_remote(ctx, &item);
        }
        self.persist();
        if fired_any {
            crate::notify::play_sound(sound, custom.as_deref(), sounds.volume);
            self.reveal_on_notify_if_enabled(ctx);
        }
    }

    fn expire_toasts(&mut self) {
        self.toasts
            .retain(|toast| toast.created.elapsed() < toast.kind.lifetime());
    }

    // ----- backups ------------------------------------------------------------

    fn begin_export(&mut self, scope: storage::BackupScope) {
        if matches!(scope, storage::BackupScope::Calendar) {
            self.open_calendar_export_picker();
            return;
        }
        let tr = self.tr();
        let has_items = match scope {
            storage::BackupScope::Everything => {
                !self.store.reminders.is_empty() || !self.store.calendar_events.is_empty()
            }
            storage::BackupScope::Calendar => !self.store.calendar_events.is_empty(),
            storage::BackupScope::Reminders => !self.store.reminders.is_empty(),
        };
        if !has_items {
            let message = match scope {
                storage::BackupScope::Everything => tr.nothing_to_export,
                storage::BackupScope::Calendar => tr.no_events_to_export,
                storage::BackupScope::Reminders => tr.nothing_to_export_reminders,
            };
            self.toast(ToastKind::Info, message);
            return;
        }
        let prefix = match scope {
            storage::BackupScope::Everything => "memori-backup",
            storage::BackupScope::Calendar => "memori-calendar",
            storage::BackupScope::Reminders => "memori-reminders",
        };
        let name = format!("{prefix}-{}.json", Local::now().format("%Y-%m-%d"));
        #[cfg(not(target_os = "android"))]
        {
            let dialog = FileDialog::new()
                .id(Id::unique("reminders-file-dialog"))
                .default_size([900.0, 620.0])
                .min_size([680.0, 460.0])
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .title(tr.export_dialog_title)
                .default_file_name(&name)
                .add_file_filter_extensions(tr.backup_filter_name, vec!["json"])
                .default_file_filter(tr.backup_filter_name)
                .add_save_extension(tr.json_file_type, "json")
                .default_save_extension(tr.json_file_type)
                .labels(file_dialog_labels(tr));
            self.file_dialog = Some(dialog);
            self.dialog_mode = Some(DialogMode::Export(scope));
            if let Some(dialog) = self.file_dialog.as_mut() {
                dialog.save_file();
            }
        }
        #[cfg(target_os = "android")]
        {
            self.mobile_menu_open = false;
            let temp = android_temp_path(&name);
            match storage::export_backup(&self.store, &temp, scope) {
                Ok(_) => {
                    self.android_save(DialogMode::Export(scope), &name, "application/json", temp)
                }
                Err(err) => {
                    let _ = std::fs::remove_file(&temp);
                    let message = tr.export_failed(&err);
                    self.toast(ToastKind::Error, message);
                }
            }
        }
    }

    fn begin_import(&mut self, scope: storage::BackupScope) {
        let tr = self.tr();
        #[cfg(not(target_os = "android"))]
        {
            let dialog = FileDialog::new()
                .id(Id::unique("reminders-file-dialog"))
                .default_size([900.0, 620.0])
                .min_size([680.0, 460.0])
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .title(tr.import_dialog_title)
                .add_file_filter_extensions(tr.backup_filter_name, vec!["json"])
                .default_file_filter(tr.backup_filter_name)
                .labels(file_dialog_labels(tr));
            self.file_dialog = Some(dialog);
            self.dialog_mode = Some(DialogMode::Import(scope));
            if let Some(dialog) = self.file_dialog.as_mut() {
                dialog.pick_file();
            }
        }
        #[cfg(target_os = "android")]
        {
            let _ = tr;
            self.mobile_menu_open = false;
            self.android_pick(DialogMode::Import(scope), "*/*");
        }
    }

    fn finish_export(&mut self, path: &Path, scope: storage::BackupScope) {
        let tr = self.tr();
        match storage::export_backup(&self.store, path, scope) {
            Ok(counts) => {
                let count_text = backup_scope_counts(&tr, scope, counts.reminders, counts.events);
                let message = tr.export_done(&count_text, &path.display().to_string());
                self.toast(ToastKind::Success, message);
            }
            Err(err) => {
                let message = tr.export_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_import(&mut self, path: &Path, scope: storage::BackupScope) {
        let tr = self.tr();
        match storage::import_backup(path, tr) {
            Ok(mut imported) => {
                let file_empty =
                    imported.reminders.is_empty() && imported.calendar_events.is_empty();
                if !scope.includes_reminders() {
                    imported.reminders.clear();
                }
                if !scope.includes_calendar() {
                    imported.calendar_events.clear();
                }
                if file_empty {
                    self.toast(ToastKind::Info, tr.import_empty_file);
                } else if imported.reminders.is_empty() && imported.calendar_events.is_empty() {
                    self.toast(ToastKind::Info, tr.import_empty_scope);
                } else {
                    let reminder_sound = if scope.includes_reminders() {
                        imported.notification_sounds.reminder
                    } else {
                        None
                    };
                    let calendar_sound = if scope.includes_calendar() {
                        imported.notification_sounds.calendar
                    } else {
                        None
                    };
                    self.pending_import = Some(PendingImport {
                        path: path.to_path_buf(),
                        scope,
                        reminders: imported.reminders,
                        calendar_events: imported.calendar_events,
                        reminder_sound,
                        calendar_sound,
                    });
                }
            }
            Err(err) => {
                let message = tr.import_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    /// Aplica os áudios próprios de lembrete/calendário trazidos pelo backup.
    /// Na mesclagem, só preenche se ainda não houver um áudio válido; na
    /// substituição, usa o do backup quando presente.
    fn apply_imported_sounds(
        &mut self,
        reminder_sound: Option<String>,
        calendar_sound: Option<String>,
        replace: bool,
    ) {
        let sounds = &mut self.store.settings.notification_sounds;
        let apply = |slot: &mut Option<String>, incoming: Option<String>, replace: bool| {
            let Some(path) = incoming else {
                return;
            };
            let has_valid_current = slot
                .as_deref()
                .map(str::trim)
                .filter(|current| !current.is_empty())
                .is_some_and(|current| Path::new(current).is_file());
            if replace || !has_valid_current {
                *slot = Some(path);
            }
        };
        apply(&mut sounds.reminder_custom, reminder_sound, replace);
        apply(&mut sounds.calendar_custom, calendar_sound, replace);
    }

    fn apply_import_merge(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let PendingImport {
            scope,
            reminders,
            calendar_events,
            reminder_sound,
            calendar_sound,
            ..
        } = pending;
        let (added_reminders, skipped_reminders) =
            storage::merge_reminders(&mut self.store.reminders, reminders);
        let (added_events, skipped_events) =
            storage::merge_calendar_events(&mut self.store.calendar_events, calendar_events);
        self.apply_imported_sounds(reminder_sound, calendar_sound, false);
        self.persist();
        let tr = self.tr();
        let added_text = backup_scope_counts(&tr, scope, added_reminders, added_events);
        let skipped_text = (skipped_reminders + skipped_events > 0)
            .then(|| tr.skipped_summary(skipped_reminders, skipped_events));
        let message = tr.import_merged(&added_text, skipped_text.as_deref());
        self.toast(ToastKind::Success, message);
    }

    fn apply_import_replace(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let PendingImport {
            scope,
            reminders,
            calendar_events,
            reminder_sound,
            calendar_sound,
            ..
        } = pending;
        let reminder_count = reminders.len();
        let events_count = calendar_events.len();
        if scope.includes_reminders() {
            self.store.reminders = reminders;
        }
        if scope.includes_calendar() {
            self.store.calendar_events = calendar_events;
        }
        self.apply_imported_sounds(reminder_sound, calendar_sound, true);
        self.persist();
        let tr = self.tr();
        let count_text = backup_scope_counts(&tr, scope, reminder_count, events_count);
        let message = tr.import_replaced(&count_text);
        self.toast(ToastKind::Success, message);
    }

    // ----- editor -------------------------------------------------------------

    fn submit_editor(&mut self) {
        let now = self.now;

        let tr = self.tr();
        let prepared = {
            let Some(editor) = self.editor.as_mut() else {
                return;
            };
            let title = editor.title.trim().to_string();
            if title.is_empty() {
                editor.error = Some(tr.error_title_required.to_string());
                return;
            }
            let link = match normalize_link(&editor.link, tr) {
                Ok(link) => link,
                Err(message) => {
                    editor.error = Some(message);
                    return;
                }
            };
            let notes = editor.notes.trim().to_string();
            let interval_value = editor.interval_value.clamp(1, 9999);
            let interval_unit = editor.interval_unit;
            let one_time = editor.one_time;
            let (repeat_every, repeat_max) = if one_time {
                (0, 0)
            } else if editor.repeat_enabled {
                (
                    editor.repeat_every_minutes.clamp(1, 43_200),
                    editor.repeat_extra.clamp(1, 100),
                )
            } else {
                (0, 0)
            };
            editor.error = None;
            (
                editor.target,
                title,
                notes,
                link,
                interval_value,
                interval_unit,
                one_time,
                repeat_every,
                repeat_max,
            )
        };

        let (
            target,
            title,
            notes,
            link,
            interval_value,
            interval_unit,
            one_time,
            repeat_every,
            repeat_max,
        ) = prepared;

        let mut toast_message: Option<String> = None;

        match target {
            EditorTarget::New => {
                let reminder = Reminder::new(
                    title.clone(),
                    notes,
                    link,
                    interval_value,
                    interval_unit,
                    repeat_every,
                    repeat_max,
                    now,
                )
                .with_one_time(one_time);
                let next_due = reminder.next_due();
                self.store.reminders.push(reminder);
                let date_format = self.store.settings.date_format;
                let time_format = self.store.settings.time_format;
                toast_message = Some(tr.created_toast(
                    &title,
                    &tr.format_local_full_with(next_due, date_format, time_format),
                ));
            }
            EditorTarget::Existing(id) => {
                if let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) {
                    let schedule_changed = reminder.interval_value != interval_value
                        || reminder.interval_unit != interval_unit
                        || reminder.one_time != one_time
                        || reminder.repeat_every_minutes != repeat_every
                        || reminder.repeat_max != repeat_max;
                    reminder.title = title.clone();
                    reminder.notes = notes;
                    reminder.link = link;
                    reminder.interval_value = interval_value;
                    reminder.interval_unit = interval_unit;
                    reminder.one_time = one_time;
                    reminder.repeat_every_minutes = repeat_every;
                    reminder.repeat_max = repeat_max;
                    if schedule_changed {
                        reminder.notified = 0;
                        reminder.next_notification_at = None;
                        if reminder.one_time && !reminder.active {
                            reminder.active = true;
                        }
                    }
                    toast_message = Some(tr.updated_toast(&title));
                }
            }
        }

        self.editor = None;
        if let Some(id) = self
            .store
            .reminders
            .iter()
            .find(|r| r.title == title)
            .map(|r| r.id)
        {
            let visible = self
                .store
                .reminders
                .iter()
                .find(|r| r.id == id)
                .map(|r| self.filter.matches(r, now))
                .unwrap_or(true);
            if !visible {
                self.filter = Filter::All;
            }
        }
        self.persist();
        if let Some(message) = toast_message {
            self.toast(ToastKind::Success, message);
        }
    }

    // ----- configurações ------------------------------------------------------

    fn apply_autostart(&mut self, enabled: bool) {
        match autostart::set_enabled(enabled) {
            Ok(()) => {
                self.autostart_enabled = autostart::is_enabled();
                self.store.settings.autostart = enabled;
                self.persist();
                let tr = self.tr();
                if enabled {
                    self.toast(ToastKind::Success, tr.autostart_on);
                } else {
                    self.toast(ToastKind::Info, tr.autostart_off);
                }
            }
            Err(err) => {
                self.autostart_enabled = autostart::is_enabled();
                self.store.settings.autostart = self.autostart_enabled;
                self.persist();
                let message = self.tr().autostart_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn apply_close_to_tray(&mut self, enabled: bool) {
        self.store.settings.close_to_tray = enabled;
        self.persist();
        let tr = self.tr();
        let message = if enabled {
            tr.close_to_tray_on
        } else {
            tr.close_to_tray_off
        };
        self.toast(ToastKind::Info, message);
    }

    fn apply_language(&mut self, ctx: &Context, language: Language) {
        if self.store.settings.language == language {
            return;
        }
        self.store.settings.language = language;
        self.persist();
        self.builtin_packs = calendar::builtin_packs(language);
        self.rebuild_tray(ctx);
    }

    fn apply_theme(&mut self, ctx: &Context, mode: ThemeMode) {
        if self.store.settings.theme == mode {
            return;
        }
        self.store.settings.theme = mode;
        self.persist();
        theme::apply(ctx, mode);
        ctx.request_repaint();
    }
}

// ---------------------------------------------------------------------------
// eframe::App
// ---------------------------------------------------------------------------

impl eframe::App for RemindersApp {
    fn raw_input_hook(&mut self, ctx: &Context, raw_input: &mut egui::RawInput) {
        #[cfg(target_os = "android")]
        {
            let (left, top, right, bottom) = crate::android::safe_area_insets_px();
            let ppp = raw_input
                .viewports
                .get(&egui::ViewportId::ROOT)
                .and_then(|viewport| viewport.native_pixels_per_point)
                .filter(|ppp| *ppp > 0.1)
                .unwrap_or_else(|| ctx.pixels_per_point().max(0.1));
            raw_input.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 {
                left: left as f32 / ppp,
                right: right as f32 / ppp,
                top: top as f32 / ppp,
                bottom: bottom as f32 / ppp,
            }));
        }
        #[cfg(not(target_os = "android"))]
        let _ = (ctx, raw_input);
    }

    fn logic(&mut self, ctx: &Context, _frame: &mut Frame) {
        let now = Utc::now();
        self.now = now;

        if self.start_hidden {
            self.start_hidden = false;
            if self.tray.is_some() {
                // O eframe mostra a janela depois de pintar o primeiro quadro e só então
                // processa os comandos de viewport; esconder aqui evita que ela apareça.
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            }
        }

        // Comandos vindos do menu da bandeja.
        let tray_commands = self.tray.as_ref().map(|t| t.poll()).unwrap_or_default();
        for command in tray_commands {
            match command {
                TrayCommand::Open => self.show_window(ctx),
                TrayCommand::New => {
                    self.show_window(ctx);
                    self.view = View::Reminders;
                    self.open_new_editor();
                }
                TrayCommand::NewEvent => {
                    self.show_window(ctx);
                    self.view = View::Calendar;
                    self.open_new_event_editor(self.selected_date);
                }
                TrayCommand::Quit => {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }

        // Ações clicadas diretamente nas notificações do sistema.
        while let Ok(action) = self.action_rx.try_recv() {
            self.handle_notify_action(ctx, action);
        }
        #[cfg(target_os = "android")]
        while let Some(action) = crate::android::take_action() {
            self.handle_notify_action(ctx, action);
        }
        #[cfg(target_os = "android")]
        self.android_poll_dialog();

        self.process_remote_events();
        self.process_calendar_fetch();
        self.process_free_games(ctx, self.now);
        self.process_game_images(ctx);

        // Fechar a janela: esconde na bandeja ou encerra de verdade.
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.allow_close && self.store.settings.close_to_tray && self.tray.is_some() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                if !self.store.settings.tray_hint_shown {
                    self.store.settings.tray_hint_shown = true;
                    let tr = self.tr();
                    let _ = self.notifier.notify_message(
                        tr.notify_category_info,
                        tr.tray_hint_title,
                        tr.tray_hint_body,
                        None,
                        tr,
                    );
                    self.persist();
                }
            } else if self.allow_close || !self.store.settings.close_to_tray {
                // Encerrando de verdade: garante que nada se perca.
                let _ = storage::save(&self.data_path, &self.store);
            }
        }

        self.tick_free_games(ctx);
        self.process_due(ctx, self.now);
        self.process_calendar_due(ctx);
        self.sync_notification_indicators(ctx);
        self.expire_toasts();
        let tick_interval = self.sync_tick_interval(self.now);
        ctx.request_repaint_after(tick_interval);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        self.now = Utc::now();
        let ctx = ui.ctx().clone();
        let safe_rect = ctx.content_rect();
        let mobile_now = is_mobile_ui(&ctx);
        if !mobile_now {
            self.mobile_menu_open = false;
        }

        // O egui entrega o root_ui cobrindo a viewport inteira (inclusive
        // atrás das barras do sistema). Pintamos o fundo em toda a tela e
        // restringimos painéis e conteúdo ao retângulo seguro.
        ui.painter().rect_filled(ui.max_rect(), 0.0, theme::p().bg);
        let mut safe_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(safe_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        if mobile_now {
            egui::Panel::top("mobile-topbar")
                .exact_size(52.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(theme::p().sidebar)
                        .inner_margin(Margin::symmetric(12, 8))
                        .stroke(Stroke::new(1.0, theme::p().border)),
                )
                .show(&mut safe_ui, |ui| self.mobile_topbar(ui));
        } else {
            egui::Panel::left("sidebar-panel")
                .exact_size(286.0)
                .resizable(false)
                .show_separator_line(true)
                .frame(
                    egui::Frame::new()
                        .fill(theme::p().sidebar)
                        .inner_margin(Margin::symmetric(18, 20)),
                )
                .show(&mut safe_ui, |ui| self.sidebar(ui));
        }

        let mobile_margin = if mobile_now {
            Margin {
                left: 14,
                right: 14,
                top: 14,
                bottom: 14,
            }
        } else {
            Margin {
                left: 32,
                right: 32,
                top: 26,
                bottom: 22,
            }
        };
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::p().bg)
                    .inner_margin(mobile_margin),
            )
            .show(&mut safe_ui, |ui| self.main_area(ui));

        if mobile_now && self.mobile_menu_open {
            self.mobile_drawer_ui(&ctx);
        }

        self.editor_modal(&ctx);
        self.event_editor_modal(&ctx);
        self.confirm_delete_modal(&ctx);
        self.confirm_delete_event_modal(&ctx);
        self.confirm_remove_pack_modal(&ctx);
        self.confirm_clear_history_modal(&ctx);
        self.pending_import_modal(&ctx);
        self.pending_event_import_modal(&ctx);
        self.calendar_export_picker_modal(&ctx);
        self.free_games_online_modal(&ctx);
        self.free_games_last_checked_modal(&ctx);
        self.settings_modal(&ctx);
        #[cfg(not(target_os = "android"))]
        self.confirm_disable_startup_modal(&ctx);
        self.multi_popup_modal(&ctx);
        self.event_popup_modal(&ctx);
        self.reminder_popup_modal(&ctx);
        self.free_game_popup_modal(&ctx);
        #[cfg(not(target_os = "android"))]
        self.file_dialog_ui(&ctx);
        self.image_preview_modal(&ctx);
        self.toasts_ui(&ctx);

        self.expire_toasts();
        self.sync_notification_indicators(&ctx);
    }
}

// ---------------------------------------------------------------------------
// Barra lateral
// ---------------------------------------------------------------------------

impl RemindersApp {
    fn mobile_topbar(&mut self, ui: &mut Ui) {
        let tr = self.tr();
        let telegram_icon = self.channel_icons.telegram.clone();
        let discord_icon = self.channel_icons.discord.clone();
        let telegram_ready = self.store.settings.remote.telegram.is_ready();
        let discord_ready = self.store.settings.remote.discord.is_ready();
        let mut open_remote_settings = false;
        ui.horizontal_centered(|ui| {
            if mobile_menu_button(ui) {
                self.mobile_menu_open = !self.mobile_menu_open;
            }
            ui.add_space(4.0);
            if let Some(texture) = self.icon_texture.clone() {
                widgets::app_mark_framed(
                    ui,
                    &texture,
                    30.0,
                    theme::p().surface_3,
                    Some(theme::p().border_strong),
                );
            }
            ui.add_space(2.0);
            ui.label(
                RichText::new("Memori")
                    .font(theme::semibold(17.0))
                    .color(theme::p().text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let discord_tip = tr.remote_status_tooltip(tr.discord_title, discord_ready);
                if remote_status_button(ui, discord_icon.as_ref(), discord_ready, &discord_tip)
                    .clicked()
                {
                    open_remote_settings = true;
                }
                let telegram_tip = tr.remote_status_tooltip(tr.telegram_title, telegram_ready);
                if remote_status_button(ui, telegram_icon.as_ref(), telegram_ready, &telegram_tip)
                    .clicked()
                {
                    open_remote_settings = true;
                }
            });
        });
        if open_remote_settings {
            self.settings_open = true;
            self.settings_tab = SettingsTab::Reminders;
            self.mobile_menu_open = false;
        }
    }

    fn mobile_drawer_ui(&mut self, ctx: &Context) {
        let screen = ctx.content_rect();
        let top = screen.top() + 52.0;
        let height = (screen.height() - 52.0).max(120.0);
        let drawer_w = (screen.width() * 0.84)
            .clamp(250.0, 330.0)
            .min((screen.width() - 20.0).max(200.0));
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));

        let backdrop = egui::Area::new(Id::unique("mobile-backdrop"))
            .order(Order::Foreground)
            .fixed_pos(pos2(screen.left(), top))
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(vec2(screen.width(), height), Sense::click());
                let alpha = if theme::p().dark { 150 } else { 90 };
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(alpha));
                response
            });
        if backdrop.inner.clicked() {
            if let Some(pos) = backdrop.inner.interact_pointer_pos() {
                if pos.x > screen.left() + drawer_w {
                    close = true;
                }
            }
        }

        let view_before = self.view;
        let filter_before = self.filter;
        let settings_before = self.settings_open;
        let content_w = drawer_w - 36.0;
        let content_h = (height - 40.0).max(140.0);
        egui::Area::new(Id::unique("mobile-drawer"))
            .order(Order::Foreground)
            .fixed_pos(pos2(screen.left(), top))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::p().sidebar)
                    .inner_margin(Margin::symmetric(18, 20))
                    .stroke(Stroke::new(1.0, theme::p().border))
                    .show(ui, |ui| {
                        ui.allocate_ui_with_layout(
                            vec2(content_w, content_h),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_min_size(vec2(content_w, content_h));
                                ui.set_max_size(vec2(content_w, content_h));
                                self.sidebar(ui);
                            },
                        );
                    });
            });

        if close
            || self.view != view_before
            || self.filter != filter_before
            || (!settings_before && self.settings_open)
        {
            self.mobile_menu_open = false;
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let tr = self.tr();
        let short_sidebar = ui.available_height() < 500.0;
        let telegram_icon = self.channel_icons.telegram.clone();
        let discord_icon = self.channel_icons.discord.clone();
        let telegram_ready = self.store.settings.remote.telegram.is_ready();
        let discord_ready = self.store.settings.remote.discord.is_ready();
        let mut menu_import: Option<storage::BackupScope> = None;
        let mut menu_export: Option<storage::BackupScope> = None;

        egui::Panel::bottom("sidebar-footer")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::p().sidebar)
                    .inner_margin(Margin {
                        left: 0,
                        right: 0,
                        top: 8,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        RichText::new(tr.remote_indicators_label)
                            .font(theme::medium(11.5))
                            .color(theme::p().muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let discord_tip = tr.remote_status_tooltip(tr.discord_title, discord_ready);
                        if remote_status_button(
                            ui,
                            discord_icon.as_ref(),
                            discord_ready,
                            &discord_tip,
                        )
                        .clicked()
                        {
                            self.settings_open = true;
                            self.settings_tab = SettingsTab::Reminders;
                            self.mobile_menu_open = false;
                        }
                        let telegram_tip =
                            tr.remote_status_tooltip(tr.telegram_title, telegram_ready);
                        if remote_status_button(
                            ui,
                            telegram_icon.as_ref(),
                            telegram_ready,
                            &telegram_tip,
                        )
                        .clicked()
                        {
                            self.settings_open = true;
                            self.settings_tab = SettingsTab::Reminders;
                            self.mobile_menu_open = false;
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let dots_size = 36.0;
                    let settings_width = (ui.available_width() - dots_size - 6.0).max(80.0);
                    let settings_clicked = ui
                        .allocate_ui_with_layout(
                            vec2(settings_width, 36.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_width(settings_width);
                                widgets::button_full(
                                    ui,
                                    &format!("⚙  {}", tr.settings),
                                    ButtonKind::Secondary,
                                    36.0,
                                )
                                .clicked()
                            },
                        )
                        .inner;
                    if settings_clicked {
                        self.settings_open = true;
                        self.settings_tab = SettingsTab::All;
                        self.mobile_menu_open = false;
                    }
                    let dots = widgets::three_dots_button(ui, ButtonKind::Secondary, dots_size)
                        .on_hover_text(tr.menu_more_actions);
                    let menu_frame = sidebar_group_popup_frame(ui);
                    let menu_close_behavior = if cfg!(target_os = "android") {
                        egui::PopupCloseBehavior::CloseOnClickOutside
                    } else {
                        egui::PopupCloseBehavior::CloseOnClick
                    };
                    egui::Popup::menu(&dots)
                        .align(egui::RectAlign::TOP_END)
                        .gap(6.0)
                        .close_behavior(menu_close_behavior)
                        .frame(menu_frame)
                        .width(188.0)
                        .show(|ui| {
                            ui.set_min_width(174.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let import_item = widgets::nav_sub_item(
                                ui,
                                tr.menu_import,
                                None,
                                false,
                                NavTone::Neutral,
                            );
                            #[cfg(not(target_os = "android"))]
                            if import_item.clicked() {
                                menu_import = Some(storage::BackupScope::Everything);
                                ui.close();
                            }
                            if let Some(scope) = backup_scope_menu(
                                ui,
                                &import_item,
                                tr,
                                egui::RectAlign::RIGHT_START,
                                6.0,
                                250.0,
                            ) {
                                menu_import = Some(scope);
                                ui.close();
                            }
                            let export_item = widgets::nav_sub_item(
                                ui,
                                tr.menu_export,
                                None,
                                false,
                                NavTone::Neutral,
                            );
                            #[cfg(not(target_os = "android"))]
                            if export_item.clicked() {
                                menu_export = Some(storage::BackupScope::Everything);
                                ui.close();
                            }
                            if let Some(scope) = backup_scope_menu(
                                ui,
                                &export_item,
                                tr,
                                egui::RectAlign::RIGHT_START,
                                6.0,
                                250.0,
                            ) {
                                menu_export = Some(scope);
                                ui.close();
                            }
                        });
                });
            });

        // Marca do app no topo da barra lateral. Em telas baixas (celular em
        // paisagem) o espaço vai para a navegação, que é o que importa ali.
        if !short_sidebar {
            ui.horizontal(|ui| {
                if let Some(texture) = self.icon_texture.clone() {
                    widgets::app_mark_framed(
                        ui,
                        &texture,
                        48.0,
                        theme::p().surface_3,
                        Some(theme::p().border_strong),
                    );
                }
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Memori")
                            .font(theme::semibold(16.5))
                            .color(theme::p().text),
                    );
                    ui.label(
                        RichText::new(tr.app_tagline)
                            .font(theme::regular(12.0))
                            .color(theme::p().muted),
                    );
                });
            });

            ui.add_space(8.0);
        }

        if widgets::button_full(
            ui,
            &format!("+  {}", tr.new_event),
            ButtonKind::Primary,
            if short_sidebar { 34.0 } else { 38.0 },
        )
        .clicked()
        {
            self.open_new_event_editor(self.selected_date);
        }
        ui.add_space(if short_sidebar { 4.0 } else { 6.0 });
        if widgets::button_full(
            ui,
            &format!("+  {}", tr.new_reminder),
            ButtonKind::Secondary,
            if short_sidebar { 34.0 } else { 38.0 },
        )
        .clicked()
        {
            self.open_new_editor();
        }

        ui.add_space(if short_sidebar { 4.0 } else { 6.0 });

        let calendar_active = matches!(self.view, View::Calendar | View::Events | View::Calendars);
        let nav_height = ui.available_height().max(48.0);
        ScrollArea::vertical()
            .id_salt("sidebar-nav")
            .max_height(nav_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                widgets::nav_group(ui, |ui| {
                    if widgets::nav_section(
                        ui,
                        tr.section_calendar,
                        self.calendar_expanded,
                        calendar_active,
                    )
                    .clicked()
                    {
                        self.calendar_expanded = !self.calendar_expanded;
                    }
                    if self.calendar_expanded {
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_month,
                            None,
                            self.view == View::Calendar,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::Calendar;
                        }
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_events,
                            Some(self.store.calendar_events.len()),
                            self.view == View::Events,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::Events;
                        }
                        let active_packs = self
                            .builtin_packs
                            .iter()
                            .filter(|pack| {
                                calendar::pack_active(&self.store.calendar_events, pack.id)
                                    && !self
                                        .store
                                        .settings
                                        .removed_calendar_packs
                                        .iter()
                                        .any(|id| id == pack.id)
                            })
                            .count();
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_calendars,
                            Some(active_packs),
                            self.view == View::Calendars,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::Calendars;
                        }
                    }
                });

                widgets::nav_group(ui, |ui| {
                    let reminders_active = self.view == View::Reminders;
                    if widgets::nav_section(
                        ui,
                        tr.section_reminders,
                        self.reminders_expanded,
                        reminders_active,
                    )
                    .clicked()
                    {
                        self.reminders_expanded = !self.reminders_expanded;
                    }
                    if self.reminders_expanded {
                        let now = self.now;
                        let due_count = self.store.due_count(now);
                        let active_count = self.store.active_count();
                        let entries = [
                            (Filter::All, self.store.reminders.len()),
                            (Filter::Active, active_count),
                            (Filter::Paused, self.store.paused_count()),
                            (Filter::Due, due_count),
                        ];
                        for (filter, count) in entries {
                            let tone = if filter == Filter::Due && due_count > 0 {
                                NavTone::Danger
                            } else if filter == Filter::Active && active_count > 0 {
                                NavTone::Success
                            } else {
                                NavTone::Neutral
                            };
                            let selected = self.view == View::Reminders && self.filter == filter;
                            if widgets::nav_sub_item(
                                ui,
                                filter.label(tr),
                                Some(count),
                                selected,
                                tone,
                            )
                            .clicked()
                            {
                                self.view = View::Reminders;
                                self.filter = filter;
                            }
                        }
                    }
                });

                widgets::nav_group(ui, |ui| {
                    let free_games_active = self.view == View::FreeGames;
                    if widgets::nav_section(
                        ui,
                        tr.section_free_games,
                        self.free_games_expanded,
                        free_games_active,
                    )
                    .clicked()
                    {
                        self.free_games_expanded = !self.free_games_expanded;
                    }
                    if self.free_games_expanded {
                        let active_offers = self
                            .free_games
                            .iter()
                            .filter(|game| game.is_active(self.now))
                            .count();
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_free_games,
                            Some(active_offers),
                            self.view == View::FreeGames,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::FreeGames;
                        }
                    }
                });

                widgets::nav_group(ui, |ui| {
                    let history_active = self.view == View::History;
                    if widgets::nav_section(
                        ui,
                        tr.section_history,
                        self.history_expanded,
                        history_active,
                    )
                    .clicked()
                    {
                        self.history_expanded = !self.history_expanded;
                    }
                    if self.history_expanded
                        && widgets::nav_sub_item(
                            ui,
                            tr.nav_history,
                            Some(self.store.notifications_history.len()),
                            history_active,
                            NavTone::Neutral,
                        )
                        .clicked()
                    {
                        self.view = View::History;
                    }
                });
                ui.add_space(4.0);
            });

        if let Some(scope) = menu_import {
            self.begin_import(scope);
        }
        if let Some(scope) = menu_export {
            self.begin_export(scope);
        }
    }
}

// ---------------------------------------------------------------------------
// Área principal
// ---------------------------------------------------------------------------

impl RemindersApp {
    fn main_area(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !matches!(self.view, View::Calendar) {
            self.calendar_picker_open = false;
        }
        match self.view {
            View::Calendar => {
                if is_mobile_ui(&ctx) {
                    ScrollArea::vertical()
                        .id_salt("calendar-page-scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.calendar_view(ui, &ctx);
                            ui.add_space(12.0);
                        });
                } else {
                    self.calendar_view(ui, &ctx);
                }
            }
            View::Events => self.events_view(ui, &ctx),
            View::Calendars => self.calendars_view(ui, &ctx),
            View::Reminders => self.reminders_view(ui),
            View::FreeGames => self.free_games_view(ui, &ctx),
            View::History => self.history_view(ui, &ctx),
        }
    }

    fn reminders_view(&mut self, ui: &mut Ui) {
        let now = self.now;
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let due_count = self.store.due_count(now);
        let total = self.store.reminders.len();

        // Cabeçalho
        let subtitle = match self.filter {
            Filter::All => {
                if total == 0 {
                    tr.first_reminder_hint.to_string()
                } else if due_count > 0 {
                    let due_text = tr.needs_attention(due_count);
                    tr.total_with_due(&tr.reminders_count(total), &due_text)
                } else {
                    tr.all_caught_up_sub(&tr.reminders_count(total))
                }
            }
            Filter::Due => {
                if due_count == 0 {
                    tr.none_due.to_string()
                } else {
                    tr.waiting_check(due_count)
                }
            }
            Filter::Active => tr.active_sub(self.store.active_count()),
            Filter::Paused => tr.paused_sub(self.store.paused_count()),
        };
        let today_chip = format!("📅  {}", tr.today_label_with(date_format));
        if is_mobile_ui(ui.ctx()) {
            ui.label(
                RichText::new(self.filter.title(tr))
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.add_space(2.0);
            widgets::selectable_label(
                ui,
                Label::new(
                    RichText::new(subtitle)
                        .font(theme::regular(13.5))
                        .color(theme::p().muted),
                )
                .wrap(),
            );
            ui.add_space(8.0);
            widgets::chip(
                ui,
                &today_chip,
                theme::p().muted,
                theme::p().surface,
                Some(theme::p().border),
            );
        } else {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(self.filter.title(tr))
                            .font(theme::bold(25.0))
                            .color(theme::p().text),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(subtitle)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::chip(
                        ui,
                        &today_chip,
                        theme::p().muted,
                        theme::p().surface,
                        Some(theme::p().border),
                    );
                });
            });
        }

        // Busca dentro da área principal, disponível em todos os filtros
        // (All, Overdue, Active e Paused).
        if total > 0 {
            ui.add_space(12.0);
            let id = crate::ime::next_id(ui);
            let pending =
                crate::ime::before(ui, id, &mut self.search, crate::ime::FieldKind::Search);
            let mut output = egui::TextEdit::singleline(&mut self.search)
                .id(id)
                .hint_text(
                    RichText::new(format!("🔍  {}", tr.search_hint))
                        .font(theme::regular(13.5))
                        .color(theme::p().faint),
                )
                .font(theme::regular(13.5))
                .text_color(theme::p().text)
                .desired_width(f32::INFINITY)
                .frame(widgets::input_frame())
                .show(ui);
            crate::ime::after(
                ui,
                id,
                &self.search,
                crate::ime::FieldKind::Search,
                &mut output,
                pending,
            );
        }

        ui.add_space(16.0);

        // Banner de lembretes vencidos
        if due_count > 0 && self.filter != Filter::Due {
            let frame = egui::Frame::new()
                .fill(theme::danger_soft())
                .corner_radius(theme::rounded(14))
                .inner_margin(Margin::symmetric(16, 12))
                .stroke(Stroke::new(1.0, theme::alpha(theme::p().danger, 90)));
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let text = tr.needs_attention(due_count);
                if is_mobile_ui(ui.ctx()) {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                        ui.label(
                            RichText::new("⏰")
                                .font(theme::semibold(17.0))
                                .color(theme::p().danger_bright),
                        );
                        widgets::selectable_label(
                            ui,
                            Label::new(
                                RichText::new(text)
                                    .font(theme::semibold(14.0))
                                    .color(theme::p().danger_bright),
                            )
                            .wrap(),
                        );
                    });
                    ui.add_space(6.0);
                    if widgets::button_sized(ui, tr.view_due, ButtonKind::DangerGhost, 34.0, 12.5)
                        .clicked()
                    {
                        self.filter = Filter::Due;
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("⏰")
                                .font(theme::semibold(17.0))
                                .color(theme::p().danger_bright),
                        );
                        ui.label(
                            RichText::new(text)
                                .font(theme::semibold(14.0))
                                .color(theme::p().danger_bright),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button_sized(
                                ui,
                                tr.view_due,
                                ButtonKind::DangerGhost,
                                32.0,
                                12.5,
                            )
                            .clicked()
                            {
                                self.filter = Filter::Due;
                            }
                        });
                    });
                }
            });
            ui.add_space(14.0);
        }

        // Lista de lembretes
        let query = self.search.trim().to_lowercase();
        let reminders: Vec<Reminder> = {
            let mut list: Vec<Reminder> = self
                .store
                .sorted_reminders(now)
                .into_iter()
                .filter(|r| self.filter.matches(r, now))
                .filter(|r| query.is_empty() || matches_search(r, &query))
                .cloned()
                .collect();
            list.shrink_to_fit();
            list
        };

        if reminders.is_empty() {
            self.empty_state(ui, total == 0, &query);
            return;
        }

        let mut action: Option<CardAction> = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(2.0);
                for reminder in &reminders {
                    if let Some(chosen) =
                        reminder_card_ui(ui, reminder, now, tr, date_format, time_format)
                    {
                        action = Some(chosen);
                    }
                    ui.add_space(12.0);
                }
                ui.add_space(8.0);
            });

        if let Some(action) = action {
            match action {
                CardAction::Check(id) => self.check_reminder(id),
                CardAction::Edit(id) => self.open_edit_editor(id),
                CardAction::Delete(id) => self.confirm_delete = Some(id),
                CardAction::Toggle(id) => self.toggle_active(id),
                CardAction::OpenLink(link) => self.open_link(&link),
            }
        }
    }

    fn calendar_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();
        let total_events = self.store.calendar_events.len();

        // Dispara uma transição visual sempre que o ano exibido muda.
        if self.calendar_year != self.last_year {
            let direction = if self.calendar_year > self.last_year {
                1
            } else {
                -1
            };
            self.year_transition = Some(YearTransition {
                old_year: self.last_year,
                direction,
                started: Instant::now(),
            });
            self.last_year = self.calendar_year;
        }
        let year_anim = self.year_transition.and_then(|transition| {
            let progress = (transition.started.elapsed().as_secs_f32() / 0.55).clamp(0.0, 1.0);
            if progress >= 1.0 {
                self.year_transition = None;
                None
            } else {
                ctx.request_repaint();
                let eased = 1.0 - (1.0 - progress).powi(3);
                Some((transition.old_year, transition.direction, eased))
            }
        });

        // Cabeçalho
        let mut month_button_rect: Option<Rect> = None;
        let mut suppress_calendar_click = false;
        let mobile_header = is_mobile_ui(ctx);
        if mobile_header {
            ui.label(
                RichText::new(tr.calendar_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if widgets::icon_button(ui, "‹", ButtonKind::Secondary, 36.0)
                    .on_hover_text(tr.prev_month_hint)
                    .clicked()
                {
                    if self.calendar_month == 1 {
                        self.calendar_month = 12;
                        self.calendar_year -= 1;
                    } else {
                        self.calendar_month -= 1;
                    }
                    self.calendar_picker_open = false;
                }
                let month_response = month_year_button(
                    ui,
                    &tr.month_name_cap(self.calendar_month),
                    self.calendar_year,
                    year_anim,
                )
                .on_hover_text(tr.month_picker_hint);
                if month_response.clicked() {
                    self.calendar_picker_open = !self.calendar_picker_open;
                    self.calendar_picker_year = self.calendar_year;
                    self.calendar_picker_transition = None;
                }
                month_button_rect = Some(month_response.rect);
                if widgets::icon_button(ui, "›", ButtonKind::Secondary, 36.0)
                    .on_hover_text(tr.next_month_hint)
                    .clicked()
                {
                    if self.calendar_month == 12 {
                        self.calendar_month = 1;
                        self.calendar_year += 1;
                    } else {
                        self.calendar_month += 1;
                    }
                    self.calendar_picker_open = false;
                }
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                if widgets::button_sized(ui, tr.calendar_today, ButtonKind::Secondary, 38.0, 13.0)
                    .clicked()
                {
                    let now = Local::now().date_naive();
                    self.selected_date = now;
                    self.calendar_year = now.year();
                    self.calendar_month = now.month();
                    self.calendar_picker_open = false;
                }
                if widgets::button_sized(
                    ui,
                    &format!("+  {}", tr.new_event),
                    ButtonKind::Primary,
                    38.0,
                    13.0,
                )
                .clicked()
                {
                    self.calendar_picker_open = false;
                    self.open_new_event_editor(self.selected_date);
                }
            });
        } else {
            let mut header_controls = |ui: &mut Ui| {
                if widgets::button_sized(
                    ui,
                    &format!("+  {}", tr.new_event),
                    ButtonKind::Primary,
                    38.0,
                    13.0,
                )
                .clicked()
                {
                    self.calendar_picker_open = false;
                    self.open_new_event_editor(self.selected_date);
                }
                ui.add_space(6.0);
                if widgets::button_sized(ui, tr.calendar_today, ButtonKind::Secondary, 38.0, 13.0)
                    .clicked()
                {
                    let now = Local::now().date_naive();
                    self.selected_date = now;
                    self.calendar_year = now.year();
                    self.calendar_month = now.month();
                    self.calendar_picker_open = false;
                }
                ui.add_space(8.0);
                if widgets::icon_button(ui, "›", ButtonKind::Ghost, 34.0)
                    .on_hover_text(tr.next_month_hint)
                    .clicked()
                {
                    if self.calendar_month == 12 {
                        self.calendar_month = 1;
                        self.calendar_year += 1;
                    } else {
                        self.calendar_month += 1;
                    }
                    self.calendar_picker_open = false;
                }
                let month_response = month_year_button(
                    ui,
                    &tr.month_name_cap(self.calendar_month),
                    self.calendar_year,
                    year_anim,
                )
                .on_hover_text(tr.month_picker_hint);
                if month_response.clicked() {
                    self.calendar_picker_open = !self.calendar_picker_open;
                    self.calendar_picker_year = self.calendar_year;
                    self.calendar_picker_transition = None;
                }
                month_button_rect = Some(month_response.rect);
                if widgets::icon_button(ui, "‹", ButtonKind::Ghost, 34.0)
                    .on_hover_text(tr.prev_month_hint)
                    .clicked()
                {
                    if self.calendar_month == 1 {
                        self.calendar_month = 12;
                        self.calendar_year -= 1;
                    } else {
                        self.calendar_month -= 1;
                    }
                    self.calendar_picker_open = false;
                }
            };
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr.calendar_title)
                        .font(theme::bold(25.0))
                        .color(theme::p().text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    header_controls(ui)
                });
            });
        }
        ui.add_space(3.0);
        widgets::selectable_label(
            ui,
            Label::new(
                RichText::new(tr.calendar_sub(total_events))
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );

        if self.calendar_picker_open {
            if self.settings_open
                || self.editor.is_some()
                || self.event_editor.is_some()
                || self.dialog_open()
            {
                self.calendar_picker_open = false;
                self.calendar_picker_transition = None;
            } else if let Some(anchor) = month_button_rect {
                let picker_width = 292.0;
                let inner_width = picker_width - 24.0;
                let screen = ctx.content_rect();
                let x = (anchor.center().x - picker_width / 2.0).clamp(
                    screen.left() + 8.0,
                    (screen.right() - picker_width - 8.0).max(screen.left() + 8.0),
                );
                let y =
                    (anchor.bottom() + 6.0).min((screen.bottom() - 230.0).max(screen.top() + 8.0));
                let picker_anim = self.calendar_picker_transition.and_then(|transition| {
                    let progress =
                        (transition.started.elapsed().as_secs_f32() / 0.35).clamp(0.0, 1.0);
                    if progress >= 1.0 {
                        self.calendar_picker_transition = None;
                        None
                    } else {
                        ctx.request_repaint();
                        let eased = 1.0 - (1.0 - progress).powi(3);
                        Some((transition.old_year, transition.direction, eased))
                    }
                });
                let mut picker_year = self.calendar_picker_year;
                let mut chosen_month: Option<u32> = None;
                let area_response = egui::Area::new(Id::unique("calendar-month-picker"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(x, y))
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(theme::p().surface)
                            .corner_radius(theme::rounded(14))
                            .inner_margin(Margin::same(12))
                            .stroke(Stroke::new(1.0, theme::p().border_strong))
                            .shadow(Shadow {
                                offset: [0, 10],
                                blur: 30,
                                spread: 0,
                                color: theme::p().shadow,
                            })
                            .show(ui, |ui| {
                                ui.set_width(inner_width);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    if widgets::icon_button(ui, "‹", ButtonKind::Ghost, 30.0)
                                        .on_hover_text(tr.prev_year_hint)
                                        .clicked()
                                    {
                                        picker_year -= 1;
                                    }
                                    let center_width = (ui.available_width() - 34.0).max(60.0);
                                    ui.allocate_ui_with_layout(
                                        vec2(center_width, 30.0),
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            picker_year_label(ui, picker_year, picker_anim);
                                        },
                                    );
                                    if widgets::icon_button(ui, "›", ButtonKind::Ghost, 30.0)
                                        .on_hover_text(tr.next_year_hint)
                                        .clicked()
                                    {
                                        picker_year += 1;
                                    }
                                });
                                ui.add_space(6.0);
                                let cell_width = ((inner_width - 12.0) / 3.0).floor();
                                for row in 0..4u32 {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        for col in 0..3u32 {
                                            let month = row * 3 + col + 1;
                                            let selected = month == self.calendar_month
                                                && picker_year == self.calendar_year;
                                            let kind = if selected {
                                                ButtonKind::Primary
                                            } else {
                                                ButtonKind::Secondary
                                            };
                                            ui.allocate_ui_with_layout(
                                                vec2(cell_width, 32.0),
                                                Layout::left_to_right(Align::Center),
                                                |ui| {
                                                    if widgets::button_full(
                                                        ui,
                                                        &tr.month_name_cap(month),
                                                        kind,
                                                        32.0,
                                                    )
                                                    .clicked()
                                                    {
                                                        chosen_month = Some(month);
                                                    }
                                                },
                                            );
                                        }
                                    });
                                    if row < 3 {
                                        ui.add_space(6.0);
                                    }
                                }
                            });
                    });
                let popup_rect = area_response.response.rect;
                if let Some(month) = chosen_month {
                    self.calendar_year = picker_year;
                    self.calendar_month = month;
                    self.calendar_picker_year = picker_year;
                    self.calendar_picker_open = false;
                    self.calendar_picker_transition = None;
                } else {
                    if picker_year != self.calendar_picker_year {
                        self.calendar_picker_transition = Some(YearTransition {
                            old_year: self.calendar_picker_year,
                            direction: if picker_year > self.calendar_picker_year {
                                1
                            } else {
                                -1
                            },
                            started: Instant::now(),
                        });
                    }
                    self.calendar_picker_year = picker_year;
                    let escape = ctx.input(|i| i.key_pressed(Key::Escape));
                    let clicked_outside = ctx.input(|i| {
                        i.pointer.any_click()
                            && i.pointer.interact_pos().is_some_and(|pos| {
                                !popup_rect.contains(pos) && !anchor.contains(pos)
                            })
                    });
                    if escape || clicked_outside {
                        self.calendar_picker_open = false;
                        self.calendar_picker_transition = None;
                        suppress_calendar_click = clicked_outside;
                    }
                }
            }
        } else {
            self.calendar_picker_year = self.calendar_year;
            self.calendar_picker_transition = None;
        }

        ui.add_space(14.0);

        let year = self.calendar_year;
        let month = self.calendar_month;
        let selected_date = self.selected_date;
        let available = ui.available_width();
        let stacked = available < 720.0;
        let panel_width = if stacked { available } else { 300.0 };
        let gap = if stacked { 0.0 } else { 20.0 };
        let grid_width = if stacked {
            available
        } else {
            (available - panel_width - gap).max(380.0)
        };
        let cell_gap = if stacked { 4.0 } else { 5.0 };
        let cell_width = ((grid_width - cell_gap * 6.0) / 7.0).floor().max(30.0);
        let cell_height = if stacked { 62.0 } else { 76.0 };
        let grid_height = 22.0 + 4.0 + 6.0 * (cell_height + cell_gap);
        let panel_height = if stacked { 280.0 } else { grid_height };

        let mut clicked_date: Option<NaiveDate> = None;
        let mut new_event_date: Option<NaiveDate> = None;
        let mut card_action: Option<CardAction> = None;
        let mut preview_image: Option<ImagePreview> = None;
        let mut grid_rect = Rect::NOTHING;

        let row_layout = if stacked {
            Layout::top_down(Align::Min)
        } else {
            Layout::left_to_right(Align::Min)
        };
        ui.with_layout(row_layout, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let grid_response = ui.scope(|ui| {
                if let Some((_, _, eased)) = year_anim {
                    ui.set_opacity(0.25 + 0.75 * eased);
                }
                ui.allocate_ui_with_layout(
                    vec2(grid_width, grid_height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        // Dias da semana
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = cell_gap;
                            for index in 0..7 {
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(cell_width, 22.0), Sense::hover());
                                let galley = ui.painter().layout_no_wrap(
                                    tr.weekday_short(index).to_string(),
                                    theme::semibold(11.5),
                                    theme::p().muted,
                                );
                                ui.painter().galley(
                                    pos2(
                                        rect.center().x - galley.size().x / 2.0,
                                        rect.center().y - galley.size().y / 2.0,
                                    ),
                                    galley,
                                    theme::p().muted,
                                );
                            }
                        });
                        ui.add_space(4.0);

                        let first = NaiveDate::from_ymd_opt(year, month, 1)
                            .unwrap_or_else(|| Local::now().date_naive());
                        let offset = first.weekday().num_days_from_monday() as i64;
                        let grid_start = first - ChronoDuration::days(offset);
                        let palette = theme::p();

                        for week in 0..6 {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = cell_gap;
                                for day in 0..7 {
                                    let date = grid_start
                                        + ChronoDuration::days(i64::from(week * 7 + day));
                                    let events: Vec<(String, u32, u32)> = self
                                        .store
                                        .events_on(date)
                                        .into_iter()
                                        .map(|e| (e.title.clone(), e.hour, e.minute))
                                        .collect();
                                    let (rect, response) = ui.allocate_exact_size(
                                        vec2(cell_width, cell_height),
                                        Sense::click(),
                                    );
                                    let selected = date == selected_date;
                                    let is_today = date == today;
                                    let in_month = date.month() == month && date.year() == year;
                                    let hovered = response.hovered();

                                    let fill = if selected {
                                        theme::alpha(
                                            palette.accent,
                                            if palette.dark { 46 } else { 26 },
                                        )
                                    } else if hovered {
                                        palette.surface_2
                                    } else if in_month {
                                        palette.surface
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    let painter = ui.painter().clone();
                                    if fill != Color32::TRANSPARENT {
                                        painter.rect_filled(rect, theme::rounded(10), fill);
                                    }
                                    let stroke = if selected {
                                        Some(Stroke::new(1.5, palette.accent))
                                    } else if is_today {
                                        Some(Stroke::new(1.0, theme::alpha(palette.accent, 160)))
                                    } else if in_month {
                                        Some(Stroke::new(1.0, palette.border))
                                    } else {
                                        None
                                    };
                                    if let Some(stroke) = stroke {
                                        painter.rect_stroke(
                                            rect,
                                            theme::rounded(10),
                                            stroke,
                                            egui::StrokeKind::Inside,
                                        );
                                    }

                                    let day_color = if selected {
                                        palette.text
                                    } else if is_today {
                                        palette.accent_hover
                                    } else if in_month {
                                        palette.text_soft
                                    } else {
                                        palette.faint
                                    };
                                    let number_font = if is_today || selected {
                                        theme::semibold(13.5)
                                    } else {
                                        theme::regular(13.0)
                                    };
                                    let number = painter.layout_no_wrap(
                                        date.day().to_string(),
                                        number_font,
                                        day_color,
                                    );
                                    painter.galley(
                                        pos2(rect.left() + 8.0, rect.top() + 5.0),
                                        number,
                                        day_color,
                                    );
                                    if is_today {
                                        let dot = pos2(rect.right() - 10.0, rect.top() + 12.0);
                                        painter.circle_filled(dot, 2.6, palette.accent);
                                    }

                                    let max_chars =
                                        (((cell_width - 18.0) / 5.7).floor() as usize).max(3);
                                    for (index, (title, _, _)) in events.iter().take(2).enumerate()
                                    {
                                        let chip_top = rect.top() + 26.0 + index as f32 * 17.0;
                                        let chip_rect = Rect::from_min_max(
                                            pos2(rect.left() + 5.0, chip_top),
                                            pos2(rect.right() - 5.0, chip_top + 14.0),
                                        );
                                        let chip_bg = if selected {
                                            theme::alpha(palette.accent, 90)
                                        } else {
                                            theme::accent_soft()
                                        };
                                        painter.rect_filled(chip_rect, theme::rounded(5), chip_bg);
                                        let chip_text = truncate_chars(title, max_chars);
                                        let chip_color = if selected {
                                            palette.text
                                        } else {
                                            palette.accent_hover
                                        };
                                        let galley = painter.layout_no_wrap(
                                            chip_text,
                                            theme::medium(9.8),
                                            chip_color,
                                        );
                                        let clipped = painter.with_clip_rect(chip_rect);
                                        clipped.galley(
                                            pos2(
                                                chip_rect.left() + 4.0,
                                                chip_rect.center().y - galley.size().y / 2.0,
                                            ),
                                            galley,
                                            chip_color,
                                        );
                                    }
                                    if events.len() > 2 {
                                        let more = painter.layout_no_wrap(
                                            format!("+{}", events.len() - 2),
                                            theme::semibold(9.5),
                                            palette.muted,
                                        );
                                        painter.galley(
                                            pos2(
                                                rect.left() + 8.0,
                                                rect.top() + 26.0 + 2.0 * 17.0 + 1.0,
                                            ),
                                            more,
                                            palette.muted,
                                        );
                                    }

                                    let response =
                                        response.on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if response.clicked() && !suppress_calendar_click {
                                        clicked_date = Some(date);
                                    }
                                    if response.double_clicked() && !suppress_calendar_click {
                                        new_event_date = Some(date);
                                    }
                                }
                            });
                            ui.add_space(cell_gap);
                        }

                        if total_events == 0 {
                            ui.add_space(10.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(format!(
                                        "{} — {}",
                                        tr.calendar_empty_title, tr.calendar_empty_body
                                    ))
                                    .font(theme::regular(12.0))
                                    .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                        }
                    },
                )
            });
            grid_rect = grid_response.response.rect;
            if let Some((_, _, eased)) = year_anim {
                let glow = theme::alpha(theme::p().accent, ((1.0 - eased) * 140.0) as u8);
                ui.painter().rect_stroke(
                    grid_rect.expand(2.0),
                    theme::rounded(14),
                    Stroke::new(2.0, glow),
                    egui::StrokeKind::Outside,
                );
            }

            ui.add_space(if stacked { 12.0 } else { gap });

            let day_events: Vec<CalendarEvent> = self
                .store
                .events_on(selected_date)
                .into_iter()
                .cloned()
                .collect();
            ui.allocate_ui_with_layout(
                vec2(panel_width, panel_height),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(panel_width);
                    ui.set_min_height(panel_height);
                    ui.set_max_height(panel_height);
                    ui.label(
                        RichText::new(tr.format_date_long_with(selected_date, date_format))
                            .font(theme::semibold(15.0))
                            .color(theme::p().text),
                    );
                    ui.add_space(8.0);

                    let footer_height = 36.0 + 8.0;
                    let body_height = (ui.available_height() - footer_height).max(80.0);
                    ui.allocate_ui_with_layout(
                        vec2(panel_width, body_height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(panel_width);
                            ui.set_min_height(body_height);
                            ui.set_max_height(body_height);
                            if day_events.is_empty() {
                                egui::Frame::new()
                                    .fill(theme::p().surface)
                                    .corner_radius(theme::rounded(14))
                                    .inner_margin(Margin::same(16))
                                    .stroke(Stroke::new(1.0, theme::p().border))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new("📅")
                                                .font(theme::semibold(22.0))
                                                .color(theme::p().faint),
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(tr.selected_day_empty)
                                                .font(theme::regular(13.0))
                                                .color(theme::p().muted),
                                        );
                                    });
                            } else {
                                ScrollArea::vertical()
                                    .id_salt("calendar-day-scroll")
                                    .auto_shrink([false, false])
                                    .max_height(body_height)
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        for event in &day_events {
                                            egui::Frame::new()
                                                .fill(theme::p().surface)
                                                .corner_radius(theme::rounded(14))
                                                .inner_margin(Margin::same(12))
                                                .stroke(Stroke::new(1.0, theme::p().border))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    if let Some(url) = &event.image {
                                                        if let Some(texture) =
                                                            self.texture_for_image(ctx, url)
                                                        {
                                                            let width = ui.available_width();
                                                            if draw_cover_image(
                                                                ui,
                                                                &texture,
                                                                vec2(width, 118.0),
                                                            )
                                                            .clicked()
                                                            {
                                                                preview_image =
                                                                    Some(ImagePreview {
                                                                        texture: texture.clone(),
                                                                        title: event.title.clone(),
                                                                    });
                                                            }
                                                            ui.add_space(8.0);
                                                        }
                                                    }
                                                    ui.horizontal_wrapped(|ui| {
                                                        ui.spacing_mut().item_spacing =
                                                            vec2(6.0, 4.0);
                                                        widgets::chip(
                                                            ui,
                                                            &tr.format_time_with(
                                                                event.hour,
                                                                event.minute,
                                                                time_format,
                                                            ),
                                                            theme::p().accent_hover,
                                                            theme::accent_soft(),
                                                            Some(theme::alpha(
                                                                theme::p().accent,
                                                                70,
                                                            )),
                                                        );
                                                        if let Some(source) =
                                                            tr.event_source(event.source.as_deref())
                                                        {
                                                            widgets::chip(
                                                                ui,
                                                                &source,
                                                                theme::p().muted,
                                                                theme::p().surface_2,
                                                                Some(theme::p().border),
                                                            );
                                                        }
                                                    });
                                                    ui.add_space(6.0);
                                                    widgets::selectable_label(
                                                        ui,
                                                        Label::new(
                                                            RichText::new(&event.title)
                                                                .font(theme::semibold(14.5))
                                                                .color(theme::p().text),
                                                        )
                                                        .wrap(),
                                                    );
                                                    if !event.description.is_empty() {
                                                        ui.add_space(3.0);
                                                        widgets::selectable_label(
                                                            ui,
                                                            Label::new(
                                                                RichText::new(&event.description)
                                                                    .font(theme::regular(12.5))
                                                                    .color(theme::p().muted),
                                                            )
                                                            .wrap(),
                                                        );
                                                    }
                                                    ui.add_space(8.0);
                                                    ui.horizontal(|ui| {
                                                        if widgets::button_sized(
                                                            ui,
                                                            tr.edit,
                                                            ButtonKind::Secondary,
                                                            30.0,
                                                            12.0,
                                                        )
                                                        .clicked()
                                                        {
                                                            card_action =
                                                                Some(CardAction::Edit(event.id));
                                                        }
                                                        if widgets::button_sized(
                                                            ui,
                                                            tr.delete_confirm,
                                                            ButtonKind::DangerGhost,
                                                            30.0,
                                                            12.0,
                                                        )
                                                        .clicked()
                                                        {
                                                            card_action =
                                                                Some(CardAction::Delete(event.id));
                                                        }
                                                    });
                                                });
                                            ui.add_space(10.0);
                                        }
                                    });
                            }
                        },
                    );

                    ui.add_space((ui.available_height() - 36.0).max(8.0));
                    let new_event_button_kind = if theme::p().dark {
                        ButtonKind::Secondary
                    } else {
                        ButtonKind::Surface
                    };
                    if widgets::button_full(
                        ui,
                        &format!("+  {}", tr.new_event_on_day),
                        new_event_button_kind,
                        36.0,
                    )
                    .clicked()
                    {
                        new_event_date = Some(selected_date);
                    }
                },
            );
        });

        if let Some(date) = clicked_date {
            self.selected_date = date;
            if date.month() != self.calendar_month || date.year() != self.calendar_year {
                self.calendar_year = date.year();
                self.calendar_month = date.month();
            }
        }
        if let Some(date) = new_event_date {
            self.selected_date = date;
            self.open_new_event_editor(date);
        }
        if let Some(preview) = preview_image {
            self.image_preview = Some(preview);
        }
        if let Some(action) = card_action {
            match action {
                CardAction::Edit(id) => self.open_edit_event_editor(id),
                CardAction::Delete(id) => self.confirm_delete_event = Some(id),
                _ => {}
            }
        }
    }

    fn calendars_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();
        let total_events = self.store.calendar_events.len();
        let compact = is_mobile_ui(ctx);

        if compact {
            ui.label(
                RichText::new(tr.calendars_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.add_space(6.0);
            widgets::chip(
                ui,
                &format!("📅  {}", tr.events_count(total_events)),
                theme::p().muted,
                theme::p().surface,
                Some(theme::p().border),
            );
        } else {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr.calendars_title)
                        .font(theme::bold(25.0))
                        .color(theme::p().text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::chip(
                        ui,
                        &format!("📅  {}", tr.events_count(total_events)),
                        theme::p().muted,
                        theme::p().surface,
                        Some(theme::p().border),
                    );
                });
            });
        }
        ui.add_space(3.0);
        widgets::selectable_label(
            ui,
            Label::new(
                RichText::new(tr.calendars_subtitle)
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );

        ui.add_space(14.0);

        let packs = self.builtin_packs.clone();
        let mut activate_pack: Option<String> = None;
        let mut deactivate_pack: Option<String> = None;
        let mut remove_pack: Option<String> = None;
        let mut toggle_pack: Option<String> = None;
        let mut start_url = false;
        let mut pick_file = false;
        let mut export_events = false;

        ScrollArea::vertical()
            .id_salt("calendars-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                widgets::section_label(ui, tr.section_import_calendar);
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(theme::p().surface)
                    .corner_radius(theme::rounded(14))
                    .inner_margin(Margin::symmetric(if compact { 12 } else { 16 }, 14))
                    .stroke(Stroke::new(1.0, theme::p().border))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        modal_label(ui, tr.import_url_label);
                        widgets::text_input(ui, &mut self.calendar_url, tr.import_url_hint);
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            let label = if self.calendar_fetching {
                                tr.import_fetching
                            } else {
                                tr.import_url_button
                            };
                            if widgets::button_sized(
                                ui,
                                &format!("🌐  {label}"),
                                ButtonKind::Primary,
                                36.0,
                                12.5,
                            )
                            .clicked()
                                && !self.calendar_fetching
                            {
                                start_url = true;
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("📂  {}", tr.import_file_button),
                                ButtonKind::Secondary,
                                36.0,
                                12.5,
                            )
                            .clicked()
                            {
                                pick_file = true;
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("📤  {}", tr.export_events_button),
                                ButtonKind::Secondary,
                                36.0,
                                12.5,
                            )
                            .clicked()
                            {
                                export_events = true;
                            }
                        });
                        ui.add_space(6.0);
                        widgets::selectable_label(
                            ui,
                            Label::new(
                                RichText::new(tr.calendar_import_hint)
                                    .font(theme::regular(12.0))
                                    .color(theme::p().muted),
                            )
                            .wrap(),
                        );
                    });

                ui.add_space(16.0);
                widgets::section_label(ui, tr.section_builtin_calendars);
                ui.add_space(4.0);

                for pack in &packs {
                    if self
                        .store
                        .settings
                        .removed_calendar_packs
                        .iter()
                        .any(|id| id == pack.id)
                    {
                        continue;
                    }
                    let active = calendar::pack_active(&self.store.calendar_events, pack.id);
                    let expanded = self.expanded_packs.contains(pack.id);
                    egui::Frame::new()
                        .fill(theme::p().surface)
                        .corner_radius(theme::rounded(14))
                        .inner_margin(Margin::symmetric(if compact { 12 } else { 16 }, 14))
                        .stroke(Stroke::new(1.0, theme::p().border))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                                widgets::selectable_label(
                                    ui,
                                    Label::new(
                                        RichText::new(pack.name)
                                            .font(theme::semibold(15.0))
                                            .color(theme::p().text),
                                    )
                                    .wrap(),
                                );
                                if active {
                                    widgets::chip(
                                        ui,
                                        &format!("✓  {}", tr.builtin_active),
                                        theme::p().success_bright,
                                        theme::p().surface_2,
                                        Some(theme::alpha(theme::p().success, 120)),
                                    );
                                }
                            });
                            ui.add_space(2.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(pack.description)
                                        .font(theme::regular(12.5))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                            if compact {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                    if widgets::chip_link_expand(
                                        ui,
                                        &tr.events_count(pack.events.len()),
                                        expanded,
                                        theme::p().muted,
                                        theme::p().surface_2,
                                        theme::p().surface_3,
                                    )
                                    .clicked()
                                    {
                                        toggle_pack = Some(pack.id.to_string());
                                    }
                                    if active {
                                        if widgets::button_sized(
                                            ui,
                                            tr.builtin_deactivate,
                                            ButtonKind::Secondary,
                                            34.0,
                                            12.5,
                                        )
                                        .clicked()
                                        {
                                            deactivate_pack = Some(pack.id.to_string());
                                        }
                                    } else if widgets::button_sized(
                                        ui,
                                        tr.builtin_activate,
                                        ButtonKind::Primary,
                                        34.0,
                                        12.5,
                                    )
                                    .clicked()
                                    {
                                        activate_pack = Some(pack.id.to_string());
                                    }
                                    if widgets::button_sized(
                                        ui,
                                        tr.builtin_remove,
                                        ButtonKind::DangerGhost,
                                        34.0,
                                        12.5,
                                    )
                                    .clicked()
                                    {
                                        remove_pack = Some(pack.id.to_string());
                                    }
                                });
                            } else {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        if active {
                                            if widgets::button_sized(
                                                ui,
                                                tr.builtin_deactivate,
                                                ButtonKind::Secondary,
                                                32.0,
                                                12.0,
                                            )
                                            .clicked()
                                            {
                                                deactivate_pack = Some(pack.id.to_string());
                                            }
                                        } else if widgets::button_sized(
                                            ui,
                                            tr.builtin_activate,
                                            ButtonKind::Primary,
                                            32.0,
                                            12.0,
                                        )
                                        .clicked()
                                        {
                                            activate_pack = Some(pack.id.to_string());
                                        }
                                        if widgets::button_sized(
                                            ui,
                                            tr.builtin_remove,
                                            ButtonKind::DangerGhost,
                                            32.0,
                                            12.0,
                                        )
                                        .clicked()
                                        {
                                            remove_pack = Some(pack.id.to_string());
                                        }
                                        ui.with_layout(
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                                if widgets::chip_link_expand(
                                                    ui,
                                                    &tr.events_count(pack.events.len()),
                                                    expanded,
                                                    theme::p().muted,
                                                    theme::p().surface_2,
                                                    theme::p().surface_3,
                                                )
                                                .clicked()
                                                {
                                                    toggle_pack = Some(pack.id.to_string());
                                                }
                                            },
                                        );
                                    });
                                });
                            }
                            if expanded {
                                ui.add_space(10.0);
                                ui.separator();
                                ui.add_space(8.0);
                                for event in &pack.events {
                                    let date_text = event
                                        .next_occurrence(today)
                                        .or_else(|| event.date_in_year(today.year()))
                                        .map(|date| tr.format_date_short_with(date, date_format))
                                        .unwrap_or_else(|| tr.every_year.to_string());
                                    let time_text =
                                        tr.format_time_with(event.hour, event.minute, time_format);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                                        ui.label(
                                            RichText::new(format!("{date_text}  •  {time_text}"))
                                                .font(theme::medium(12.0))
                                                .color(theme::p().accent_hover),
                                        );
                                        ui.label(
                                            RichText::new(&event.title)
                                                .font(theme::semibold(13.0))
                                                .color(theme::p().text),
                                        );
                                        if event.rule.is_movable() {
                                            widgets::chip(
                                                ui,
                                                tr.event_movable_badge,
                                                theme::p().muted,
                                                theme::p().surface_2,
                                                Some(theme::p().border),
                                            );
                                        }
                                    });
                                    if !event.description.is_empty() {
                                        widgets::selectable_label(
                                            ui,
                                            Label::new(
                                                RichText::new(&event.description)
                                                    .font(theme::regular(11.5))
                                                    .color(theme::p().muted),
                                            )
                                            .wrap(),
                                        );
                                    }
                                    ui.add_space(8.0);
                                }
                            }
                        });
                    ui.add_space(10.0);
                }

                ui.add_space(12.0);
            });

        if let Some(pack_id) = activate_pack {
            self.activate_builtin(&pack_id);
        }
        if let Some(pack_id) = deactivate_pack {
            self.deactivate_builtin(&pack_id);
        }
        if let Some(pack_id) = remove_pack {
            self.confirm_remove_pack = Some(pack_id);
        }
        if let Some(pack_id) = toggle_pack {
            if !self.expanded_packs.remove(&pack_id) {
                self.expanded_packs.insert(pack_id);
            }
        }
        if start_url {
            self.start_calendar_fetch(ctx);
        }
        if pick_file {
            self.begin_calendar_import_file();
        }
        if export_events {
            self.open_calendar_export_picker();
        }
    }

    fn events_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();
        let total_events = self.store.calendar_events.len();

        let mut event_header_controls = |ui: &mut Ui| {
            if widgets::button_sized(
                ui,
                &format!("+  {}", tr.new_event),
                ButtonKind::Primary,
                38.0,
                13.0,
            )
            .clicked()
            {
                self.open_new_event_editor(today);
            }
            widgets::chip(
                ui,
                &format!("📌  {}", tr.events_count(total_events)),
                theme::p().muted,
                theme::p().surface,
                Some(theme::p().border),
            );
        };
        if is_mobile_ui(ctx) {
            ui.label(
                RichText::new(tr.events_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                event_header_controls(ui)
            });
        } else {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr.events_title)
                        .font(theme::bold(25.0))
                        .color(theme::p().text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    event_header_controls(ui)
                });
            });
        }
        ui.add_space(3.0);
        widgets::selectable_label(
            ui,
            Label::new(
                RichText::new(tr.events_subtitle)
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("📆  {}", tr.events_sort_label))
                    .font(theme::semibold(12.0))
                    .color(theme::p().muted),
            );
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            for (sort, label) in [
                (EventSort::Upcoming, tr.events_sort_upcoming),
                (EventSort::MonthAscending, tr.events_sort_month_asc),
            ] {
                if widgets::selectable_chip(ui, label, self.event_sort == sort).clicked() {
                    self.event_sort = sort;
                }
            }
        });
        ui.add_space(14.0);

        let mut edit_event: Option<Uuid> = None;
        let mut delete_event: Option<Uuid> = None;
        let mut create_event = false;
        let mut preview_image: Option<ImagePreview> = None;

        ScrollArea::vertical()
            .id_salt("events-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                widgets::section_label(ui, tr.section_my_events);
                ui.add_space(4.0);

                if self.store.calendar_events.is_empty() {
                    egui::Frame::new()
                        .fill(theme::p().surface)
                        .corner_radius(theme::rounded(14))
                        .inner_margin(Margin::same(18))
                        .stroke(Stroke::new(1.0, theme::p().border))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(tr.no_events_yet)
                                    .font(theme::regular(13.0))
                                    .color(theme::p().muted),
                            );
                            ui.add_space(10.0);
                            if widgets::button_sized(
                                ui,
                                &format!("+  {}", tr.new_event),
                                ButtonKind::Primary,
                                34.0,
                                12.5,
                            )
                            .clicked()
                            {
                                create_event = true;
                            }
                        });
                } else {
                    let event_sort = self.event_sort;
                    let events: Vec<CalendarEvent> = self
                        .store
                        .sorted_events_by(today, event_sort)
                        .into_iter()
                        .cloned()
                        .collect();
                    let compact = is_mobile_ui(ctx);
                    for event in &events {
                        let display_date = match event_sort {
                            EventSort::Upcoming => event.next_occurrence(today),
                            EventSort::MonthAscending => event
                                .date_in_year(today.year())
                                .or_else(|| event.next_occurrence(today)),
                        };
                        let date_text = display_date
                            .map(|d| tr.format_date_short_with(d, date_format))
                            .unwrap_or_else(|| tr.every_year.to_string());
                        let date_line = format!(
                            "{}  •  {}",
                            date_text,
                            tr.format_time_with(event.hour, event.minute, time_format)
                        );
                        let calendar_tag = event
                            .calendar
                            .as_deref()
                            .map(str::trim)
                            .filter(|tag| !tag.is_empty());
                        let source = tr.event_source(event.source.as_deref());
                        egui::Frame::new()
                            .fill(theme::p().surface)
                            .corner_radius(theme::rounded(14))
                            .inner_margin(Margin::symmetric(if compact { 12 } else { 14 }, 12))
                            .stroke(Stroke::new(1.0, theme::p().border))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if compact {
                                    if let Some(url) = &event.image {
                                        if let Some(texture) = self.texture_for_image(ctx, url) {
                                            let width = ui.available_width();
                                            let height = (width * 9.0 / 16.0).clamp(110.0, 170.0);
                                            if draw_cover_image(ui, &texture, vec2(width, height))
                                                .clicked()
                                            {
                                                preview_image = Some(ImagePreview {
                                                    texture: texture.clone(),
                                                    title: event.title.clone(),
                                                });
                                            }
                                            ui.add_space(8.0);
                                        }
                                    }
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(&event.title)
                                                .font(theme::semibold(14.5))
                                                .color(theme::p().text),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(2.0);
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(&date_line)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().accent_hover),
                                        )
                                        .wrap(),
                                    );
                                    if !event.description.is_empty() {
                                        ui.add_space(3.0);
                                        widgets::selectable_label(
                                            ui,
                                            Label::new(
                                                RichText::new(&event.description)
                                                    .font(theme::regular(12.5))
                                                    .color(theme::p().muted),
                                            )
                                            .wrap(),
                                        );
                                    }
                                    if calendar_tag.is_some() || source.is_some() {
                                        ui.add_space(6.0);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                                            if let Some(calendar) = calendar_tag {
                                                widgets::chip(
                                                    ui,
                                                    &format!("📅  {calendar}"),
                                                    theme::p().accent_hover,
                                                    theme::accent_soft(),
                                                    Some(theme::alpha(theme::p().accent, 70)),
                                                );
                                            }
                                            if let Some(source) = &source {
                                                widgets::chip(
                                                    ui,
                                                    source,
                                                    theme::p().muted,
                                                    theme::p().surface_2,
                                                    Some(theme::p().border),
                                                );
                                            }
                                        });
                                    }
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        if widgets::button_sized(
                                            ui,
                                            &format!("✎  {}", tr.edit),
                                            ButtonKind::Secondary,
                                            34.0,
                                            12.5,
                                        )
                                        .clicked()
                                        {
                                            edit_event = Some(event.id);
                                        }
                                        if widgets::button_sized(
                                            ui,
                                            &format!("🗑  {}", tr.delete_confirm),
                                            ButtonKind::DangerGhost,
                                            34.0,
                                            12.5,
                                        )
                                        .clicked()
                                        {
                                            delete_event = Some(event.id);
                                        }
                                    });
                                } else {
                                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                        // Os botões ocupam primeiro a lateral direita; o
                                        // conteúdo recebe apenas a largura restante e
                                        // quebra linha antes de alcançá-los.
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        if widgets::button_sized(
                                            ui,
                                            tr.delete_confirm,
                                            ButtonKind::DangerGhost,
                                            30.0,
                                            12.0,
                                        )
                                        .clicked()
                                        {
                                            delete_event = Some(event.id);
                                        }
                                        if widgets::button_sized(
                                            ui,
                                            tr.edit,
                                            ButtonKind::Secondary,
                                            30.0,
                                            12.0,
                                        )
                                        .clicked()
                                        {
                                            edit_event = Some(event.id);
                                        }
                                        ui.with_layout(Layout::left_to_right(Align::TOP), |ui| {
                                            if let Some(url) = &event.image {
                                                if let Some(texture) =
                                                    self.texture_for_image(ctx, url)
                                                {
                                                    if draw_cover_image(
                                                        ui,
                                                        &texture,
                                                        vec2(96.0, 60.0),
                                                    )
                                                    .clicked()
                                                    {
                                                        preview_image = Some(ImagePreview {
                                                            texture: texture.clone(),
                                                            title: event.title.clone(),
                                                        });
                                                    }
                                                    ui.add_space(4.0);
                                                }
                                            }
                                            ui.vertical(|ui| {
                                                widgets::selectable_label(
                                                    ui,
                                                    Label::new(
                                                        RichText::new(&event.title)
                                                            .font(theme::semibold(14.0))
                                                            .color(theme::p().text),
                                                    )
                                                    .wrap(),
                                                );
                                                widgets::selectable_label(
                                                    ui,
                                                    Label::new(
                                                        RichText::new(&date_line)
                                                            .font(theme::regular(12.0))
                                                            .color(theme::p().accent_hover),
                                                    )
                                                    .wrap(),
                                                );
                                                if !event.description.is_empty() {
                                                    widgets::selectable_label(
                                                        ui,
                                                        Label::new(
                                                            RichText::new(&event.description)
                                                                .font(theme::regular(12.0))
                                                                .color(theme::p().muted),
                                                        )
                                                        .wrap(),
                                                    );
                                                }
                                                if let Some(calendar) = calendar_tag {
                                                    ui.add_space(3.0);
                                                    widgets::chip(
                                                        ui,
                                                        &format!("📅  {calendar}"),
                                                        theme::p().accent_hover,
                                                        theme::accent_soft(),
                                                        Some(theme::alpha(theme::p().accent, 70)),
                                                    );
                                                }
                                                if let Some(source) = &source {
                                                    ui.add_space(3.0);
                                                    widgets::chip(
                                                        ui,
                                                        source,
                                                        theme::p().muted,
                                                        theme::p().surface_2,
                                                        Some(theme::p().border),
                                                    );
                                                }
                                            });
                                        });
                                    });
                                }
                            });
                        ui.add_space(8.0);
                    }
                }
                ui.add_space(12.0);
            });

        if let Some(preview) = preview_image {
            self.image_preview = Some(preview);
        }
        if let Some(id) = edit_event {
            self.open_edit_event_editor(id);
        }
        if let Some(id) = delete_event {
            self.confirm_delete_event = Some(id);
        }
        if create_event {
            self.open_new_event_editor(today);
        }
    }

    fn history_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let total = self.store.notifications_history.len();
        let mut clear_clicked = false;
        let mut open_link: Option<String> = None;
        let mut remove_id: Option<Uuid> = None;
        let mut preview_image: Option<ImagePreview> = None;

        let mut history_header_controls = |ui: &mut Ui| {
            if total == 0 {
                widgets::button_disabled(ui, &format!("🗑  {}", tr.history_clear), 38.0, 13.0);
            } else if widgets::button_sized(
                ui,
                &format!("🗑  {}", tr.history_clear),
                ButtonKind::DangerGhost,
                38.0,
                13.0,
            )
            .clicked()
            {
                clear_clicked = true;
            }
            widgets::chip(
                ui,
                &format!("🕘  {}", tr.history_count(total)),
                theme::p().muted,
                theme::p().surface,
                Some(theme::p().border),
            );
        };
        if is_mobile_ui(ctx) {
            ui.label(
                RichText::new(tr.history_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                history_header_controls(ui)
            });
        } else {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr.history_title)
                            .font(theme::bold(25.0))
                            .color(theme::p().text),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    history_header_controls(ui)
                });
            });
        }
        ui.add_space(3.0);
        widgets::selectable_label(
            ui,
            Label::new(
                RichText::new(tr.history_subtitle)
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );
        ui.add_space(14.0);

        if clear_clicked {
            self.confirm_clear_history = true;
        }

        egui::Frame::new()
            .fill(theme::p().surface)
            .corner_radius(theme::rounded(12))
            .inner_margin(Margin::symmetric(14, 11))
            .stroke(Stroke::new(1.0, theme::p().border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    ui.label(
                        RichText::new(tr.history_filter_kind)
                            .font(theme::semibold(11.5))
                            .color(theme::p().muted),
                    );
                    for option in HistoryKindFilter::ALL {
                        if widgets::selectable_chip(
                            ui,
                            option.label(tr),
                            self.history_kind == option,
                        )
                        .clicked()
                        {
                            self.history_kind = option;
                        }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    ui.label(
                        RichText::new(tr.history_filter_date)
                            .font(theme::semibold(11.5))
                            .color(theme::p().muted),
                    );
                    for option in HistoryDateFilter::ALL {
                        if widgets::selectable_chip(
                            ui,
                            option.label(tr),
                            self.history_date == option,
                        )
                        .clicked()
                        {
                            self.history_date = option;
                        }
                    }
                });
            });
        ui.add_space(12.0);

        let now = Utc::now();
        let today = now.with_timezone(&Local).date_naive();
        let records: Vec<NotificationRecord> = {
            let kind_filter = self.history_kind;
            let date_filter = self.history_date;
            let mut list: Vec<NotificationRecord> = self
                .store
                .notifications_history
                .iter()
                .filter(|record| match kind_filter {
                    HistoryKindFilter::All => true,
                    HistoryKindFilter::Kind(kind) => record.kind == kind,
                })
                .filter(|record| {
                    let local = record.occurred_at.with_timezone(&Local);
                    match date_filter {
                        HistoryDateFilter::All => true,
                        HistoryDateFilter::Today => local.date_naive() == today,
                        HistoryDateFilter::Last7Days => {
                            record.occurred_at >= now - ChronoDuration::days(7)
                        }
                        HistoryDateFilter::Last30Days => {
                            record.occurred_at >= now - ChronoDuration::days(30)
                        }
                        HistoryDateFilter::ThisYear => local.year() == today.year(),
                    }
                })
                .cloned()
                .collect();
            list.sort_by(|a, b| b.occurred_at.cmp(&a.occurred_at));
            list
        };

        if total == 0 {
            egui::Frame::new()
                .fill(theme::p().surface)
                .corner_radius(theme::rounded(14))
                .inner_margin(Margin::same(20))
                .stroke(Stroke::new(1.0, theme::p().border))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!("🕘  {}", tr.history_empty_title))
                            .font(theme::semibold(15.0))
                            .color(theme::p().text),
                    );
                    ui.add_space(4.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(tr.history_empty_body)
                                .font(theme::regular(13.0))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                });
        } else if records.is_empty() {
            egui::Frame::new()
                .fill(theme::p().surface)
                .corner_radius(theme::rounded(14))
                .inner_margin(Margin::same(20))
                .stroke(Stroke::new(1.0, theme::p().border))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr.history_no_match)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    );
                });
        } else {
            ScrollArea::vertical()
                .id_salt("history-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                    for record in &records {
                        let (glyph, fg, bg, stroke_color) = match record.kind {
                            NotificationKind::Reminder => (
                                "⏰",
                                theme::p().warning,
                                theme::alpha(theme::p().warning, 34),
                                theme::alpha(theme::p().warning, 90),
                            ),
                            NotificationKind::Calendar => (
                                "📅",
                                theme::p().accent_hover,
                                theme::accent_soft(),
                                theme::alpha(theme::p().accent, 80),
                            ),
                            NotificationKind::FreeGame => (
                                "🎁",
                                theme::p().success,
                                theme::alpha(theme::p().success, 34),
                                theme::alpha(theme::p().success, 90),
                            ),
                        };
                        let texture = match record.kind {
                            NotificationKind::FreeGame => {
                                if let Some(url) = record.image_url.as_deref() {
                                    if freegames::is_safe_http_url(url) {
                                        self.request_history_image(ctx, record.id, url);
                                        self.history_images
                                            .get(&history_image_key(record.id))
                                            .map(|(_, texture)| texture.clone())
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            }
                            NotificationKind::Calendar => record
                                .image_url
                                .as_deref()
                                .and_then(|url| self.texture_for_image(ctx, url)),
                            NotificationKind::Reminder => None,
                        };
                        let compact = is_mobile_ui(ctx);
                        let chip_label = if record.kind == NotificationKind::FreeGame {
                            tr.notification_kind_label(record.kind).to_string()
                        } else {
                            format!("{glyph}  {}", tr.notification_kind_label(record.kind))
                        };
                        egui::Frame::new()
                            .fill(theme::p().surface)
                            .corner_radius(theme::rounded(14))
                            .inner_margin(Margin::symmetric(if compact { 12 } else { 14 }, 12))
                            .stroke(Stroke::new(1.0, theme::p().border))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                if compact {
                                    let thumb = notification_thumb_ui(
                                        ui,
                                        texture.as_ref(),
                                        glyph,
                                        fg,
                                        bg,
                                        vec2(104.0, 72.0),
                                    );
                                    if thumb.clicked() {
                                        if let Some(texture) = &texture {
                                            preview_image = Some(ImagePreview {
                                                texture: texture.clone(),
                                                title: record.title.clone(),
                                            });
                                        }
                                    }
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        widgets::category_chip(
                                            ui,
                                            &chip_label,
                                            fg,
                                            bg,
                                            Some(stroke_color),
                                        );
                                        if widgets::button_sized(
                                            ui,
                                            &format!("🗑  {}", tr.history_remove),
                                            ButtonKind::DangerGhost,
                                            30.0,
                                            12.0,
                                        )
                                        .clicked()
                                        {
                                            remove_id = Some(record.id);
                                        }
                                    });
                                    ui.add_space(6.0);
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(&record.title)
                                                .font(theme::semibold(14.5))
                                                .color(theme::p().text),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(2.0);
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.format_local_full_with(
                                                record.occurred_at,
                                                date_format,
                                                time_format,
                                            ))
                                            .font(theme::regular(12.0))
                                            .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    if !record.body.trim().is_empty() {
                                        ui.add_space(5.0);
                                        widgets::selectable_label(
                                            ui,
                                            Label::new(
                                                RichText::new(&record.body)
                                                    .font(theme::regular(13.0))
                                                    .color(theme::p().text_soft),
                                            )
                                            .wrap(),
                                        );
                                    }
                                    if let Some(link) = record
                                        .link
                                        .as_deref()
                                        .map(str::trim)
                                        .filter(|link| !link.is_empty())
                                    {
                                        ui.add_space(6.0);
                                        let shown = display_link(link);
                                        if widgets::chip_link(
                                            ui,
                                            &format!("🔗  {shown}"),
                                            theme::p().cyan,
                                            theme::cyan_soft(),
                                            theme::alpha(theme::p().cyan, 54),
                                        )
                                        .on_hover_text(tr.open_link_hint)
                                        .clicked()
                                        {
                                            open_link = Some(link.to_string());
                                        }
                                    }
                                } else {
                                    ui.horizontal_top(|ui| {
                                        let thumb = notification_thumb_ui(
                                            ui,
                                            texture.as_ref(),
                                            glyph,
                                            fg,
                                            bg,
                                            vec2(124.0, 86.0),
                                        );
                                        if thumb.clicked() {
                                            if let Some(texture) = &texture {
                                                preview_image = Some(ImagePreview {
                                                    texture: texture.clone(),
                                                    title: record.title.clone(),
                                                });
                                            }
                                        }
                                        ui.add_space(12.0);
                                        ui.vertical(|ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                widgets::category_chip(
                                                    ui,
                                                    &chip_label,
                                                    fg,
                                                    bg,
                                                    Some(stroke_color),
                                                );
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if widgets::button_sized(
                                                            ui,
                                                            &format!("🗑  {}", tr.history_remove),
                                                            ButtonKind::DangerGhost,
                                                            26.0,
                                                            11.5,
                                                        )
                                                        .clicked()
                                                        {
                                                            remove_id = Some(record.id);
                                                        }
                                                    },
                                                );
                                            });
                                            ui.add_space(6.0);
                                            widgets::selectable_label(
                                                ui,
                                                Label::new(
                                                    RichText::new(&record.title)
                                                        .font(theme::semibold(14.5))
                                                        .color(theme::p().text),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(2.0);
                                            ui.label(
                                                RichText::new(tr.format_local_full_with(
                                                    record.occurred_at,
                                                    date_format,
                                                    time_format,
                                                ))
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                            );
                                            if !record.body.trim().is_empty() {
                                                ui.add_space(5.0);
                                                widgets::selectable_label(
                                                    ui,
                                                    Label::new(
                                                        RichText::new(&record.body)
                                                            .font(theme::regular(13.0))
                                                            .color(theme::p().text_soft),
                                                    )
                                                    .wrap(),
                                                );
                                            }
                                            if let Some(link) = record
                                                .link
                                                .as_deref()
                                                .map(str::trim)
                                                .filter(|link| !link.is_empty())
                                            {
                                                ui.add_space(6.0);
                                                let shown = display_link(link);
                                                if widgets::chip_link(
                                                    ui,
                                                    &format!("🔗  {shown}"),
                                                    theme::p().cyan,
                                                    theme::cyan_soft(),
                                                    theme::alpha(theme::p().cyan, 54),
                                                )
                                                .on_hover_text(tr.open_link_hint)
                                                .clicked()
                                                {
                                                    open_link = Some(link.to_string());
                                                }
                                            }
                                        });
                                    });
                                }
                            });
                        ui.add_space(8.0);
                    }
                    ui.add_space(4.0);
                });
        }

        if let Some(preview) = preview_image {
            self.image_preview = Some(preview);
        }
        if let Some(id) = remove_id {
            self.store
                .notifications_history
                .retain(|record| record.id != id);
            self.prune_game_images();
            self.persist();
            let message = self.tr().history_removed_toast;
            self.toast(ToastKind::Info, message);
        }
        if let Some(link) = open_link {
            self.open_link(&link);
        }
    }

    fn free_games_view(&mut self, ui: &mut Ui, ctx: &Context) {
        if !self.free_games_fetching && self.free_games_last_attempt.is_none() {
            self.start_free_games_fetch(ctx, false);
        }
        self.queue_game_images(ctx);
        let textures: HashMap<String, TextureHandle> = self
            .game_images
            .iter()
            .map(|(id, (_, texture))| (id.clone(), texture.clone()))
            .collect();
        let tr = self.tr();
        let now = self.now;
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let fg_settings = self.store.settings.free_games.clone();
        let alerts_enabled = fg_settings.enabled;
        let filters_active =
            fg_settings.platform != PlatformFilter::All || !fg_settings.excluded_stores.is_empty();
        let active_count = self
            .free_games
            .iter()
            .filter(|game| game.is_active(now) && game.matches_settings(&fg_settings))
            .count();
        let mut new_alerts_enabled: Option<bool> = None;
        let mut refresh = false;
        let mut open_online = false;
        let mut open_last_checked_info = false;
        let mut open_url: Option<String> = None;
        let mut preview_image: Option<ImagePreview> = None;

        let mobile_layout = is_mobile_ui(ctx);
        let control_height = 38.0;
        let control_font = 13.0;
        let mut free_games_left_controls = |ui: &mut Ui| {
            if filters_active {
                widgets::chip(
                    ui,
                    &format!("⚙  {}", tr.free_games_filters_active),
                    theme::p().accent_hover,
                    theme::accent_soft(),
                    Some(theme::alpha(theme::p().accent, 70)),
                );
            }
            if widgets::button_sized(
                ui,
                &format!("🌐  {}", tr.free_games_online_title),
                ButtonKind::Secondary,
                control_height,
                control_font,
            )
            .clicked()
            {
                open_online = true;
            }
        };
        let mut free_games_right_controls = |ui: &mut Ui| {
            let label = if self.free_games_fetching {
                tr.free_games_refreshing
            } else {
                tr.free_games_refresh
            };
            let last_checked_label = format!("📌  {}", tr.free_games_last_checked);
            let loading_first = self.free_games_fetching && self.free_games_last_checked.is_none();
            let (status_text, status_color) = if loading_first {
                (tr.free_games_loading.to_string(), theme::p().accent_hover)
            } else if let Some(checked) = self.free_games_last_checked {
                (
                    tr.format_local_full_with(checked, date_format, time_format),
                    theme::p().muted,
                )
            } else {
                (tr.free_games_never_checked.to_string(), theme::p().muted)
            };
            if mobile_layout {
                if widgets::button_full(
                    ui,
                    &format!("🔄  {label}"),
                    ButtonKind::Primary,
                    control_height,
                )
                .clicked()
                    && !self.free_games_fetching
                {
                    refresh = true;
                }
                ui.add_space(8.0);
                if widgets::button_full(
                    ui,
                    &last_checked_label,
                    ButtonKind::Secondary,
                    control_height,
                )
                .clicked()
                {
                    open_last_checked_info = true;
                }
                ui.add_space(4.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(status_text)
                            .font(theme::regular(12.0))
                            .color(status_color),
                    )
                    .wrap(),
                );
                return;
            }
            // Controls are laid out right-to-left, so the last added item is
            // the leftmost one: last checked, refresh.
            if widgets::button_sized(
                ui,
                &format!("🔄  {label}"),
                ButtonKind::Primary,
                control_height,
                control_font,
            )
            .clicked()
                && !self.free_games_fetching
            {
                refresh = true;
            }
            let button_width = ui
                .painter()
                .layout_no_wrap(
                    last_checked_label.clone(),
                    theme::medium(control_font),
                    theme::p().text,
                )
                .size()
                .x
                + control_height * 0.44 * 2.0;
            let status_width = ui
                .painter()
                .layout_no_wrap(status_text.clone(), theme::regular(12.0), status_color)
                .size()
                .x;
            ui.allocate_ui_with_layout(
                vec2(button_width.max(status_width).ceil(), 0.0),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
                    if widgets::button_sized(
                        ui,
                        &last_checked_label,
                        ButtonKind::Secondary,
                        control_height,
                        control_font,
                    )
                    .clicked()
                    {
                        open_last_checked_info = true;
                    }
                    ui.label(
                        RichText::new(status_text)
                            .font(theme::regular(12.0))
                            .color(status_color),
                    );
                },
            );
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(
                RichText::new(tr.free_games_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            widgets::chip(
                ui,
                &format!("🎁  {}", tr.free_games_active_count(active_count)),
                theme::p().muted,
                theme::p().surface,
                Some(theme::p().border),
            );
        });
        ui.add_space(4.0);
        widgets::selectable_label(
            ui,
            Label::new(
                RichText::new(tr.free_games_subtitle)
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );

        ui.add_space(12.0);
        if mobile_layout {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                free_games_left_controls(ui);
            });
            ui.add_space(8.0);
            free_games_right_controls(ui);
        } else {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                free_games_left_controls(ui);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    free_games_right_controls(ui);
                });
            });
        }
        if open_online {
            self.free_games_online_open = true;
        }
        if open_last_checked_info {
            self.free_games_last_checked_open = true;
        }
        ui.add_space(12.0);

        setting_row(
            ui,
            tr.free_games_alerts_title,
            &tr.free_games_alerts_desc_for(fg_settings.check_interval_minutes),
            |ui| {
                let mut value = alerts_enabled;
                if widgets::toggle(ui, &mut value, tr.free_games_alerts_title).changed() {
                    new_alerts_enabled = Some(value);
                }
            },
        );

        if self.free_games_error {
            ui.add_space(8.0);
            ui.label(
                RichText::new(tr.free_games_fetch_failed)
                    .font(theme::medium(12.5))
                    .color(theme::p().danger_bright),
            );
        }

        ui.add_space(12.0);

        let games = self.free_games.clone();
        let loading = self.free_games_fetching && games.is_empty();
        ScrollArea::vertical()
            .id_salt("free-games-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                if loading {
                    ui.add_space(40.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("🔄")
                                .font(theme::bold(34.0))
                                .color(theme::p().faint),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr.free_games_loading)
                                .font(theme::semibold(16.0))
                                .color(theme::p().text),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr.free_games_load_hint)
                                .font(theme::regular(13.0))
                                .color(theme::p().muted),
                        );
                    });
                    return;
                }
                let active: Vec<&FreeGame> = games
                    .iter()
                    .filter(|game| game.is_active(now) && game.matches_settings(&fg_settings))
                    .collect();
                let upcoming: Vec<&FreeGame> = games
                    .iter()
                    .filter(|game| game.is_upcoming(now) && game.matches_settings(&fg_settings))
                    .collect();
                if active.is_empty() && upcoming.is_empty() {
                    let hidden_by_filters = games
                        .iter()
                        .any(|game| game.is_active(now) || game.is_upcoming(now));
                    let (empty_title, empty_body) = if hidden_by_filters {
                        (tr.free_games_no_match_title, tr.free_games_no_match_body)
                    } else {
                        (tr.free_games_empty_title, tr.free_games_empty_body)
                    };
                    egui::Frame::new()
                        .fill(theme::p().surface)
                        .corner_radius(theme::rounded(14))
                        .inner_margin(Margin::same(22))
                        .stroke(Stroke::new(1.0, theme::p().border))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("🎁")
                                        .font(theme::bold(36.0))
                                        .color(theme::p().faint),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(empty_title)
                                        .font(theme::semibold(16.0))
                                        .color(theme::p().text),
                                );
                                ui.add_space(6.0);
                                widgets::selectable_label(
                                    ui,
                                    Label::new(
                                        RichText::new(empty_body)
                                            .font(theme::regular(13.0))
                                            .color(theme::p().muted),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                } else {
                    if !upcoming.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr.free_games_upcoming_section)
                                    .font(theme::semibold(11.5))
                                    .color(theme::p().text_soft),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(tr.free_games_active_count(upcoming.len()))
                                    .font(theme::regular(11.5))
                                    .color(theme::p().faint),
                            );
                        });
                        ui.add_space(4.0);
                        for game in &upcoming {
                            let store_icon = self.brand_icons.store(&game.store);
                            if free_game_card_ui(
                                ui,
                                game,
                                tr,
                                true,
                                textures.get(&game.id),
                                store_icon,
                                date_format,
                                time_format,
                                &mut preview_image,
                            ) {
                                open_url = Some(game.url.clone());
                            }
                            ui.add_space(10.0);
                        }
                    }
                    if !active.is_empty() {
                        if !upcoming.is_empty() {
                            ui.add_space(8.0);
                        }
                        ui.horizontal(|ui| {
                            widgets::section_label(ui, tr.free_games_active_section);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(tr.free_games_active_count(active.len()))
                                    .font(theme::regular(11.5))
                                    .color(theme::p().faint),
                            );
                        });
                        ui.add_space(4.0);
                        for game in &active {
                            let store_icon = self.brand_icons.store(&game.store);
                            if free_game_card_ui(
                                ui,
                                game,
                                tr,
                                false,
                                textures.get(&game.id),
                                store_icon,
                                date_format,
                                time_format,
                                &mut preview_image,
                            ) {
                                open_url = Some(game.url.clone());
                            }
                            ui.add_space(10.0);
                        }
                    }
                }
                ui.add_space(10.0);
            });

        if let Some(preview) = preview_image {
            self.image_preview = Some(preview);
        }
        if let Some(value) = new_alerts_enabled {
            self.apply_free_games_enabled(ctx, value);
        }
        if refresh {
            self.start_free_games_fetch(ctx, true);
        }
        if let Some(url) = open_url {
            self.open_link(&url);
        }
    }

    fn empty_state(&mut self, ui: &mut Ui, no_reminders: bool, query: &str) {
        let tr = self.tr();
        ui.add_space(46.0);
        ui.vertical_centered(|ui| {
            if no_reminders {
                if let Some(texture) = self.icon_texture.clone() {
                    widgets::app_mark_framed(
                        ui,
                        &texture,
                        86.0,
                        theme::p().surface_3,
                        Some(theme::p().border_strong),
                    );
                }
                ui.add_space(18.0);
                ui.label(
                    RichText::new(tr.hero_title)
                        .font(theme::bold(22.0))
                        .color(theme::p().text),
                );
                ui.add_space(8.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(tr.hero_body)
                            .font(theme::regular(14.0))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(18.0);
                if widgets::button_sized(
                    ui,
                    &format!("+  {}", tr.hero_cta),
                    ButtonKind::Primary,
                    44.0,
                    14.0,
                )
                .clicked()
                {
                    self.open_new_editor();
                }
            } else if !query.is_empty() {
                ui.label(
                    RichText::new("🔍")
                        .font(theme::bold(38.0))
                        .color(theme::p().faint),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(tr.search_empty_title)
                        .font(theme::bold(20.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.search_empty_body(self.search.trim()))
                        .font(theme::regular(13.5))
                        .color(theme::p().muted),
                );
                ui.add_space(14.0);
                if widgets::button_sized(ui, tr.clear_search, ButtonKind::Secondary, 38.0, 13.5)
                    .clicked()
                {
                    self.search.clear();
                }
            } else {
                let (glyph, title, description) = match self.filter {
                    Filter::Due => ("🎉", tr.empty_due_title, tr.empty_due_body),
                    Filter::Active => ("⏸", tr.empty_active_title, tr.empty_active_body),
                    Filter::Paused => ("▶", tr.empty_paused_title, tr.empty_paused_body),
                    Filter::All => ("📋", tr.empty_all_title, tr.empty_all_body),
                };
                ui.label(
                    RichText::new(glyph)
                        .font(theme::bold(38.0))
                        .color(theme::p().faint),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(title)
                        .font(theme::bold(20.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(description)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(14.0);
                if widgets::button_sized(ui, tr.view_all, ButtonKind::Secondary, 38.0, 13.5)
                    .clicked()
                {
                    self.filter = Filter::All;
                }
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Cartão de lembrete
// ---------------------------------------------------------------------------

fn reminder_card_ui(
    ui: &mut Ui,
    reminder: &Reminder,
    now: DateTime<Utc>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<CardAction> {
    let completed = reminder.is_completed();
    let due = reminder.is_due(now);
    let paused = !reminder.active && !completed;
    let total = reminder.notifications_per_cycle();
    let palette = theme::p();

    let fill = if due {
        theme::danger_soft()
    } else {
        palette.surface
    };
    let stroke = if due {
        Stroke::new(1.0, theme::alpha(palette.danger, 90))
    } else {
        Stroke::new(1.0, palette.border)
    };
    let due_soft = theme::alpha(palette.danger, if palette.dark { 46 } else { 34 });
    let compact = ui.available_width() < 560.0;

    let mut action: Option<CardAction> = None;

    egui::Frame::new()
        .fill(fill)
        .corner_radius(theme::rounded(16))
        .inner_margin(Margin::same(if compact { 13 } else { 18 }))
        .stroke(stroke)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                // Selo com ícone do estado
                let (badge_glyph, badge_fg, badge_bg) = if completed {
                    ("✓", palette.success_fg, palette.success)
                } else if due {
                    ("⏰", palette.danger_bright, due_soft)
                } else if paused {
                    ("⏸", theme::p().muted, theme::p().surface_2)
                } else {
                    ("🔔", theme::p().accent_hover, theme::accent_soft())
                };
                reminder_badge(ui, badge_glyph, badge_fg, badge_bg);
                ui.add_space(if compact { 4.0 } else { 6.0 });

                ui.vertical(|ui| {
                    let (pill_bg, pill_fg) = if completed {
                        (palette.success, palette.success_fg)
                    } else if due {
                        (due_soft, palette.danger_bright)
                    } else if paused {
                        (theme::p().surface_2, theme::p().muted)
                    } else {
                        (theme::accent_soft(), theme::p().accent_hover)
                    };
                    let title_color = if paused || completed {
                        theme::p().text_soft
                    } else {
                        theme::p().text
                    };
                    // Linha do título + pill de status
                    if compact {
                        widgets::selectable_label(
                            ui,
                            Label::new(
                                RichText::new(&reminder.title)
                                    .font(theme::semibold(16.5))
                                    .color(title_color),
                            )
                            .wrap(),
                        );
                        ui.add_space(5.0);
                        widgets::pill(ui, &reminder.status_label(now, tr), pill_bg, pill_fg);
                    } else {
                        let row_width = ui.available_width();
                        ui.horizontal(|ui| {
                            ui.set_width(row_width);
                            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                widgets::pill(
                                    ui,
                                    &reminder.status_label(now, tr),
                                    pill_bg,
                                    pill_fg,
                                );
                                ui.add_space(4.0);
                                let title_width = ui.available_width().max(80.0);
                                ui.allocate_ui_with_layout(
                                    vec2(title_width, 24.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        widgets::selectable_label(
                                            ui,
                                            Label::new(
                                                RichText::new(&reminder.title)
                                                    .font(theme::semibold(16.5))
                                                    .color(title_color),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                            });
                        });
                    }

                    if !reminder.notes.is_empty() {
                        ui.add_space(6.0);
                        widgets::selectable_label(
                            ui,
                            Label::new(
                                RichText::new(&reminder.notes)
                                    .font(theme::regular(13.5))
                                    .color(if due {
                                        palette.text_soft
                                    } else {
                                        palette.muted
                                    }),
                            )
                            .wrap(),
                        );
                    }

                    // Chips informativos
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                        widgets::chip(
                            ui,
                            &format!("🔁  {}", reminder.interval_phrase(tr)),
                            theme::p().accent_hover,
                            theme::accent_soft(),
                            None,
                        );
                        if reminder.one_time {
                            widgets::chip(
                                ui,
                                &format!("🎯  {}", tr.one_time_chip),
                                theme::p().cyan,
                                theme::cyan_soft(),
                                None,
                            );
                        } else if let Some(repeat) = reminder.repeat_phrase(tr) {
                            widgets::chip(
                                ui,
                                &format!("⏱  {repeat}"),
                                theme::p().cyan,
                                theme::cyan_soft(),
                                None,
                            );
                        }
                        if !reminder.link.is_empty() {
                            let shown = display_link(&reminder.link);
                            if widgets::chip_link(
                                ui,
                                &format!("🔗  {shown}"),
                                theme::p().cyan,
                                theme::cyan_soft(),
                                theme::alpha(theme::p().cyan, 54),
                            )
                            .on_hover_text(tr.open_link_hint)
                            .clicked()
                            {
                                action = Some(CardAction::OpenLink(reminder.link.clone()));
                            }
                        }
                    });

                    // Barra de progresso do ciclo
                    ui.add_space(12.0);
                    let bar_color = if completed {
                        palette.success
                    } else if due {
                        palette.danger_bright
                    } else if paused {
                        theme::p().faint
                    } else {
                        theme::p().accent
                    };
                    widgets::progress_bar(ui, reminder.progress(now), bar_color, 8.0);

                    // Próximo lembrete + contagem regressiva
                    ui.add_space(9.0);
                    if completed {
                        ui.label(
                            RichText::new(tr.status_completed)
                                .font(theme::medium(12.5))
                                .color(theme::p().muted),
                        );
                    } else {
                        let due_text = tr.next_reminder_label(&tr.format_local_full_with(
                            reminder.next_due(),
                            date_format,
                            time_format,
                        ));
                        let countdown = reminder.countdown_label(now, tr);
                        let countdown_color = if due {
                            palette.danger_bright
                        } else if paused {
                            theme::p().faint
                        } else {
                            theme::p().cyan
                        };
                        let due_color = if due {
                            palette.text_soft
                        } else {
                            palette.muted
                        };
                        if compact {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(5.0, 2.0);
                                widgets::selectable_label(
                                    ui,
                                    Label::new(
                                        RichText::new(due_text)
                                            .font(theme::medium(12.5))
                                            .color(due_color),
                                    )
                                    .wrap(),
                                );
                                widgets::selectable_label(
                                    ui,
                                    Label::new(
                                        RichText::new(countdown)
                                            .font(theme::semibold(12.5))
                                            .color(countdown_color),
                                    )
                                    .wrap(),
                                );
                            });
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(due_text)
                                        .font(theme::medium(12.5))
                                        .color(due_color),
                                );
                                ui.label(
                                    RichText::new("•")
                                        .font(theme::regular(12.5))
                                        .color(theme::p().faint),
                                );
                                ui.label(
                                    RichText::new(countdown)
                                        .font(theme::semibold(12.5))
                                        .color(countdown_color),
                                );
                            });
                        }
                    }

                    // Ações
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    if compact {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                            if !completed
                                && widgets::button_sized(
                                    ui,
                                    &format!("✔  {}", tr.checked),
                                    ButtonKind::Success,
                                    34.0,
                                    12.5,
                                )
                                .on_hover_text(tr.checked_hint)
                                .clicked()
                            {
                                action = Some(CardAction::Check(reminder.id));
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("✎  {}", tr.edit),
                                ButtonKind::Secondary,
                                34.0,
                                12.5,
                            )
                            .clicked()
                            {
                                action = Some(CardAction::Edit(reminder.id));
                            }
                            if !completed {
                                let (pause_glyph, pause_tip) = if reminder.active {
                                    ("⏸", tr.pause_hint)
                                } else {
                                    ("▶", tr.resume_hint)
                                };
                                if widgets::icon_button(ui, pause_glyph, ButtonKind::Ghost, 34.0)
                                    .on_hover_text(pause_tip)
                                    .clicked()
                                {
                                    action = Some(CardAction::Toggle(reminder.id));
                                }
                            }
                            if widgets::icon_button(ui, "🗑", ButtonKind::DangerGhost, 34.0)
                                .on_hover_text(tr.delete_hint)
                                .clicked()
                            {
                                action = Some(CardAction::Delete(reminder.id));
                            }
                            if due && total > 1 {
                                ui.label(
                                    RichText::new(tr.alert_progress(
                                        reminder.notified.max(1).min(total),
                                        total,
                                    ))
                                    .font(theme::medium(12.0))
                                    .color(theme::p().danger_bright),
                                );
                            }
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::icon_button(ui, "🗑", ButtonKind::DangerGhost, 36.0)
                                    .on_hover_text(tr.delete_hint)
                                    .clicked()
                                {
                                    action = Some(CardAction::Delete(reminder.id));
                                }
                                if !completed {
                                    let (pause_glyph, pause_tip) = if reminder.active {
                                        ("⏸", tr.pause_hint)
                                    } else {
                                        ("▶", tr.resume_hint)
                                    };
                                    if widgets::icon_button(
                                        ui,
                                        pause_glyph,
                                        ButtonKind::Ghost,
                                        36.0,
                                    )
                                    .on_hover_text(pause_tip)
                                    .clicked()
                                    {
                                        action = Some(CardAction::Toggle(reminder.id));
                                    }
                                }
                                if widgets::button_sized(
                                    ui,
                                    &format!("✎  {}", tr.edit),
                                    ButtonKind::Secondary,
                                    36.0,
                                    13.0,
                                )
                                .clicked()
                                {
                                    action = Some(CardAction::Edit(reminder.id));
                                }
                                if !completed
                                    && widgets::button_sized(
                                        ui,
                                        &format!("✔  {}", tr.checked),
                                        ButtonKind::Success,
                                        36.0,
                                        13.0,
                                    )
                                    .on_hover_text(tr.checked_hint)
                                    .clicked()
                                {
                                    action = Some(CardAction::Check(reminder.id));
                                }

                                if due && total > 1 {
                                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(tr.alert_progress(
                                                reminder.notified.max(1).min(total),
                                                total,
                                            ))
                                            .font(theme::medium(12.0))
                                            .color(theme::p().danger_bright),
                                        );
                                    });
                                }
                            });
                        });
                    }
                });
            });
        });

    action
}

fn reminder_badge(ui: &mut Ui, glyph: &str, fg: Color32, bg: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, theme::rounded(13), bg);
    let galley = painter.layout_no_wrap(glyph.to_string(), theme::semibold(20.0), fg);
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
}

// ---------------------------------------------------------------------------
// Cartões da lista de notificações pendentes
// ---------------------------------------------------------------------------

fn multi_popup_card_shell(ui: &mut Ui, accent: Color32, add: impl FnOnce(&mut Ui)) {
    let palette = theme::p();
    let fill = theme::blend(
        palette.surface_2,
        accent,
        if palette.dark { 0.06 } else { 0.04 },
    );
    egui::Frame::new()
        .fill(fill)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(12, 10))
        .stroke(Stroke::new(1.0, palette.border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn multi_event_card_ui(
    ui: &mut Ui,
    id: Uuid,
    event: &CalendarEvent,
    date: NaiveDate,
    texture: Option<&TextureHandle>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<PopupAction> {
    let palette = theme::p();
    let mut action: Option<PopupAction> = None;
    multi_popup_card_shell(ui, palette.accent, |ui| {
        ui.horizontal(|ui| {
            let thumb = notification_thumb_ui(
                ui,
                texture,
                "📅",
                palette.accent_hover,
                theme::accent_soft(),
                vec2(76.0, 62.0),
            );
            if thumb.clicked() {
                if let Some(texture) = texture {
                    action = Some(PopupAction::PreviewImage(ImagePreview {
                        texture: texture.clone(),
                        title: event.title.clone(),
                    }));
                }
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    widgets::category_chip(
                        ui,
                        &format!("📅  {}", tr.notify_category_calendar),
                        palette.accent_hover,
                        theme::accent_soft(),
                        Some(theme::alpha(palette.accent, 80)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.popup_remove,
                            ButtonKind::DangerGhost,
                            28.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::DismissEvent(id));
                        }
                    });
                });
                ui.add_space(3.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&event.title)
                            .font(theme::semibold(14.5))
                            .color(palette.text),
                    )
                    .wrap(),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!(
                        "{}  •  {}",
                        tr.format_date_long_with(date, date_format),
                        tr.format_time_with(event.hour, event.minute, time_format)
                    ))
                    .font(theme::regular(11.5))
                    .color(palette.accent_hover),
                );
                if !event.description.is_empty() {
                    ui.add_space(3.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(truncate_chars(&event.description, 150))
                                .font(theme::regular(12.0))
                                .color(palette.muted),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            &format!("📅  {}", tr.popup_open_calendar),
                            ButtonKind::Secondary,
                            30.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::OpenEvent(id));
                        }
                    });
                });
            });
        });
    });
    action
}

fn multi_reminder_card_ui(
    ui: &mut Ui,
    item: &Fired,
    due: Option<DateTime<Utc>>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<PopupAction> {
    let palette = theme::p();
    let mut action: Option<PopupAction> = None;
    multi_popup_card_shell(ui, palette.warning, |ui| {
        ui.horizontal(|ui| {
            notification_thumb_ui(
                ui,
                None,
                "⏰",
                palette.warning,
                theme::alpha(palette.warning, 34),
                vec2(76.0, 62.0),
            );
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    widgets::category_chip(
                        ui,
                        &format!("⏰  {}", tr.notify_category_reminder),
                        palette.warning,
                        theme::alpha(palette.warning, 34),
                        Some(theme::alpha(palette.warning, 90)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.popup_remove,
                            ButtonKind::DangerGhost,
                            28.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::DismissReminder {
                                id: item.id,
                                seq: item.seq,
                            });
                        }
                    });
                });
                ui.add_space(3.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&item.title)
                            .font(theme::semibold(14.5))
                            .color(palette.text),
                    )
                    .wrap(),
                );
                if let Some(due) = due {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(tr.format_local_full_with(due, date_format, time_format))
                            .font(theme::regular(11.5))
                            .color(palette.accent_hover),
                    );
                }
                if !item.body.is_empty() {
                    ui.add_space(3.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(truncate_chars(&item.body, 160))
                                .font(theme::regular(12.0))
                                .color(palette.text_soft),
                        )
                        .wrap(),
                    );
                }
                if !item.notes.is_empty() {
                    ui.add_space(2.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(truncate_chars(&item.notes, 110))
                                .font(theme::regular(11.5))
                                .color(palette.muted),
                        )
                        .wrap(),
                    );
                }
                if !item.link.is_empty() {
                    ui.add_space(4.0);
                    let shown = display_link(&item.link);
                    if widgets::chip_link(
                        ui,
                        &format!("🔗  {shown}"),
                        palette.cyan,
                        theme::cyan_soft(),
                        theme::alpha(palette.cyan, 54),
                    )
                    .on_hover_text(tr.open_link_hint)
                    .clicked()
                    {
                        action = Some(PopupAction::OpenLink(item.link.clone()));
                    }
                }
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    if widgets::button_sized(
                        ui,
                        &format!("⏰  {}", tr.popup_reminder_open),
                        ButtonKind::Secondary,
                        30.0,
                        12.0,
                    )
                    .clicked()
                    {
                        action = Some(PopupAction::OpenReminder(item.id));
                    }
                    if widgets::button_sized(
                        ui,
                        &format!("✅  {}", tr.toast_done),
                        ButtonKind::Success,
                        30.0,
                        12.0,
                    )
                    .clicked()
                    {
                        action = Some(PopupAction::DoneReminder(item.id));
                    }
                });
            });
        });
    });
    action
}

fn multi_free_game_card_ui(
    ui: &mut Ui,
    game: &FreeGame,
    cover: Option<&TextureHandle>,
    store_icon: Option<&TextureHandle>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<PopupAction> {
    let palette = theme::p();
    let ends = game
        .end_at
        .map(|end| tr.format_local_full_with(end, date_format, time_format));
    let mut action: Option<PopupAction> = None;
    multi_popup_card_shell(ui, palette.success, |ui| {
        ui.horizontal(|ui| {
            let cover_response = free_game_cover_ui(ui, cover, vec2(76.0, 62.0), 8);
            if cover_response.clicked() {
                if let Some(texture) = cover {
                    action = Some(PopupAction::PreviewImage(ImagePreview {
                        texture: texture.clone(),
                        title: game.title.clone(),
                    }));
                }
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    widgets::category_chip(
                        ui,
                        tr.notify_category_free_game,
                        palette.success,
                        theme::success_soft(),
                        Some(theme::alpha(palette.success, 100)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.popup_remove,
                            ButtonKind::DangerGhost,
                            28.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::DismissGame(game.id.clone()));
                        }
                    });
                });
                ui.add_space(3.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&game.title)
                            .font(theme::semibold(14.5))
                            .color(palette.text),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    widgets::chip_icon(
                        ui,
                        store_icon,
                        "🎮",
                        game.store,
                        palette.muted,
                        palette.surface_2,
                        Some(palette.border),
                    );
                    if game.key_giveaway {
                        widgets::chip(
                            ui,
                            &format!("🎯  {}", tr.free_games_kind_key),
                            theme::key_giveaway_fg(),
                            theme::key_giveaway_soft(),
                            Some(theme::key_giveaway_stroke()),
                        );
                    } else if game.kind == FreeGameKind::EarlyAccess {
                        widgets::chip(
                            ui,
                            &format!("✨  {}", tr.free_games_kind_early_access),
                            palette.accent_hover,
                            theme::accent_soft(),
                            Some(theme::alpha(palette.accent, 80)),
                        );
                    }
                    if let Some(worth) = &game.worth {
                        widgets::chip(
                            ui,
                            &format!("💰  {worth}"),
                            palette.muted,
                            palette.surface_2,
                            Some(palette.border),
                        );
                    }
                });
                if let Some(ends) = &ends {
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!("📌  {} {ends}", tr.free_games_ends_label))
                            .font(theme::regular(11.5))
                            .color(palette.accent_hover),
                    );
                }
                if !game.description.is_empty() {
                    ui.add_space(3.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(truncate_chars(&game.description, 150))
                                .font(theme::regular(12.0))
                                .color(palette.muted),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            &format!("🔗  {}", tr.free_games_open_offer),
                            ButtonKind::Secondary,
                            30.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::OpenGame(game.id.clone()));
                        }
                    });
                });
            });
        });
    });
    action
}

// ---------------------------------------------------------------------------
// Modais
// ---------------------------------------------------------------------------

fn modal_width(ctx: &Context, max: f32) -> f32 {
    (ctx.content_rect().width() - 40.0).clamp(240.0, max)
}

fn mobile_menu_button(ui: &mut Ui) -> bool {
    let size = 34.0;
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let bg = if response.is_pointer_button_down_on() || response.hovered() {
        theme::p().surface_3
    } else {
        theme::p().surface_2
    };
    ui.painter().rect_filled(rect, theme::rounded(10), bg);
    ui.painter().rect_stroke(
        rect,
        theme::rounded(10),
        Stroke::new(
            1.0,
            if response.hovered() {
                theme::p().border_strong
            } else {
                theme::p().border
            },
        ),
        egui::StrokeKind::Inside,
    );
    let painter = ui.painter();
    let color = theme::p().text;
    let cx = rect.center().x;
    let w = 15.0;
    for offset in [-5.0, 0.0, 5.0] {
        let y = rect.center().y + offset;
        painter.line_segment(
            [pos2(cx - w / 2.0, y), pos2(cx + w / 2.0, y)],
            Stroke::new(1.8, color),
        );
    }
    response.clicked()
}

fn modal_frame(ctx: &Context) -> egui::Frame {
    let margin = if ctx.content_rect().height() < 300.0 {
        8
    } else if is_compact_ui(ctx) {
        14
    } else {
        24
    };
    egui::Frame::new()
        .fill(theme::p().surface)
        .corner_radius(theme::rounded(18))
        .inner_margin(Margin::same(margin))
        .stroke(Stroke::new(1.0, theme::p().border_strong))
        .shadow(Shadow {
            offset: [0, 14],
            blur: 44,
            spread: 2,
            color: theme::p().shadow,
        })
}

fn modal_label(ui: &mut Ui, text: &str) {
    widgets::selectable_label(
        ui,
        Label::new(
            RichText::new(text)
                .font(theme::semibold(12.5))
                .color(theme::p().text_soft),
        )
        .wrap(),
    );
}

fn modal_title(ui: &mut Ui, title: &str, subtitle: &str) {
    let very_short = ui.ctx().content_rect().height() < 300.0;
    widgets::selectable_label(
        ui,
        Label::new(
            RichText::new(title)
                .font(theme::bold(if very_short { 17.0 } else { 20.0 }))
                .color(theme::p().text),
        )
        .wrap(),
    );
    // Mantém a mesma quantidade de widgets/IDs em todos os modos: o campo
    // focado dentro do ScrollArea não pode perder o foco quando o teclado abre.
    ui.scope(|ui| {
        if !very_short {
            ui.add_space(2.0);
            widgets::selectable_label(
                ui,
                Label::new(
                    RichText::new(subtitle)
                        .font(theme::regular(13.0))
                        .color(theme::p().muted),
                )
                .wrap(),
            );
        }
    });
    ui.add_space(if very_short { 4.0 } else { 16.0 });
}

impl RemindersApp {
    fn editor_modal(&mut self, ctx: &Context) {
        if self.dialog_open() {
            return;
        }
        let now = self.now;
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let mut close = false;
        let mut submit = false;

        {
            let Some(editor) = self.editor.as_mut() else {
                return;
            };
            let is_new = matches!(editor.target, EditorTarget::New);
            let compact = is_compact_ui(ctx);
            let very_short = ctx.content_rect().height() < 300.0;
            let stack_footer = compact && ctx.content_rect().width() < 600.0;

            let response = egui::Modal::new(Id::unique("editor-modal"))
                .frame(modal_frame(ctx))
                .backdrop_color(theme::p().backdrop)
                .show(ctx, |ui| {
                    ui.set_width(modal_width(ctx, 540.0));
                    if is_new {
                        modal_title(ui, tr.editor_new_title, tr.editor_new_subtitle);
                    } else {
                        modal_title(ui, tr.editor_edit_title, tr.editor_edit_subtitle);
                    }

                    // O corpo rola quando o conteúdo não cabe na altura da janela.
                    let body_max_height = (ctx.content_rect().height()
                        - if very_short {
                            110.0
                        } else if compact {
                            330.0
                        } else {
                            224.0
                        })
                    .max(if very_short {
                        40.0
                    } else if compact {
                        96.0
                    } else {
                        160.0
                    });
                    ScrollArea::vertical()
                        .id_salt(("editor-scroll", editor.session))
                        .max_height(body_max_height)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                            modal_label(ui, tr.label_title);
                            let title_response =
                                widgets::text_input(ui, &mut editor.title, tr.title_hint);
                            if editor.focus_title {
                                title_response.request_focus();
                                editor.focus_title = false;
                            }
                            if title_response.lost_focus()
                                && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift)
                            {
                                submit = true;
                            }

                            ui.add_space(12.0);
                            modal_label(ui, tr.label_notes);
                            widgets::text_area(ui, &mut editor.notes, tr.notes_hint, 3);

                            ui.add_space(12.0);
                            modal_label(ui, tr.label_link);
                            widgets::text_input(ui, &mut editor.link, tr.link_hint);

                            ui.add_space(14.0);
                            modal_label(ui, tr.label_frequency);
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(capitalize_first(tr.every_prefix))
                                        .font(theme::regular(13.5))
                                        .color(theme::p().text_soft),
                                );
                                widgets::number_input(
                                    ui,
                                    &mut editor.interval_value,
                                    58.0,
                                    1..=9999,
                                );
                                egui::ComboBox::from_id_salt(("interval-unit", editor.session))
                                    .selected_text(
                                        RichText::new(tr.interval_button(editor.interval_unit))
                                            .color(theme::p().text),
                                    )
                                    .width(130.0)
                                    .show_ui(ui, |ui| {
                                        for unit in IntervalUnit::ALL {
                                            ui.selectable_value(
                                                &mut editor.interval_unit,
                                                unit,
                                                tr.interval_button(unit),
                                            );
                                        }
                                    });
                            });

                            // Prévia do próximo aviso
                            ui.add_space(14.0);
                            let value = editor.interval_value.clamp(1, 9999);
                            let next = editor.interval_unit.add_to(now, value);
                            egui::Frame::new()
                                .fill(theme::accent_soft())
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 11))
                                .stroke(Stroke::new(1.0, theme::alpha(theme::p().accent, 70)))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("🔔")
                                                .font(theme::semibold(18.0))
                                                .color(theme::p().accent_hover),
                                        );
                                        ui.vertical(|ui| {
                                            widgets::selectable_label(
                                                ui,
                                                Label::new(
                                                    RichText::new(tr.next_reminder_label(
                                                        &tr.format_local_full_with(
                                                            next,
                                                            date_format,
                                                            time_format,
                                                        ),
                                                    ))
                                                    .font(theme::semibold(13.5))
                                                    .color(theme::p().text),
                                                )
                                                .wrap(),
                                            );
                                            widgets::selectable_label(
                                                ui,
                                                Label::new(
                                                    RichText::new(tr.next_preview_sub(
                                                        &tr.humanize_span(now, next),
                                                        value,
                                                        editor.interval_unit,
                                                    ))
                                                    .font(theme::regular(12.5))
                                                    .color(theme::p().text_soft),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    });
                                });

                            // Aviso único
                            ui.add_space(14.0);
                            ui.horizontal(|ui| {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::toggle(
                                        ui,
                                        &mut editor.one_time,
                                        tr.one_time_toggle_title,
                                    )
                                    .changed()
                                        && editor.one_time
                                    {
                                        editor.repeat_enabled = false;
                                    }
                                    ui.add_space(4.0);
                                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                        widgets::selectable_label(
                                            ui,
                                            Label::new(
                                                RichText::new(tr.one_time_toggle_title)
                                                    .font(theme::semibold(13.5))
                                                    .color(theme::p().text),
                                            )
                                            .wrap(),
                                        );
                                        widgets::selectable_label(
                                            ui,
                                            Label::new(
                                                RichText::new(tr.one_time_toggle_desc)
                                                    .font(theme::regular(12.0))
                                                    .color(theme::p().muted),
                                            )
                                            .wrap(),
                                        );
                                    });
                                });
                            });

                            if !editor.one_time {
                                // Repetição do aviso
                                ui.add_space(14.0);
                                ui.horizontal(|ui| {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        widgets::toggle(
                                            ui,
                                            &mut editor.repeat_enabled,
                                            tr.repeat_toggle_title,
                                        );
                                        ui.add_space(4.0);
                                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                            widgets::selectable_label(
                                                ui,
                                                Label::new(
                                                    RichText::new(tr.repeat_toggle_title)
                                                        .font(theme::semibold(13.5))
                                                        .color(theme::p().text),
                                                )
                                                .wrap(),
                                            );
                                            widgets::selectable_label(
                                                ui,
                                                Label::new(
                                                    RichText::new(tr.repeat_toggle_desc)
                                                        .font(theme::regular(12.0))
                                                        .color(theme::p().muted),
                                                )
                                                .wrap(),
                                            );
                                        });
                                    });
                                });

                                if editor.repeat_enabled {
                                    ui.add_space(10.0);
                                    egui::Frame::new()
                                        .fill(theme::p().surface_2)
                                        .corner_radius(theme::rounded(12))
                                        .inner_margin(Margin::symmetric(14, 12))
                                        .stroke(Stroke::new(1.0, theme::p().border))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(capitalize_first(
                                                        tr.every_prefix,
                                                    ))
                                                    .font(theme::regular(13.0))
                                                    .color(theme::p().text_soft),
                                                );
                                                widgets::number_input(
                                                    ui,
                                                    &mut editor.repeat_every_minutes,
                                                    58.0,
                                                    1..=43_200,
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}  ({})",
                                                        tr.minutes_word,
                                                        tr.humanize_minutes(
                                                            editor.repeat_every_minutes
                                                        )
                                                    ))
                                                    .font(theme::regular(13.0))
                                                    .color(theme::p().text_soft),
                                                );
                                            });
                                            ui.add_space(8.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(tr.repeat_more_label)
                                                        .font(theme::regular(13.0))
                                                        .color(theme::p().text_soft),
                                                );
                                                widgets::number_input(
                                                    ui,
                                                    &mut editor.repeat_extra,
                                                    50.0,
                                                    1..=100,
                                                );
                                                let extra = editor.repeat_extra.clamp(1, 100);
                                                ui.label(
                                                    RichText::new(tr.repeat_more_suffix(extra))
                                                        .font(theme::regular(13.0))
                                                        .color(theme::p().text_soft),
                                                );
                                            });
                                            ui.add_space(6.0);
                                            widgets::selectable_label(
                                                ui,
                                                Label::new(
                                                    RichText::new(tr.repeat_total(
                                                        1 + editor.repeat_extra.clamp(1, 100),
                                                        editor.repeat_extra.clamp(1, 100),
                                                        &tr.humanize_minutes(
                                                            editor.repeat_every_minutes,
                                                        ),
                                                    ))
                                                    .font(theme::regular(12.0))
                                                    .color(theme::p().muted),
                                                )
                                                .wrap(),
                                            );
                                        });
                                }
                            }

                            if let Some(error) = &editor.error {
                                ui.add_space(12.0);
                                egui::Frame::new()
                                    .fill(theme::danger_soft())
                                    .corner_radius(theme::rounded(10))
                                    .inner_margin(Margin::symmetric(12, 9))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(format!("⚠  {error}"))
                                                .font(theme::medium(13.0))
                                                .color(theme::p().danger_bright),
                                        );
                                    });
                            }
                        });

                    ui.add_space(if very_short { 8.0 } else { 16.0 });
                    let save_label = if is_new { tr.save_new } else { tr.save_edit };
                    let footer_button_h = if very_short { 34.0 } else { 40.0 };
                    if stack_footer {
                        if widgets::button_full(
                            ui,
                            save_label,
                            ButtonKind::Primary,
                            footer_button_h,
                        )
                        .clicked()
                        {
                            submit = true;
                        }
                        ui.add_space(6.0);
                        if widgets::button_full(
                            ui,
                            tr.cancel,
                            ButtonKind::Secondary,
                            if very_short {
                                footer_button_h - 2.0
                            } else {
                                38.0
                            },
                        )
                        .clicked()
                        {
                            close = true;
                        }
                    } else {
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::button_sized(
                                    ui,
                                    save_label,
                                    ButtonKind::Primary,
                                    footer_button_h,
                                    14.0,
                                )
                                .clicked()
                                {
                                    submit = true;
                                }
                                if widgets::button_sized(
                                    ui,
                                    tr.cancel,
                                    ButtonKind::Secondary,
                                    footer_button_h,
                                    13.5,
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                                #[cfg(not(target_os = "android"))]
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(tr.esc_cancel)
                                            .font(theme::regular(12.0))
                                            .color(theme::p().faint),
                                    );
                                });
                            });
                        });
                    }
                });

            if response.should_close() {
                close = true;
            }
        }

        if submit {
            self.submit_editor();
        } else if close {
            self.editor = None;
        }
    }

    fn confirm_delete_modal(&mut self, ctx: &Context) {
        let Some(id) = self.confirm_delete else {
            return;
        };
        let tr = self.tr();
        let title = self
            .store
            .reminders
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.title.clone())
            .unwrap_or_default();

        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-delete-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 420.0));
                ui.label(
                    RichText::new("🗑")
                        .font(theme::bold(30.0))
                        .color(theme::p().danger),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.delete_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(tr.delete_body(&title))
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.delete_confirm,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_delete = None;
            self.delete_reminder(id);
        } else if cancelled || response.should_close() {
            self.confirm_delete = None;
        }
    }

    fn pending_import_modal(&mut self, ctx: &Context) {
        let Some(pending) = self.pending_import.as_ref() else {
            return;
        };
        let file_name = pending
            .path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| pending.path.display().to_string());
        let tr = self.tr();
        let scope = pending.scope;
        let incoming_reminders = pending.reminders.len();
        let incoming_events = pending.calendar_events.len();
        let current_reminders = if scope.includes_reminders() {
            self.store.reminders.len()
        } else {
            0
        };
        let current_events = if scope.includes_calendar() {
            self.store.calendar_events.len()
        } else {
            0
        };
        let new_reminders = pending
            .reminders
            .iter()
            .filter(|r| !self.store.reminders.iter().any(|c| c.id == r.id))
            .count();
        let new_events = pending
            .calendar_events
            .iter()
            .filter(|e| !self.store.calendar_events.iter().any(|c| c.id == e.id))
            .count();
        let new_count = new_reminders + new_events;
        let incoming_count = incoming_reminders + incoming_events;
        let duplicate_count = incoming_count.saturating_sub(new_count);

        let mut choice: Option<ImportChoice> = None;

        let response = egui::Modal::new(Id::unique("import-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 470.0));
                modal_title(ui, tr.import_title, tr.import_subtitle);

                egui::Frame::new()
                    .fill(theme::p().surface_2)
                    .corner_radius(theme::rounded(12))
                    .inner_margin(Margin::symmetric(14, 11))
                    .stroke(Stroke::new(1.0, theme::p().border))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("📄  {file_name}"))
                                .font(theme::semibold(13.0))
                                .color(theme::p().text),
                        );
                        ui.label(
                            RichText::new(tr.import_counts(
                                &capitalize_first(&backup_scope_counts(
                                    &tr,
                                    scope,
                                    incoming_reminders,
                                    incoming_events,
                                )),
                                &backup_scope_counts(&tr, scope, current_reminders, current_events),
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                        );
                    });

                ui.add_space(14.0);
                if widgets::button_full(ui, &tr.merge_button(new_count), ButtonKind::Primary, 42.0)
                    .clicked()
                {
                    choice = Some(ImportChoice::Merge);
                }
                let merge_note = if new_count == 0 {
                    tr.merge_note_none(incoming_count)
                } else if duplicate_count == 0 {
                    tr.merge_note_all_new.to_string()
                } else {
                    tr.merge_note_some(duplicate_count)
                };
                ui.label(
                    RichText::new(merge_note)
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                );

                ui.add_space(12.0);
                if widgets::button_full(ui, tr.replace_button, ButtonKind::Danger, 42.0).clicked() {
                    choice = Some(ImportChoice::Replace);
                }
                ui.label(
                    RichText::new(tr.replace_note(&backup_scope_counts(
                        &tr,
                        scope,
                        current_reminders,
                        current_events,
                    )))
                    .font(theme::regular(12.0))
                    .color(theme::p().muted),
                );

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 38.0, 13.5)
                            .clicked()
                        {
                            choice = Some(ImportChoice::Cancel);
                        }
                    });
                });
            });

        if choice.is_none() && response.should_close() {
            choice = Some(ImportChoice::Cancel);
        }

        match choice {
            Some(ImportChoice::Merge) => self.apply_import_merge(),
            Some(ImportChoice::Replace) => self.apply_import_replace(),
            Some(ImportChoice::Cancel) => self.pending_import = None,
            None => {}
        }
    }

    fn pending_event_import_modal(&mut self, ctx: &Context) {
        let Some(pending) = self.pending_event_import.as_ref() else {
            return;
        };
        let tr = self.tr();
        let incoming_count = pending.events.len();
        let current_count = self.store.calendar_events.len();
        let new_count = pending
            .events
            .iter()
            .filter(|e| !self.store.calendar_events.iter().any(|c| c.id == e.id))
            .count();
        let duplicate_count = incoming_count.saturating_sub(new_count);
        let calendar_name = pending
            .name
            .clone()
            .unwrap_or_else(|| tr.calendar_title.to_string());

        let mut choice: Option<ImportChoice> = None;

        let response = egui::Modal::new(Id::unique("calendar-import-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 470.0));
                modal_title(ui, tr.calendar_import_title, tr.calendar_import_subtitle);

                egui::Frame::new()
                    .fill(theme::p().surface_2)
                    .corner_radius(theme::rounded(12))
                    .inner_margin(Margin::symmetric(14, 11))
                    .stroke(Stroke::new(1.0, theme::p().border))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("📅  {calendar_name}"))
                                .font(theme::semibold(13.0))
                                .color(theme::p().text),
                        );
                        ui.label(
                            RichText::new(tr.import_counts(
                                &capitalize_first(&tr.events_count(incoming_count)),
                                &tr.events_count(current_count),
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                        );
                    });

                ui.add_space(14.0);
                if widgets::button_full(ui, &tr.merge_button(new_count), ButtonKind::Primary, 42.0)
                    .clicked()
                {
                    choice = Some(ImportChoice::Merge);
                }
                let merge_note = if new_count == 0 {
                    tr.calendar_merge_note_none(incoming_count)
                } else if duplicate_count == 0 {
                    tr.calendar_merge_note_all_new()
                } else {
                    tr.calendar_merge_note_some(duplicate_count)
                };
                ui.label(
                    RichText::new(merge_note)
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                );

                ui.add_space(12.0);
                if widgets::button_full(ui, tr.calendar_replace_button, ButtonKind::Danger, 42.0)
                    .clicked()
                {
                    choice = Some(ImportChoice::Replace);
                }
                ui.label(
                    RichText::new(tr.calendar_replace_note(&tr.events_count(current_count)))
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                );

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 38.0, 13.5)
                            .clicked()
                        {
                            choice = Some(ImportChoice::Cancel);
                        }
                    });
                });
            });

        if choice.is_none() && response.should_close() {
            choice = Some(ImportChoice::Cancel);
        }

        match choice {
            Some(ImportChoice::Merge) => {
                if let Some(pending) = self.pending_event_import.take() {
                    let (added, _) = storage::merge_calendar_events(
                        &mut self.store.calendar_events,
                        pending.events,
                    );
                    self.persist();
                    let source = pending
                        .name
                        .unwrap_or_else(|| self.tr().event_source_imported.to_string());
                    let tr = self.tr();
                    let message = tr.calendar_imported_toast(&tr.events_count(added), &source);
                    self.toast(ToastKind::Success, message);
                }
            }
            Some(ImportChoice::Replace) => {
                if let Some(pending) = self.pending_event_import.take() {
                    let count = pending.events.len();
                    self.store.calendar_events = pending.events;
                    self.persist();
                    let source = pending
                        .name
                        .unwrap_or_else(|| self.tr().event_source_imported.to_string());
                    let tr = self.tr();
                    let message = tr.calendar_imported_toast(&tr.events_count(count), &source);
                    self.toast(ToastKind::Success, message);
                }
            }
            Some(ImportChoice::Cancel) => self.pending_event_import = None,
            None => {}
        }
    }

    fn event_editor_modal(&mut self, ctx: &Context) {
        if self.dialog_open() {
            return;
        }
        let Some(mut editor) = self.event_editor.take() else {
            return;
        };
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let preview_volume = self.store.settings.notification_sounds.volume;
        let today = Local::now().date_naive();
        let is_new = matches!(editor.target, EditorTarget::New);
        let compact = is_compact_ui(ctx);
        let very_short = ctx.content_rect().height() < 300.0;
        let stack_footer = compact && ctx.content_rect().width() < 600.0;
        let mut time_format = tr.resolve_time_format(self.store.settings.time_format);
        let mut time_format_changed = false;
        let mut close = false;
        let mut submit = false;
        let mut choose_image = false;
        let mut remove_image = false;
        let mut choose_sound = false;
        let mut remove_sound = false;
        let mut preview_image = false;
        let image_texture = editor
            .image
            .as_ref()
            .and_then(|url| self.texture_for_image(ctx, url));

        let response = egui::Modal::new(Id::unique("event-editor-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 540.0));
                if is_new {
                    modal_title(ui, tr.event_editor_new_title, tr.event_editor_new_subtitle);
                } else {
                    modal_title(
                        ui,
                        tr.event_editor_edit_title,
                        tr.event_editor_edit_subtitle,
                    );
                }

                let body_max_height = (ctx.content_rect().height()
                    - if very_short {
                        110.0
                    } else if compact {
                        330.0
                    } else {
                        224.0
                    })
                .max(if very_short {
                    40.0
                } else if compact {
                    96.0
                } else {
                    160.0
                });
                ScrollArea::vertical()
                    .id_salt(("event-editor-scroll", editor.session))
                    .max_height(body_max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                        modal_label(ui, tr.label_title);
                        let title_response =
                            widgets::text_input(ui, &mut editor.title, tr.event_title_hint);
                        if editor.focus_title {
                            title_response.request_focus();
                            editor.focus_title = false;
                        }
                        if title_response.lost_focus()
                            && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift)
                        {
                            submit = true;
                        }

                        ui.add_space(12.0);
                        modal_label(ui, tr.label_event_description);
                        widgets::text_area(
                            ui,
                            &mut editor.description,
                            tr.event_description_hint,
                            3,
                        );

                        ui.add_space(12.0);
                        modal_label(ui, tr.label_event_calendar);
                        widgets::text_input(ui, &mut editor.calendar, tr.event_calendar_hint);
                        let mut calendar_tags: Vec<String> = self
                            .store
                            .calendar_events
                            .iter()
                            .filter_map(|event| event.calendar.as_deref())
                            .map(str::trim)
                            .filter(|tag| !tag.is_empty())
                            .map(str::to_string)
                            .collect();
                        calendar_tags.sort_by_key(|tag| tag.to_lowercase());
                        calendar_tags.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
                        let calendar_query = editor.calendar.trim().to_string();
                        let calendar_suggestions =
                            matching_calendar_tags(&calendar_tags, &calendar_query);
                        if calendar_query.is_empty() || !calendar_suggestions.is_empty() {
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                if calendar_query.is_empty()
                                    && widgets::selectable_chip(
                                        ui,
                                        tr.label_event_calendar_none,
                                        true,
                                    )
                                    .clicked()
                                {
                                    editor.calendar.clear();
                                }
                                for tag in calendar_suggestions {
                                    let selected = calendar_query.eq_ignore_ascii_case(tag);
                                    if widgets::selectable_chip(ui, tag, selected).clicked() {
                                        editor.calendar = tag.to_string();
                                    }
                                }
                            });
                        }

                        ui.add_space(14.0);
                        modal_label(ui, tr.label_event_date);
                        ui.add_space(6.0);
                        ui.scope(|ui| {
                            ui.spacing_mut().interact_size.y = 38.0;
                            let mode_width = ui.available_width().min(280.0);
                            egui::ComboBox::from_id_salt(("event-date-mode", editor.session))
                                .selected_text(
                                    RichText::new(event_date_mode_label(tr, editor.date_mode))
                                        .color(theme::p().text),
                                )
                                .width(mode_width)
                                .show_ui(ui, |ui| {
                                    for mode in EventDateMode::ALL {
                                        ui.selectable_value(
                                            &mut editor.date_mode,
                                            mode,
                                            event_date_mode_label(tr, mode),
                                        );
                                    }
                                });
                        });
                        ui.add_space(8.0);
                        match editor.date_mode {
                            EventDateMode::Fixed | EventDateMode::JulianFixed => {
                                ui.scope(|ui| {
                                    ui.spacing_mut().interact_size.y = 38.0;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        ui.label(
                                            RichText::new(tr.label_month)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        egui::ComboBox::from_id_salt((
                                            "event-month",
                                            editor.session,
                                        ))
                                        .selected_text(
                                            RichText::new(tr.month_name_cap(editor.month))
                                                .color(theme::p().text),
                                        )
                                        .width(if compact { 124.0 } else { 150.0 })
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                for month in 1..=12u32 {
                                                    ui.selectable_value(
                                                        &mut editor.month,
                                                        month,
                                                        tr.month_name_cap(month),
                                                    );
                                                }
                                            },
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(tr.label_day)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        let max_day = days_in_month(2024, editor.month);
                                        if editor.day > max_day {
                                            editor.day = max_day;
                                        }
                                        egui::ComboBox::from_id_salt(("event-day", editor.session))
                                            .selected_text(
                                                RichText::new(editor.day.to_string())
                                                    .color(theme::p().text),
                                            )
                                            .width(if compact { 76.0 } else { 90.0 })
                                            .show_ui(ui, |ui| {
                                                for day in 1..=max_day {
                                                    ui.selectable_value(
                                                        &mut editor.day,
                                                        day,
                                                        day.to_string(),
                                                    );
                                                }
                                            });
                                    });
                                });
                            }
                            EventDateMode::Easter | EventDateMode::OrthodoxEaster => {
                                let is_orthodox = editor.date_mode == EventDateMode::OrthodoxEaster;
                                if !is_orthodox {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        for (offset, label) in [
                                            (0, tr.event_easter_preset_easter),
                                            (-2, tr.event_easter_preset_good_friday),
                                            (-47, tr.event_easter_preset_carnival),
                                        ] {
                                            if widgets::selectable_chip(
                                                ui,
                                                label,
                                                editor.easter_offset == offset,
                                            )
                                            .clicked()
                                            {
                                                editor.easter_offset = offset;
                                            }
                                        }
                                    });
                                    ui.add_space(8.0);
                                }
                                let before = editor.easter_offset < 0;
                                let mut days = editor.easter_offset.unsigned_abs().min(366);
                                ui.label(
                                    RichText::new(if is_orthodox {
                                        tr.event_orthodox_easter_days_label
                                    } else {
                                        tr.event_easter_days_label
                                    })
                                    .font(theme::regular(12.5))
                                    .color(theme::p().muted),
                                );
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                    let mut before_now = before;
                                    if widgets::selectable_chip(
                                        ui,
                                        tr.event_easter_before,
                                        before_now,
                                    )
                                    .clicked()
                                    {
                                        before_now = true;
                                    }
                                    if widgets::selectable_chip(
                                        ui,
                                        tr.event_easter_after,
                                        !before_now,
                                    )
                                    .clicked()
                                    {
                                        before_now = false;
                                    }
                                    let response =
                                        widgets::number_input(ui, &mut days, 72.0, 0..=366);
                                    if before_now != before || response.changed() {
                                        editor.easter_offset = if before_now {
                                            -(days as i32)
                                        } else {
                                            days as i32
                                        };
                                    }
                                });
                            }
                            EventDateMode::NthWeekday => {
                                ui.scope(|ui| {
                                    ui.spacing_mut().interact_size.y = 38.0;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(tr.label_month)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        egui::ComboBox::from_id_salt((
                                            "event-month",
                                            editor.session,
                                        ))
                                        .selected_text(
                                            RichText::new(tr.month_name_cap(editor.month))
                                                .color(theme::p().text),
                                        )
                                        .width(150.0)
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                for month in 1..=12u32 {
                                                    ui.selectable_value(
                                                        &mut editor.month,
                                                        month,
                                                        tr.month_name_cap(month),
                                                    );
                                                }
                                            },
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(tr.event_nth_label)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        egui::ComboBox::from_id_salt(("event-nth", editor.session))
                                            .selected_text(
                                                RichText::new(tr.event_nth_label(editor.nth))
                                                    .color(theme::p().text),
                                            )
                                            .width(120.0)
                                            .show_ui(ui, |ui| {
                                                for nth in [1, 2, 3, 4, 5, -1] {
                                                    ui.selectable_value(
                                                        &mut editor.nth,
                                                        nth,
                                                        tr.event_nth_label(nth),
                                                    );
                                                }
                                            });
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(tr.event_weekday_label)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        let selected_weekday =
                                            tr.weekday_name(editor.weekday.min(6) as usize);
                                        egui::ComboBox::from_id_salt((
                                            "event-weekday",
                                            editor.session,
                                        ))
                                        .selected_text(
                                            RichText::new(selected_weekday).color(theme::p().text),
                                        )
                                        .width(170.0)
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                for weekday in 0..=6u32 {
                                                    ui.selectable_value(
                                                        &mut editor.weekday,
                                                        weekday,
                                                        tr.weekday_name(weekday as usize),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                });
                            }
                            EventDateMode::Hijri => {
                                ui.scope(|ui| {
                                    ui.spacing_mut().interact_size.y = 38.0;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        ui.label(
                                            RichText::new(tr.label_month)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        egui::ComboBox::from_id_salt((
                                            "event-hijri-month",
                                            editor.session,
                                        ))
                                        .selected_text(
                                            RichText::new(tr.hijri_month_name(editor.hijri_month))
                                                .color(theme::p().text),
                                        )
                                        .width(if compact { 150.0 } else { 190.0 })
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                for month in 1..=12u32 {
                                                    ui.selectable_value(
                                                        &mut editor.hijri_month,
                                                        month,
                                                        tr.hijri_month_name(month),
                                                    );
                                                }
                                            },
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(tr.label_day)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        if editor.hijri_day > 30 {
                                            editor.hijri_day = 30;
                                        }
                                        egui::ComboBox::from_id_salt((
                                            "event-hijri-day",
                                            editor.session,
                                        ))
                                        .selected_text(
                                            RichText::new(editor.hijri_day.to_string())
                                                .color(theme::p().text),
                                        )
                                        .width(if compact { 76.0 } else { 90.0 })
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                for day in 1..=30u32 {
                                                    ui.selectable_value(
                                                        &mut editor.hijri_day,
                                                        day,
                                                        day.to_string(),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                });
                            }
                            EventDateMode::ChineseLunar => {
                                ui.scope(|ui| {
                                    ui.spacing_mut().interact_size.y = 38.0;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                        ui.label(
                                            RichText::new(tr.label_month)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        egui::ComboBox::from_id_salt((
                                            "event-chinese-month",
                                            editor.session,
                                        ))
                                        .selected_text(
                                            RichText::new(
                                                tr.chinese_month_name(editor.chinese_month),
                                            )
                                            .color(theme::p().text),
                                        )
                                        .width(if compact { 124.0 } else { 150.0 })
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                for month in 1..=12u32 {
                                                    ui.selectable_value(
                                                        &mut editor.chinese_month,
                                                        month,
                                                        tr.chinese_month_name(month),
                                                    );
                                                }
                                            },
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(tr.label_day)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        );
                                        if editor.chinese_day > 30 {
                                            editor.chinese_day = 30;
                                        }
                                        egui::ComboBox::from_id_salt((
                                            "event-chinese-day",
                                            editor.session,
                                        ))
                                        .selected_text(
                                            RichText::new(editor.chinese_day.to_string())
                                                .color(theme::p().text),
                                        )
                                        .width(if compact { 76.0 } else { 90.0 })
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                for day in 1..=30u32 {
                                                    ui.selectable_value(
                                                        &mut editor.chinese_day,
                                                        day,
                                                        day.to_string(),
                                                    );
                                                }
                                            },
                                        );
                                    });
                                });
                            }
                            EventDateMode::Qingming => {}
                        }

                        let preview_date = editor
                            .rule()
                            .next_occurrence(today)
                            .map(|date| tr.format_date_short_with(date, date_format));
                        if let Some(preview) = preview_date {
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                ui.label(
                                    RichText::new(format!("📅  {}", tr.event_next_date(&preview)))
                                        .font(theme::medium(12.0))
                                        .color(theme::p().accent_hover),
                                );
                                if !matches!(
                                    editor.date_mode,
                                    EventDateMode::Fixed | EventDateMode::JulianFixed
                                ) {
                                    widgets::chip(
                                        ui,
                                        tr.event_movable_badge,
                                        theme::p().muted,
                                        theme::p().surface_2,
                                        Some(theme::p().border),
                                    );
                                }
                            });
                        }
                        if editor.date_mode != EventDateMode::Fixed {
                            ui.add_space(4.0);
                            let description = match editor.date_mode {
                                EventDateMode::Hijri => tr.event_hijri_note,
                                EventDateMode::ChineseLunar => tr.event_chinese_note,
                                EventDateMode::Qingming => tr.event_qingming_note,
                                EventDateMode::JulianFixed => tr.event_julian_note,
                                EventDateMode::OrthodoxEaster => tr.event_orthodox_easter_note,
                                _ => tr.event_movable_desc,
                            };
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(description)
                                        .font(theme::regular(11.5))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                        }

                        ui.add_space(10.0);
                        modal_label(ui, tr.label_time);
                        ui.add_space(4.0);
                        let twelve_hour = matches!(time_format, TimeFormat::TwelveHour);
                        let mut time_inputs = |ui: &mut Ui| {
                            if twelve_hour {
                                let mut hour12 = match editor.hour {
                                    0 => 12,
                                    1..=12 => editor.hour,
                                    hour => hour - 12,
                                };
                                let mut is_pm = editor.hour >= 12;
                                let hour_response =
                                    widgets::time_input(ui, &mut hour12, 50.0, 1..=12, false);
                                ui.label(
                                    RichText::new(":")
                                        .font(theme::semibold(16.0))
                                        .color(theme::p().muted),
                                );
                                widgets::time_input(ui, &mut editor.minute, 50.0, 0..=59, true);
                                ui.add_space(4.0);
                                let mut period_changed = false;
                                if widgets::selectable_chip(ui, tr.time_am, !is_pm).clicked()
                                    && is_pm
                                {
                                    is_pm = false;
                                    period_changed = true;
                                }
                                if widgets::selectable_chip(ui, tr.time_pm, is_pm).clicked()
                                    && !is_pm
                                {
                                    is_pm = true;
                                    period_changed = true;
                                }
                                if hour_response.changed() || period_changed {
                                    editor.hour = if is_pm {
                                        if hour12 == 12 {
                                            12
                                        } else {
                                            hour12 + 12
                                        }
                                    } else if hour12 == 12 {
                                        0
                                    } else {
                                        hour12
                                    };
                                }
                            } else {
                                widgets::time_input(ui, &mut editor.hour, 50.0, 0..=23, true);
                                ui.label(
                                    RichText::new(":")
                                        .font(theme::semibold(16.0))
                                        .color(theme::p().muted),
                                );
                                widgets::time_input(ui, &mut editor.minute, 50.0, 0..=59, true);
                            }
                        };
                        let mut format_chips = |ui: &mut Ui| {
                            if widgets::selectable_chip(ui, tr.time_format_24h_short, !twelve_hour)
                                .clicked()
                                && twelve_hour
                            {
                                time_format = TimeFormat::TwentyFourHour;
                                time_format_changed = true;
                            }
                            if widgets::selectable_chip(ui, tr.time_format_12h_short, twelve_hour)
                                .clicked()
                                && !twelve_hour
                            {
                                time_format = TimeFormat::TwelveHour;
                                time_format_changed = true;
                            }
                        };
                        if compact {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                time_inputs(ui);
                            });
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                format_chips(ui);
                            });
                        } else {
                            ui.horizontal(|ui| {
                                time_inputs(ui);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    format_chips(ui);
                                });
                            });
                        }
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr.event_repeats_note)
                                .font(theme::regular(12.0))
                                .color(theme::p().muted),
                        );

                        ui.add_space(14.0);
                        modal_label(ui, tr.label_event_sound);
                        ui.add_space(4.0);
                        let custom_sound_active = editor
                            .sound_custom
                            .as_deref()
                            .is_some_and(|path| !path.trim().is_empty());
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            if widgets::selectable_chip(
                                ui,
                                tr.event_sound_default,
                                editor.sound.is_none() && !custom_sound_active,
                            )
                            .clicked()
                            {
                                editor.sound = None;
                                editor.sound_custom = None;
                            }
                            for sound in NotificationSound::CALENDAR_CLIPS
                                .into_iter()
                                .chain(std::iter::once(NotificationSound::Silent))
                            {
                                let selected = !custom_sound_active && editor.sound == Some(sound);
                                if widgets::selectable_chip(ui, tr.sound_label(sound), selected)
                                    .clicked()
                                {
                                    editor.sound = Some(sound);
                                    editor.sound_custom = None;
                                    crate::notify::play_sound(sound, None, preview_volume);
                                }
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            if widgets::button_sized(
                                ui,
                                &format!("🎵  {}", tr.sound_choose_file),
                                ButtonKind::Secondary,
                                32.0,
                                12.0,
                            )
                            .clicked()
                            {
                                choose_sound = true;
                            }
                            if custom_sound_active {
                                if let Some(name) =
                                    editor.sound_custom.as_deref().map(display_file_name)
                                {
                                    ui.label(
                                        RichText::new(format!("📁  {name}"))
                                            .font(theme::medium(12.0))
                                            .color(theme::p().text_soft),
                                    );
                                }
                                if widgets::button_sized(
                                    ui,
                                    &format!("🗑  {}", tr.sound_remove_custom),
                                    ButtonKind::DangerGhost,
                                    32.0,
                                    12.0,
                                )
                                .clicked()
                                {
                                    remove_sound = true;
                                }
                            } else {
                                ui.label(
                                    RichText::new(tr.sound_custom_file)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                );
                            }
                        });
                        ui.label(
                            RichText::new(tr.event_sound_hint)
                                .font(theme::regular(11.5))
                                .color(theme::p().faint),
                        );

                        ui.add_space(14.0);
                        modal_label(ui, tr.label_event_image);
                        ui.add_space(4.0);
                        if let Some(texture) = &image_texture {
                            let width = (ui.available_width() - 4.0).clamp(200.0, 420.0);
                            if draw_cover_image(ui, texture, vec2(width, 170.0)).clicked() {
                                preview_image = true;
                            }
                            ui.add_space(6.0);
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            if widgets::button_sized(
                                ui,
                                &format!("🖼  {}", tr.event_image_choose),
                                ButtonKind::Secondary,
                                34.0,
                                12.5,
                            )
                            .clicked()
                            {
                                choose_image = true;
                            }
                            if editor.image.is_some()
                                && widgets::button_sized(
                                    ui,
                                    tr.event_image_remove,
                                    ButtonKind::DangerGhost,
                                    34.0,
                                    12.5,
                                )
                                .clicked()
                            {
                                remove_image = true;
                            }
                        });
                        ui.label(
                            RichText::new(tr.event_image_hint)
                                .font(theme::regular(11.5))
                                .color(theme::p().faint),
                        );

                        if let Some(error) = &editor.error {
                            ui.add_space(12.0);
                            egui::Frame::new()
                                .fill(theme::danger_soft())
                                .corner_radius(theme::rounded(10))
                                .inner_margin(Margin::symmetric(12, 9))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("⚠  {error}"))
                                            .font(theme::medium(13.0))
                                            .color(theme::p().danger_bright),
                                    );
                                });
                        }
                    });

                ui.add_space(if very_short { 8.0 } else { 16.0 });
                let save_label = if is_new {
                    tr.save_event_new
                } else {
                    tr.save_edit
                };
                let footer_button_h = if very_short { 34.0 } else { 40.0 };
                if stack_footer {
                    if widgets::button_full(ui, save_label, ButtonKind::Primary, footer_button_h)
                        .clicked()
                    {
                        submit = true;
                    }
                    ui.add_space(6.0);
                    if widgets::button_full(
                        ui,
                        tr.cancel,
                        ButtonKind::Secondary,
                        if very_short {
                            footer_button_h - 2.0
                        } else {
                            38.0
                        },
                    )
                    .clicked()
                    {
                        close = true;
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button_sized(
                                ui,
                                save_label,
                                ButtonKind::Primary,
                                footer_button_h,
                                14.0,
                            )
                            .clicked()
                            {
                                submit = true;
                            }
                            if widgets::button_sized(
                                ui,
                                tr.cancel,
                                ButtonKind::Secondary,
                                footer_button_h,
                                13.5,
                            )
                            .clicked()
                            {
                                close = true;
                            }
                            #[cfg(not(target_os = "android"))]
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(tr.esc_cancel)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().faint),
                                );
                            });
                        });
                    });
                }
            });

        if response.should_close() {
            close = true;
        }
        if time_format_changed {
            self.store.settings.time_format = time_format;
            self.persist();
        }
        if preview_image {
            if let Some(texture) = &image_texture {
                let title = if editor.title.trim().is_empty() {
                    tr.label_event_image.to_string()
                } else {
                    editor.title.clone()
                };
                self.image_preview = Some(ImagePreview {
                    texture: texture.clone(),
                    title,
                });
            }
        }
        if remove_image {
            editor.image = None;
        }
        if remove_sound {
            editor.sound_custom = None;
            let sounds = self.store.settings.notification_sounds.clone();
            match editor.sound {
                Some(sound) => crate::notify::play_sound(sound, None, sounds.volume),
                None => crate::notify::play_sound(
                    sounds.calendar,
                    sounds.calendar_custom.as_deref(),
                    sounds.volume,
                ),
            }
        }
        if submit {
            self.event_editor = Some(editor);
            self.submit_event_editor();
        } else if !close {
            self.event_editor = Some(editor);
            if choose_image {
                self.begin_event_image_pick();
            } else if choose_sound {
                self.begin_event_sound_pick();
            }
        }
    }

    fn confirm_delete_event_modal(&mut self, ctx: &Context) {
        let Some(id) = self.confirm_delete_event else {
            return;
        };
        let tr = self.tr();
        let title = self
            .store
            .calendar_events
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.title.clone())
            .unwrap_or_default();
        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-delete-event-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 420.0));
                ui.label(
                    RichText::new("🗑")
                        .font(theme::bold(30.0))
                        .color(theme::p().danger),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.delete_event_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(tr.delete_event_body(&title))
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.delete_confirm,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_delete_event = None;
            self.delete_event(id);
        } else if cancelled || response.should_close() {
            self.confirm_delete_event = None;
        }
    }

    fn confirm_remove_pack_modal(&mut self, ctx: &Context) {
        let Some(pack_id) = self.confirm_remove_pack.clone() else {
            return;
        };
        let tr = self.tr();
        let pack_name = self
            .builtin_packs
            .iter()
            .find(|p| p.id == pack_id)
            .map(|p| p.name.to_string())
            .unwrap_or_else(|| pack_id.clone());
        let count = self
            .store
            .calendar_events
            .iter()
            .filter(|e| e.source.as_deref() == Some(pack_id.as_str()))
            .count();
        let count_text = tr.events_count(count);
        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-remove-pack-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 430.0));
                ui.label(
                    RichText::new("📅")
                        .font(theme::bold(28.0))
                        .color(theme::p().warning),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.remove_pack_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(tr.remove_pack_body(&pack_name, &count_text))
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.builtin_remove,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_remove_pack = None;
            self.remove_builtin(&pack_id);
        } else if cancelled || response.should_close() {
            self.confirm_remove_pack = None;
        }
    }

    fn confirm_clear_history_modal(&mut self, ctx: &Context) {
        if !self.confirm_clear_history {
            return;
        }
        let tr = self.tr();
        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-clear-history-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 420.0));
                ui.label(
                    RichText::new("🕘")
                        .font(theme::bold(30.0))
                        .color(theme::p().warning),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.history_clear_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(tr.history_clear_body)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.history_clear,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_clear_history = false;
            self.store.notifications_history.clear();
            self.history_kind = HistoryKindFilter::All;
            self.history_date = HistoryDateFilter::All;
            self.persist();
            let message = self.tr().history_cleared_toast;
            self.toast(ToastKind::Info, message);
        } else if cancelled || response.should_close() {
            self.confirm_clear_history = false;
        }
    }

    #[cfg(not(target_os = "android"))]
    fn confirm_disable_startup_modal(&mut self, ctx: &Context) {
        let Some(setting) = self.confirm_disable_startup else {
            return;
        };
        let tr = self.tr();
        let (title, body) = match setting {
            StartupSetting::Autostart => (tr.autostart_disable_title, tr.autostart_disable_body),
            StartupSetting::CloseToTray => (
                tr.close_to_tray_disable_title,
                tr.close_to_tray_disable_body,
            ),
        };
        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-disable-startup-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 430.0));
                let mut title_job = LayoutJob::default();
                title_job.wrap.max_width = ui.available_width();
                title_job.append(
                    "⚠",
                    0.0,
                    TextFormat {
                        font_id: theme::bold(19.0),
                        color: theme::p().warning,
                        ..Default::default()
                    },
                );
                title_job.append(
                    &format!("  {title}"),
                    0.0,
                    TextFormat {
                        font_id: theme::bold(19.0),
                        color: theme::p().text,
                        ..Default::default()
                    },
                );
                widgets::selectable_label(ui, Label::new(title_job).wrap());
                ui.add_space(6.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(body)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.startup_disable_confirm,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_disable_startup = None;
            match setting {
                StartupSetting::Autostart => self.apply_autostart(false),
                StartupSetting::CloseToTray => self.apply_close_to_tray(false),
            }
        } else if cancelled || response.should_close() {
            self.confirm_disable_startup = None;
        }
    }

    fn calendar_export_picker_modal(&mut self, ctx: &Context) {
        if !self.calendar_export_picker {
            return;
        }
        let tr = self.tr();
        let total = self.store.calendar_events.len();
        let (groups, untagged) = self.calendar_export_groups();
        let mut choice: Option<CalendarExportFilter> = None;
        let mut cancel = false;

        let response = egui::Modal::new(Id::unique("calendar-export-picker-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 470.0));
                modal_title(
                    ui,
                    tr.calendar_export_picker_title,
                    tr.calendar_export_picker_subtitle,
                );
                if widgets::button_full(
                    ui,
                    &format!(
                        "📤  {}  •  {}",
                        tr.calendar_export_all,
                        tr.events_count(total)
                    ),
                    ButtonKind::Primary,
                    42.0,
                )
                .clicked()
                {
                    choice = Some(CalendarExportFilter::All);
                }
                if !groups.is_empty() || untagged > 0 {
                    ui.add_space(10.0);
                    let max_height = (ctx.content_rect().height() - 300.0).max(120.0);
                    ScrollArea::vertical()
                        .id_salt("calendar-export-picker-list")
                        .max_height(max_height)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (label, count) in &groups {
                                if widgets::button_full(
                                    ui,
                                    &format!("📅  {}  •  {}", label, tr.events_count(*count)),
                                    ButtonKind::Secondary,
                                    38.0,
                                )
                                .clicked()
                                {
                                    choice = Some(CalendarExportFilter::Label(label.clone()));
                                }
                                ui.add_space(4.0);
                            }
                            if untagged > 0 && !groups.is_empty() {
                                if widgets::button_full(
                                    ui,
                                    &format!(
                                        "📦  {}  •  {}",
                                        tr.label_event_calendar_none,
                                        tr.events_count(untagged)
                                    ),
                                    ButtonKind::Secondary,
                                    38.0,
                                )
                                .clicked()
                                {
                                    choice = Some(CalendarExportFilter::Untagged);
                                }
                            }
                        });
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 38.0, 13.5)
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });
            });

        if choice.is_none() && response.should_close() {
            cancel = true;
        }
        if let Some(filter) = choice {
            self.calendar_export_picker = false;
            self.begin_calendar_export(filter);
        } else if cancel {
            self.calendar_export_picker = false;
        }
    }

    fn free_games_online_modal(&mut self, ctx: &Context) {
        if !self.free_games_online_open {
            return;
        }
        let tr = self.tr();
        let mut close = false;
        let response = egui::Modal::new(Id::unique("free-games-online-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 520.0));
                ui.label(
                    RichText::new(format!("🌐  {}", tr.free_games_online_title))
                        .font(theme::bold(20.0))
                        .color(theme::p().text),
                );
                ui.add_space(10.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(tr.free_games_online_body)
                            .font(theme::regular(13.5))
                            .color(theme::p().text_soft),
                    )
                    .wrap(),
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                            .clicked()
                        {
                            close = true;
                        }
                    });
                });
            });
        if close || response.should_close() {
            self.free_games_online_open = false;
        }
    }

    fn free_games_last_checked_modal(&mut self, ctx: &Context) {
        if !self.free_games_last_checked_open {
            return;
        }
        let tr = self.tr();
        let mut close = false;
        let response = egui::Modal::new(Id::unique("free-games-last-checked-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 520.0));
                ui.label(
                    RichText::new(format!("📌  {}", tr.free_games_last_checked))
                        .font(theme::bold(20.0))
                        .color(theme::p().text),
                );
                ui.add_space(10.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(tr.free_games_last_checked_info)
                            .font(theme::regular(13.5))
                            .color(theme::p().text_soft),
                    )
                    .wrap(),
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                            .clicked()
                        {
                            close = true;
                        }
                    });
                });
            });
        if close || response.should_close() {
            self.free_games_last_checked_open = false;
        }
    }

    fn image_preview_modal(&mut self, ctx: &Context) {
        let Some(preview) = self.image_preview.clone() else {
            return;
        };
        let tr = self.tr();
        let screen = ctx.content_rect();
        let edge_margin = if is_compact_ui(ctx) { 32.0 } else { 140.0 };
        let max_w = (screen.width() - edge_margin).clamp(220.0, 1200.0);
        let max_h =
            (screen.height() - if is_compact_ui(ctx) { 240.0 } else { 200.0 }).clamp(180.0, 820.0);
        let tex_size = preview.texture.resolution_vec2();
        let (fit_w, fit_h) = if tex_size.x > 0.0 && tex_size.y > 0.0 {
            let scale = (max_w / tex_size.x).min(max_h / tex_size.y);
            (
                (tex_size.x * scale).max(120.0),
                (tex_size.y * scale).max(90.0),
            )
        } else {
            (max_w * 0.6, max_h * 0.6)
        };
        let fit = vec2(fit_w, fit_h);
        let mut close = false;

        let compact = is_compact_ui(ctx);
        let response = egui::Modal::new(Id::unique("image-preview-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(if compact {
                    fit.x.min((ctx.content_rect().width() - 32.0).max(200.0))
                } else {
                    fit.x.max(300.0)
                });
                if compact {
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(truncate_chars(&preview.title, 70))
                                .font(theme::semibold(13.5))
                                .color(theme::p().text),
                        )
                        .wrap(),
                    );
                    ui.add_space(8.0);
                    if widgets::button_full(ui, tr.close, ButtonKind::Primary, 38.0).clicked() {
                        close = true;
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                                .clicked()
                            {
                                close = true;
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                widgets::selectable_label(
                                    ui,
                                    Label::new(
                                        RichText::new(truncate_chars(&preview.title, 70))
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                    });
                }
                ui.add_space(10.0);
                ui.vertical_centered(|ui| {
                    ui.add(
                        egui::Image::from_texture(&preview.texture)
                            .fit_to_exact_size(fit)
                            .maintain_aspect_ratio(false)
                            .corner_radius(theme::rounded(12))
                            .bg_fill(theme::p().surface_2),
                    );
                });
            });

        if close || response.should_close() {
            self.image_preview = None;
        }
    }

    fn event_popup_modal(&mut self, ctx: &Context) {
        if self.dialog_open()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.pending_popups() > 1
        {
            return;
        }
        let Some(id) = self.event_popups.front().copied() else {
            return;
        };
        let Some(event) = self
            .store
            .calendar_events
            .iter()
            .find(|e| e.id == id)
            .cloned()
        else {
            self.event_popups.pop_front();
            return;
        };
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();
        let date = event.popup_date(today);
        let texture = event
            .image
            .as_ref()
            .and_then(|url| self.texture_for_image(ctx, url));
        let more = self.pending_popups().saturating_sub(1);
        let mut close = false;
        let mut open_calendar = false;
        let mut show_image = false;

        egui::Modal::new(Id::unique("event-popup-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 480.0));
                let hero_width = ui.available_width();
                if let Some(texture) = &texture {
                    if draw_cover_image(ui, texture, vec2(hero_width, 220.0)).clicked() {
                        show_image = true;
                    }
                } else {
                    notification_thumb_ui(
                        ui,
                        None,
                        "📅",
                        theme::p().accent_hover,
                        theme::accent_soft(),
                        vec2(hero_width, 140.0),
                    );
                }
                ui.add_space(12.0);
                widgets::category_chip(
                    ui,
                    &format!("📅  {}", tr.notify_category_calendar),
                    theme::p().accent_hover,
                    theme::accent_soft(),
                    Some(theme::alpha(theme::p().accent, 80)),
                );
                ui.add_space(8.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&event.title)
                            .font(theme::bold(21.0))
                            .color(theme::p().text),
                    )
                    .wrap(),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!(
                        "{}  •  {}",
                        tr.format_date_long_with(date, date_format),
                        tr.format_time_with(event.hour, event.minute, time_format)
                    ))
                    .font(theme::regular(12.5))
                    .color(theme::p().accent_hover),
                );
                if !event.description.is_empty() {
                    ui.add_space(8.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(&event.description)
                                .font(theme::regular(14.0))
                                .color(theme::p().text_soft),
                        )
                        .wrap(),
                    );
                }
                if more > 0 {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr.popup_more_waiting(more))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                    );
                }
                ui.add_space(18.0);
                if is_compact_ui(ctx) {
                    if widgets::button_full(ui, tr.close, ButtonKind::Primary, 40.0).clicked() {
                        close = true;
                    }
                    ui.add_space(6.0);
                    if widgets::button_full(
                        ui,
                        &format!("📅  {}", tr.popup_open_calendar),
                        ButtonKind::Secondary,
                        40.0,
                    )
                    .clicked()
                    {
                        open_calendar = true;
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                                .clicked()
                            {
                                close = true;
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("📅  {}", tr.popup_open_calendar),
                                ButtonKind::Secondary,
                                40.0,
                                13.5,
                            )
                            .clicked()
                            {
                                open_calendar = true;
                            }
                        });
                    });
                }
            });

        if show_image {
            if let Some(texture) = &texture {
                self.image_preview = Some(ImagePreview {
                    texture: texture.clone(),
                    title: event.title.clone(),
                });
            }
        } else if open_calendar {
            self.event_popups.pop_front();
            self.view = View::Calendar;
            self.selected_date = date;
            self.calendar_year = date.year();
            self.calendar_month = date.month();
            self.show_window(ctx);
        } else if close {
            self.event_popups.pop_front();
        }
    }

    fn reminder_popup_modal(&mut self, ctx: &Context) {
        if self.dialog_open()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.settings_open
            || self.pending_popups() > 1
            || !self.event_popups.is_empty()
        {
            return;
        }
        let Some(item) = self.reminder_popups.front().cloned() else {
            return;
        };
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let due = self
            .store
            .reminders
            .iter()
            .find(|reminder| reminder.id == item.id)
            .map(|reminder| reminder.next_due());
        let more = self.pending_popups().saturating_sub(1);
        let mut close = false;
        let mut done = false;
        let mut open_reminder = false;
        let mut open_link: Option<String> = None;

        egui::Modal::new(Id::unique("reminder-popup-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 480.0));
                notification_thumb_ui(
                    ui,
                    None,
                    "⏰",
                    theme::p().warning,
                    theme::alpha(theme::p().warning, 34),
                    vec2(ui.available_width(), 140.0),
                );
                ui.add_space(12.0);
                widgets::category_chip(
                    ui,
                    &format!("⏰  {}", tr.notify_category_reminder),
                    theme::p().warning,
                    theme::alpha(theme::p().warning, 34),
                    Some(theme::alpha(theme::p().warning, 90)),
                );
                ui.add_space(8.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&item.title)
                            .font(theme::bold(21.0))
                            .color(theme::p().text),
                    )
                    .wrap(),
                );
                if let Some(due) = due {
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(tr.format_local_full_with(due, date_format, time_format))
                            .font(theme::regular(12.5))
                            .color(theme::p().accent_hover),
                    );
                }
                ui.add_space(8.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&item.body)
                            .font(theme::regular(14.0))
                            .color(theme::p().text_soft),
                    )
                    .wrap(),
                );
                if !item.notes.is_empty() {
                    ui.add_space(8.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(&item.notes)
                                .font(theme::regular(13.5))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                }
                if !item.link.is_empty() {
                    ui.add_space(8.0);
                    let shown = display_link(&item.link);
                    if widgets::chip_link(
                        ui,
                        &format!("🔗  {shown}"),
                        theme::p().cyan,
                        theme::cyan_soft(),
                        theme::alpha(theme::p().cyan, 54),
                    )
                    .on_hover_text(tr.open_link_hint)
                    .clicked()
                    {
                        open_link = Some(item.link.clone());
                    }
                }
                if more > 0 {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr.popup_more_waiting(more))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                    );
                }
                ui.add_space(18.0);
                if is_compact_ui(ctx) {
                    if widgets::button_full(ui, tr.close, ButtonKind::Primary, 40.0).clicked() {
                        close = true;
                    }
                    ui.add_space(6.0);
                    if widgets::button_full(
                        ui,
                        &format!("✅  {}", tr.toast_done),
                        ButtonKind::Success,
                        40.0,
                    )
                    .clicked()
                    {
                        done = true;
                    }
                    ui.add_space(6.0);
                    if widgets::button_full(
                        ui,
                        &format!("⏰  {}", tr.popup_reminder_open),
                        ButtonKind::Secondary,
                        40.0,
                    )
                    .clicked()
                    {
                        open_reminder = true;
                    }
                } else {
                    ui.horizontal(|ui| {
                        if widgets::button_sized(
                            ui,
                            &format!("⏰  {}", tr.popup_reminder_open),
                            ButtonKind::Secondary,
                            40.0,
                            13.5,
                        )
                        .clicked()
                        {
                            open_reminder = true;
                        }
                        if widgets::button_sized(
                            ui,
                            &format!("✅  {}", tr.toast_done),
                            ButtonKind::Success,
                            40.0,
                            13.5,
                        )
                        .clicked()
                        {
                            done = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                                .clicked()
                            {
                                close = true;
                            }
                        });
                    });
                }
            });

        if done {
            self.reminder_popups.pop_front();
            self.check_reminder(item.id);
        } else if open_reminder {
            self.reminder_popups.pop_front();
            self.view = View::Reminders;
            self.open_edit_editor(item.id);
            self.show_window(ctx);
        } else if let Some(link) = open_link {
            self.open_link(&link);
        } else if close {
            self.reminder_popups.pop_front();
        }
    }

    fn free_game_popup_modal(&mut self, ctx: &Context) {
        if self.dialog_open()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.settings_open
            || self.pending_popups() > 1
            || !self.event_popups.is_empty()
            || !self.reminder_popups.is_empty()
        {
            return;
        }
        let Some(game) = self.free_games_popups.front().cloned() else {
            return;
        };
        if let Some(url) = game.image_url.as_deref() {
            self.request_game_image(ctx, &game.id, url);
        }
        let cover = self
            .game_images
            .get(&game.id)
            .map(|(_, texture)| texture.clone());
        let store_icon = self.brand_icons.store(&game.store).cloned();
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let ends = game
            .end_at
            .map(|end| tr.format_local_full_with(end, date_format, time_format));
        let more = self.pending_popups().saturating_sub(1);
        let mut close = false;
        let mut open_offer = false;
        let mut show_image = false;

        egui::Modal::new(Id::unique("free-game-popup-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 480.0));
                let cover_response = free_game_cover_ui(
                    ui,
                    cover.as_ref(),
                    Vec2::new(ui.available_width(), GAME_POPUP_IMAGE_H),
                    12,
                );
                if cover_response.clicked() {
                    show_image = true;
                }
                ui.add_space(14.0);
                widgets::category_chip(
                    ui,
                    tr.notify_category_free_game,
                    theme::p().success,
                    theme::success_soft(),
                    Some(theme::alpha(theme::p().success, 100)),
                );
                ui.add_space(8.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&game.title)
                            .font(theme::bold(21.0))
                            .color(theme::p().text),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    widgets::chip_icon(
                        ui,
                        store_icon.as_ref(),
                        "🎮",
                        &game.store,
                        theme::p().muted,
                        theme::p().surface_2,
                        Some(theme::p().border),
                    );
                    if game.key_giveaway {
                        widgets::chip(
                            ui,
                            &format!("🎯  {}", tr.free_games_kind_key),
                            theme::key_giveaway_fg(),
                            theme::key_giveaway_soft(),
                            Some(theme::key_giveaway_stroke()),
                        );
                    } else if game.kind == FreeGameKind::EarlyAccess {
                        widgets::chip(
                            ui,
                            &format!("✨  {}", tr.free_games_kind_early_access),
                            theme::p().accent_hover,
                            theme::accent_soft(),
                            Some(theme::alpha(theme::p().accent, 80)),
                        );
                    }
                    if let Some(worth) = &game.worth {
                        widgets::chip(
                            ui,
                            &format!("💰  {worth}"),
                            theme::p().muted,
                            theme::p().surface_2,
                            Some(theme::p().border),
                        );
                    }
                });
                if let Some(ends) = &ends {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!("📌  {} {ends}", tr.free_games_ends_label))
                            .font(theme::regular(12.5))
                            .color(theme::p().accent_hover),
                    );
                }
                if !game.description.is_empty() {
                    ui.add_space(8.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(&game.description)
                                .font(theme::regular(14.0))
                                .color(theme::p().text_soft),
                        )
                        .wrap(),
                    );
                }
                if more > 0 {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr.popup_more_waiting(more))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                    );
                }
                ui.add_space(18.0);
                if is_compact_ui(ctx) {
                    if widgets::button_full(ui, tr.close, ButtonKind::Primary, 40.0).clicked() {
                        close = true;
                    }
                    ui.add_space(6.0);
                    if widgets::button_full(
                        ui,
                        &format!("🔗  {}", tr.free_games_open_offer),
                        ButtonKind::Secondary,
                        40.0,
                    )
                    .clicked()
                    {
                        open_offer = true;
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                                .clicked()
                            {
                                close = true;
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("🔗  {}", tr.free_games_open_offer),
                                ButtonKind::Secondary,
                                40.0,
                                13.5,
                            )
                            .clicked()
                            {
                                open_offer = true;
                            }
                        });
                    });
                }
            });

        if show_image {
            if let Some(texture) = &cover {
                self.image_preview = Some(ImagePreview {
                    texture: texture.clone(),
                    title: game.title.clone(),
                });
            }
        } else if open_offer {
            self.free_games_popups.pop_front();
            self.open_link(&game.url);
        } else if close {
            self.free_games_popups.pop_front();
        }
    }

    fn multi_popup_modal(&mut self, ctx: &Context) {
        let existing_events: HashSet<Uuid> = self
            .store
            .calendar_events
            .iter()
            .map(|event| event.id)
            .collect();
        self.event_popups.retain(|id| existing_events.contains(id));
        let existing_reminders: HashSet<Uuid> = self
            .store
            .reminders
            .iter()
            .map(|reminder| reminder.id)
            .collect();
        self.reminder_popups
            .retain(|item| existing_reminders.contains(&item.id));

        if self.dialog_open()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.settings_open
            || self.pending_popups() <= 1
        {
            return;
        }

        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();

        let events: Vec<(Uuid, CalendarEvent, NaiveDate)> = self
            .event_popups
            .iter()
            .filter_map(|id| {
                self.store
                    .calendar_events
                    .iter()
                    .find(|event| event.id == *id)
                    .cloned()
                    .map(|event| {
                        let date = event.popup_date(today);
                        (*id, event, date)
                    })
            })
            .collect();
        let event_textures: Vec<Option<TextureHandle>> = events
            .iter()
            .map(|(_, event, _)| {
                event
                    .image
                    .as_ref()
                    .and_then(|url| self.texture_for_image(ctx, url))
            })
            .collect();

        let reminders: Vec<(Fired, Option<DateTime<Utc>>)> = self
            .reminder_popups
            .iter()
            .cloned()
            .map(|item| {
                let due = self
                    .store
                    .reminders
                    .iter()
                    .find(|reminder| reminder.id == item.id)
                    .map(|reminder| reminder.next_due());
                (item, due)
            })
            .collect();

        let games: Vec<FreeGame> = self.free_games_popups.iter().cloned().collect();
        for game in &games {
            if let Some(url) = game.image_url.as_deref() {
                self.request_game_image(ctx, &game.id, url);
            }
        }
        let game_covers: Vec<Option<TextureHandle>> = games
            .iter()
            .map(|game| {
                self.game_images
                    .get(&game.id)
                    .map(|(_, texture)| texture.clone())
            })
            .collect();
        let game_icons: Vec<Option<TextureHandle>> = games
            .iter()
            .map(|game| self.brand_icons.store(game.store).cloned())
            .collect();

        let total = self.pending_popups();
        let scroll_height = (ctx.content_rect().height() - 300.0).clamp(240.0, 390.0);
        let mut actions: Vec<PopupAction> = Vec::new();

        egui::Modal::new(Id::unique("multi-popup-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 500.0));
                ui.horizontal(|ui| {
                    let palette = theme::p();
                    let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    ui.painter()
                        .rect_filled(badge_rect, theme::rounded(12), theme::accent_soft());
                    ui.painter().text(
                        badge_rect.center(),
                        Align2::CENTER_CENTER,
                        "🔔",
                        theme::semibold(18.0),
                        palette.accent_hover,
                    );
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(tr.popup_notifications_title)
                                .font(theme::bold(20.0))
                                .color(palette.text),
                        );
                        ui.label(
                            RichText::new(tr.popup_notifications_count(total))
                                .font(theme::regular(12.5))
                                .color(palette.muted),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                ScrollArea::vertical()
                    .id_salt("multi-popup-scroll")
                    .max_height(scroll_height)
                    .min_scrolled_height(scroll_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() - 10.0).max(160.0));
                        let mut first = true;
                        for ((id, event, date), texture) in events.iter().zip(event_textures.iter())
                        {
                            if !first {
                                ui.add_space(8.0);
                            }
                            first = false;
                            if let Some(action) = multi_event_card_ui(
                                ui,
                                *id,
                                event,
                                *date,
                                texture.as_ref(),
                                tr,
                                date_format,
                                time_format,
                            ) {
                                actions.push(action);
                            }
                        }
                        for (item, due) in &reminders {
                            if !first {
                                ui.add_space(8.0);
                            }
                            first = false;
                            if let Some(action) =
                                multi_reminder_card_ui(ui, item, *due, tr, date_format, time_format)
                            {
                                actions.push(action);
                            }
                        }
                        for ((game, cover), icon) in
                            games.iter().zip(game_covers.iter()).zip(game_icons.iter())
                        {
                            if !first {
                                ui.add_space(8.0);
                            }
                            first = false;
                            if let Some(action) = multi_free_game_card_ui(
                                ui,
                                game,
                                cover.as_ref(),
                                icon.as_ref(),
                                tr,
                                date_format,
                                time_format,
                            ) {
                                actions.push(action);
                            }
                        }
                    });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                            .on_hover_text(tr.popup_close_all)
                            .clicked()
                        {
                            actions.push(PopupAction::CloseAll);
                        }
                    });
                });
            });

        for action in actions {
            match action {
                PopupAction::CloseAll => {
                    self.event_popups.clear();
                    self.reminder_popups.clear();
                    self.free_games_popups.clear();
                }
                PopupAction::DismissEvent(id) => {
                    self.event_popups.retain(|queued| *queued != id);
                }
                PopupAction::OpenEvent(id) => {
                    self.event_popups.retain(|queued| *queued != id);
                    if let Some(event) = self
                        .store
                        .calendar_events
                        .iter()
                        .find(|event| event.id == id)
                    {
                        let date = event.popup_date(today);
                        self.view = View::Calendar;
                        self.selected_date = date;
                        self.calendar_year = date.year();
                        self.calendar_month = date.month();
                        self.show_window(ctx);
                    }
                }
                PopupAction::DismissReminder { id, seq } => {
                    self.reminder_popups
                        .retain(|queued| !(queued.id == id && queued.seq == seq));
                }
                PopupAction::DoneReminder(id) => {
                    self.reminder_popups.retain(|queued| queued.id != id);
                    self.check_reminder(id);
                }
                PopupAction::OpenReminder(id) => {
                    self.reminder_popups.retain(|queued| queued.id != id);
                    self.view = View::Reminders;
                    self.open_edit_editor(id);
                    self.show_window(ctx);
                }
                PopupAction::DismissGame(id) => {
                    self.free_games_popups.retain(|queued| queued.id != id);
                }
                PopupAction::OpenGame(id) => {
                    let url = self
                        .free_games_popups
                        .iter()
                        .find(|queued| queued.id == id)
                        .map(|queued| queued.url.clone());
                    self.free_games_popups.retain(|queued| queued.id != id);
                    if let Some(url) = url {
                        self.open_link(&url);
                    }
                }
                PopupAction::OpenLink(link) => self.open_link(&link),
                PopupAction::PreviewImage(preview) => {
                    self.image_preview = Some(preview);
                }
            }
        }
    }

    fn settings_modal(&mut self, ctx: &Context) {
        if !self.settings_open || self.dialog_open() {
            return;
        }

        let tr = self.tr();
        let mut close = false;
        #[cfg(not(target_os = "android"))]
        let mut new_autostart: Option<bool> = None;
        #[cfg(not(target_os = "android"))]
        let mut new_close_to_tray: Option<bool> = None;
        #[cfg(not(target_os = "android"))]
        let mut pending_disable_startup: Option<StartupSetting> = None;
        let mut new_theme: Option<ThemeMode> = None;
        let mut theme_mode = self.store.settings.theme;
        let mut new_language: Option<Language> = None;
        let mut language = self.store.settings.language;
        let mut date_format = self.store.settings.date_format;
        let mut new_date_format: Option<DateFormat> = None;
        let mut time_format = self.store.settings.time_format;
        let mut new_time_format: Option<TimeFormat> = None;
        let mut settings_tab = self.settings_tab;
        let mut new_free_games: Option<bool> = None;
        let free_games_enabled = self.store.settings.free_games.enabled;
        let mut check_interval = self.store.settings.free_games.check_interval_minutes;
        let mut platform_filter = self.store.settings.free_games.platform;
        let mut excluded_stores = self.store.settings.free_games.excluded_stores.clone();
        let mut remote = self.store.settings.remote.clone();
        let mut notification_sounds = self.store.settings.notification_sounds.clone();
        let mut notification_delivery = self.store.settings.notification_delivery;
        let mut new_notification_delivery: Option<NotificationDelivery> = None;
        #[cfg(not(target_os = "android"))]
        let show_window_on_notify = self.store.settings.show_window_on_notify;
        #[cfg(not(target_os = "android"))]
        let mut new_show_window_on_notify: Option<bool> = None;
        let mut pick_sound: Option<NotificationKind> = None;
        let mut remote_help = self.remote_help;
        let mut test_channel: Option<Channel> = None;
        let mut do_export: Option<storage::BackupScope> = None;
        let mut do_import: Option<storage::BackupScope> = None;
        let mut open_repo = false;

        #[cfg(not(target_os = "android"))]
        let tray_available = self.tray.is_some();
        #[cfg(not(target_os = "android"))]
        let autostart_enabled = self.autostart_enabled;
        #[cfg(not(target_os = "android"))]
        let close_to_tray = self.store.settings.close_to_tray && tray_available;
        let data_path = self.data_path.clone();
        let remote_testing = self.remote_testing;
        let remote_status = self.remote_status.clone();
        let telegram_icon = self.channel_icons.telegram.clone();
        let discord_icon = self.channel_icons.discord.clone();
        let whatsapp_icon = self.channel_icons.whatsapp.clone();
        let signal_icon = self.channel_icons.signal.clone();
        let github_icon = self.brand_icons.github().cloned();

        let compact = is_compact_ui(ctx);
        let very_short = ctx.content_rect().height() < 300.0;
        let response = egui::Modal::new(Id::unique("settings-modal"))
            .frame(modal_frame(ctx))
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(modal_width(ctx, 560.0));
                modal_title(ui, tr.settings_title, tr.settings_subtitle_platform());
                if !very_short {
                    ui.add_space(12.0);
                }
                ui.horizontal_wrapped(|ui| {
                    let tabs = [
                        (SettingsTab::All, tr.settings_tab_all),
                        (SettingsTab::App, tr.settings_tab_app),
                        (SettingsTab::Calendar, tr.settings_tab_calendar),
                        (SettingsTab::Reminders, tr.settings_tab_reminders),
                        (SettingsTab::FreeGames, tr.settings_tab_free_games),
                    ];
                    for (tab, label) in tabs {
                        if widgets::selectable_chip(ui, label, settings_tab == tab).clicked() {
                            settings_tab = tab;
                        }
                    }
                });
                ui.add_space(if very_short { 4.0 } else { 12.0 });
                let show_all = settings_tab == SettingsTab::All;
                let show_app = show_all || settings_tab == SettingsTab::App;
                let show_calendar = show_all || settings_tab == SettingsTab::Calendar;
                let show_reminders = show_all || settings_tab == SettingsTab::Reminders;
                let show_free_games = show_all || settings_tab == SettingsTab::FreeGames;

                let body_max_height = if very_short {
                    (ctx.content_rect().height() - 118.0).max(28.0)
                } else {
                    (ctx.content_rect().height() - if compact { 350.0 } else { 280.0 })
                        .clamp(if compact { 96.0 } else { 220.0 }, 430.0)
                };
                ScrollArea::vertical()
                    .id_salt("settings-scroll")
                    .max_height(body_max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                        if show_app {
                            #[cfg(not(target_os = "android"))]
                            {
                                widgets::section_label(ui, tr.section_startup);
                                ui.add_space(4.0);

                                setting_row_with_badge(
                                    ui,
                                    tr.autostart_title,
                                    Some(tr.startup_badge_recommended),
                                    tr.autostart_desc,
                                    |ui| {
                                        let mut value = autostart_enabled;
                                        if widgets::toggle(ui, &mut value, tr.autostart_title)
                                            .changed()
                                        {
                                            if value {
                                                new_autostart = Some(true);
                                            } else {
                                                pending_disable_startup =
                                                    Some(StartupSetting::Autostart);
                                            }
                                        }
                                    },
                                );

                                ui.add_space(8.0);
                                let close_desc = if tray_available {
                                    tr.close_to_tray_desc
                                } else {
                                    tr.close_to_tray_desc_no_tray
                                };
                                setting_row_with_badge(
                                    ui,
                                    tr.close_to_tray_title,
                                    Some(tr.startup_badge_extremely_recommended),
                                    close_desc,
                                    |ui| {
                                        let mut value = close_to_tray;
                                        let response =
                                            widgets::toggle(ui, &mut value, tr.close_to_tray_title);
                                        if response.changed() && tray_available {
                                            if value {
                                                new_close_to_tray = Some(true);
                                            } else {
                                                pending_disable_startup =
                                                    Some(StartupSetting::CloseToTray);
                                            }
                                        }
                                        if !tray_available {
                                            response.on_hover_text(tr.tray_unavailable_tip);
                                        }
                                    },
                                );

                                ui.add_space(18.0);
                            }
                            widgets::section_label(ui, tr.section_notification_delivery);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.notification_delivery_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.notification_delivery_desc_platform())
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let delivery_options: Vec<(
                                        NotificationDelivery,
                                        &'static str,
                                    )> = NotificationDelivery::ALL
                                        .iter()
                                        .map(|value| {
                                            let label = match value {
                                                NotificationDelivery::Both => {
                                                    tr.notification_delivery_both
                                                }
                                                NotificationDelivery::System => {
                                                    tr.notification_delivery_system_platform()
                                                }
                                                NotificationDelivery::App => {
                                                    tr.notification_delivery_app
                                                }
                                            };
                                            (*value, label)
                                        })
                                        .collect();
                                    if widgets::segmented(
                                        ui,
                                        &delivery_options,
                                        &mut notification_delivery,
                                    ) {
                                        new_notification_delivery = Some(notification_delivery);
                                    }
                                });

                            #[cfg(not(target_os = "android"))]
                            {
                                ui.add_space(8.0);
                                let open_enabled = notification_delivery.includes_app();
                                let open_desc = if open_enabled {
                                    tr.notification_open_desc
                                } else {
                                    tr.notification_open_unavailable
                                };
                                setting_row(ui, tr.notification_open_title, open_desc, |ui| {
                                    let mut value = show_window_on_notify
                                        && notification_delivery.includes_app();
                                    let response = widgets::toggle_enabled(
                                        ui,
                                        &mut value,
                                        open_enabled,
                                        tr.notification_open_title,
                                    );
                                    if response.changed() && open_enabled {
                                        new_show_window_on_notify = Some(value);
                                    }
                                    if !open_enabled {
                                        response.on_hover_text(tr.notification_open_unavailable);
                                    }
                                });
                            }
                        }

                        if show_app {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_appearance);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.theme_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.theme_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let options: Vec<(ThemeMode, &'static str)> = ThemeMode::ALL
                                        .iter()
                                        .map(|mode| {
                                            let label = match mode {
                                                ThemeMode::Dark => tr.theme_dark,
                                                ThemeMode::Light => tr.theme_light,
                                            };
                                            (*mode, label)
                                        })
                                        .collect();
                                    if widgets::segmented(ui, &options, &mut theme_mode) {
                                        new_theme = Some(theme_mode);
                                    }
                                });

                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_language);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.language_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.language_desc_platform())
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let options: Vec<(Language, &'static str)> = Language::ALL
                                        .iter()
                                        .map(|language| {
                                            let label = match language {
                                                Language::En => tr.language_en,
                                                Language::PtBr => tr.language_pt,
                                                Language::Es => tr.language_es,
                                                Language::Ru => tr.language_ru,
                                                Language::Zh => tr.language_zh,
                                                Language::Ar => tr.language_ar,
                                            };
                                            (*language, label)
                                        })
                                        .collect();
                                    let current_label = options
                                        .iter()
                                        .find(|(value, _)| *value == language)
                                        .map(|(_, label)| *label)
                                        .unwrap_or(tr.language_en);
                                    let previous_language = language;
                                    egui::ComboBox::from_id_salt("settings-language")
                                        .width(240.0)
                                        .height(280.0)
                                        .selected_text(
                                            RichText::new(current_label)
                                                .font(theme::medium(13.0))
                                                .color(theme::p().text),
                                        )
                                        .show_ui(ui, |ui| {
                                            for (value, label) in &options {
                                                ui.selectable_value(&mut language, *value, *label);
                                            }
                                        });
                                    if language != previous_language {
                                        new_language = Some(language);
                                    }
                                });
                        }

                        if show_calendar {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_calendar_settings);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.date_format_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.date_format_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let date_options: Vec<(DateFormat, &'static str)> =
                                        DateFormat::ALL
                                            .iter()
                                            .map(|value| {
                                                let label = match value {
                                                    DateFormat::Auto => tr.date_format_auto,
                                                    DateFormat::Mdy => tr.date_format_mdy,
                                                    DateFormat::Dmy => tr.date_format_dmy,
                                                    DateFormat::Ymd => tr.date_format_ymd,
                                                };
                                                (*value, label)
                                            })
                                            .collect();
                                    if widgets::segmented(ui, &date_options, &mut date_format) {
                                        new_date_format = Some(date_format);
                                    }
                                    ui.add_space(14.0);
                                    ui.label(
                                        RichText::new(tr.time_format_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.time_format_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let time_options: Vec<(TimeFormat, &'static str)> =
                                        TimeFormat::ALL
                                            .iter()
                                            .map(|value| {
                                                let label = match value {
                                                    TimeFormat::Auto => tr.time_format_auto,
                                                    TimeFormat::TwelveHour => tr.time_format_12h,
                                                    TimeFormat::TwentyFourHour => {
                                                        tr.time_format_24h
                                                    }
                                                };
                                                (*value, label)
                                            })
                                            .collect();
                                    if widgets::segmented(ui, &time_options, &mut time_format) {
                                        new_time_format = Some(time_format);
                                    }
                                    if let Some(sample) = NaiveDate::from_ymd_opt(2026, 12, 17)
                                        .and_then(|date| date.and_hms_opt(14, 30, 0))
                                    {
                                        ui.add_space(12.0);
                                        egui::Frame::new()
                                            .fill(theme::p().input)
                                            .corner_radius(theme::rounded(10))
                                            .inner_margin(Margin::symmetric(12, 9))
                                            .stroke(Stroke::new(1.0, theme::p().border))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                ui.label(
                                                    RichText::new(tr.date_format_preview)
                                                        .font(theme::regular(11.0))
                                                        .color(theme::p().faint),
                                                );
                                                ui.label(
                                                    RichText::new(tr.format_naive_full_with(
                                                        sample,
                                                        date_format,
                                                        time_format,
                                                    ))
                                                    .font(theme::semibold(13.5))
                                                    .color(theme::p().text),
                                                );
                                            });
                                    }
                                });
                        }

                        if show_free_games {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_free_games);
                            ui.add_space(4.0);
                            setting_row(
                                ui,
                                tr.free_games_alerts_title,
                                &tr.free_games_alerts_desc_for(check_interval),
                                |ui| {
                                    let mut value = free_games_enabled;
                                    if widgets::toggle(ui, &mut value, tr.free_games_alerts_title)
                                        .changed()
                                    {
                                        new_free_games = Some(value);
                                    }
                                },
                            );
                            ui.add_space(6.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(tr.free_games_auto_note_for(check_interval))
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );

                            ui.add_space(10.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.free_games_check_interval_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.free_games_check_interval_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        widgets::number_input(
                                            ui,
                                            &mut check_interval,
                                            56.0,
                                            freegames::MIN_POLL_MINUTES
                                                ..=freegames::MAX_POLL_MINUTES,
                                        );
                                        ui.label(
                                            RichText::new(tr.free_games_interval_unit)
                                                .font(theme::medium(12.5))
                                                .color(theme::p().muted),
                                        );
                                    });
                                });

                            ui.add_space(10.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.free_games_platform_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.free_games_platform_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let platform_options: Vec<(PlatformFilter, &'static str)> =
                                        PlatformFilter::ALL
                                            .iter()
                                            .map(|value| {
                                                let label = match value {
                                                    PlatformFilter::All => tr.platform_all,
                                                    PlatformFilter::Pc => tr.platform_pc,
                                                    PlatformFilter::Console => tr.platform_console,
                                                    PlatformFilter::Mobile => tr.platform_mobile,
                                                };
                                                (*value, label)
                                            })
                                            .collect();
                                    widgets::segmented(ui, &platform_options, &mut platform_filter);
                                });

                            ui.add_space(10.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.free_games_stores_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.free_games_stores_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for store in freegames::KNOWN_STORES {
                                            let included =
                                                !excluded_stores.iter().any(|excluded| {
                                                    excluded.eq_ignore_ascii_case(store)
                                                });
                                            if widgets::selectable_chip(ui, store, included)
                                                .clicked()
                                            {
                                                if included {
                                                    excluded_stores.push(store.to_string());
                                                } else {
                                                    excluded_stores.retain(|excluded| {
                                                        !excluded.eq_ignore_ascii_case(store)
                                                    });
                                                }
                                            }
                                        }
                                    });
                                });
                        }

                        if show_app {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_sounds);
                            ui.add_space(4.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(tr.sounds_desc_platform())
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    modal_label(ui, tr.notification_volume_title);
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        let control_size = 26.0;
                                        let value_width = 46.0;
                                        let gaps = 8.0 * 3.0;
                                        let slider_width = (ui.available_width()
                                            - control_size * 2.0
                                            - value_width
                                            - gaps)
                                            .max(80.0);
                                        let volume_down = widgets::icon_button_enabled(
                                            ui,
                                            "−",
                                            ButtonKind::Secondary,
                                            control_size,
                                            notification_sounds.volume > 0,
                                        );
                                        if volume_down.clicked() {
                                            notification_sounds.volume =
                                                notification_sounds.volume.saturating_sub(5);
                                        }
                                        ui.allocate_ui_with_layout(
                                            vec2(slider_width, control_size),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                ui.set_width(slider_width);
                                                widgets::slider_percent(
                                                    ui,
                                                    &mut notification_sounds.volume,
                                                );
                                            },
                                        );
                                        let volume_up = widgets::icon_button_enabled(
                                            ui,
                                            "+",
                                            ButtonKind::Secondary,
                                            control_size,
                                            notification_sounds.volume < 100,
                                        );
                                        if volume_up.clicked() {
                                            notification_sounds.volume =
                                                (notification_sounds.volume + 5).min(100);
                                        }
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}%",
                                                        notification_sounds.volume
                                                    ))
                                                    .font(theme::semibold(12.5))
                                                    .color(theme::p().text_soft),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(4.0);
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.notification_volume_desc)
                                                .font(theme::regular(11.5))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.add_space(10.0);
                                    let rows: Vec<_> = NotificationKind::ALL
                                        .into_iter()
                                        .map(|kind| {
                                            let label = match kind {
                                                NotificationKind::Reminder => {
                                                    tr.sound_reminder_title
                                                }
                                                NotificationKind::Calendar => {
                                                    tr.sound_calendar_title
                                                }
                                                NotificationKind::FreeGame => {
                                                    tr.sound_free_game_title
                                                }
                                            };
                                            (kind, label)
                                        })
                                        .collect();
                                    for (index, (kind, label)) in rows.into_iter().enumerate() {
                                        if index > 0 {
                                            ui.add_space(10.0);
                                            ui.separator();
                                            ui.add_space(10.0);
                                        }
                                        ui.label(
                                            RichText::new(label)
                                                .font(theme::semibold(13.0))
                                                .color(theme::p().text),
                                        );
                                        ui.add_space(6.0);
                                        let custom_active =
                                            notification_sounds.has_custom_file(kind);
                                        let current_sound = notification_sounds.sound(kind);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                            for sound in NotificationSound::clips(kind)
                                                .iter()
                                                .copied()
                                                .chain(std::iter::once(NotificationSound::Silent))
                                            {
                                                let selected =
                                                    !custom_active && current_sound == sound;
                                                if widgets::selectable_chip(
                                                    ui,
                                                    tr.sound_label(sound),
                                                    selected,
                                                )
                                                .clicked()
                                                {
                                                    let (value, custom) =
                                                        notification_sounds.slot_mut(kind);
                                                    *value = sound;
                                                    *custom = None;
                                                    let volume = notification_sounds.volume;
                                                    crate::notify::play_sound(sound, None, volume);
                                                }
                                            }
                                        });
                                        ui.add_space(6.0);
                                        let custom_label = notification_sounds
                                            .custom_path(kind)
                                            .map(display_file_name);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                            if widgets::button_sized(
                                                ui,
                                                &format!("🎵  {}", tr.sound_choose_file),
                                                ButtonKind::Secondary,
                                                30.0,
                                                12.0,
                                            )
                                            .clicked()
                                            {
                                                pick_sound = Some(kind);
                                            }
                                            if custom_active {
                                                if let Some(name) = custom_label {
                                                    ui.label(
                                                        RichText::new(format!("📁  {name}"))
                                                            .font(theme::medium(12.0))
                                                            .color(theme::p().text_soft),
                                                    );
                                                }
                                                if widgets::button_sized(
                                                    ui,
                                                    &format!("🗑  {}", tr.sound_remove_custom),
                                                    ButtonKind::DangerGhost,
                                                    30.0,
                                                    12.0,
                                                )
                                                .clicked()
                                                {
                                                    let (value, custom) =
                                                        notification_sounds.slot_mut(kind);
                                                    *custom = None;
                                                    let sound = *value;
                                                    let volume = notification_sounds.volume;
                                                    crate::notify::play_sound(sound, None, volume);
                                                }
                                            } else {
                                                ui.label(
                                                    RichText::new(tr.sound_custom_file)
                                                        .font(theme::regular(12.0))
                                                        .color(theme::p().muted),
                                                );
                                            }
                                        });
                                    }
                                    ui.add_space(10.0);
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.sound_file_hint_platform())
                                                .font(theme::regular(11.5))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                });
                        }

                        if show_reminders {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_notifications);
                            ui.add_space(4.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(tr.notifications_intro)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);

                            let telegram_testing = remote_testing[Channel::Telegram.index()];
                            let telegram_clicked = remote_card(
                                ui,
                                tr,
                                telegram_icon.as_ref(),
                                tr.telegram_title,
                                tr.telegram_desc,
                                &mut remote.telegram.enabled,
                                telegram_testing,
                                remote_status[Channel::Telegram.index()].as_ref(),
                                &mut remote_help[Channel::Telegram.index()],
                                |ui| {
                                    modal_label(ui, tr.telegram_token_label);
                                    widgets::secret_input(
                                        ui,
                                        &mut remote.telegram.bot_token,
                                        tr.telegram_token_hint,
                                    );
                                    ui.add_space(8.0);
                                    modal_label(ui, tr.telegram_chat_label);
                                    widgets::text_input(
                                        ui,
                                        &mut remote.telegram.chat_id,
                                        tr.telegram_chat_hint,
                                    );
                                },
                                |ui| telegram_tutorial(ui, tr),
                            );
                            if telegram_clicked {
                                test_channel = Some(Channel::Telegram);
                            }

                            ui.add_space(10.0);

                            let discord_testing = remote_testing[Channel::Discord.index()];
                            let discord_clicked = remote_card(
                                ui,
                                tr,
                                discord_icon.as_ref(),
                                tr.discord_title,
                                tr.discord_desc,
                                &mut remote.discord.enabled,
                                discord_testing,
                                remote_status[Channel::Discord.index()].as_ref(),
                                &mut remote_help[Channel::Discord.index()],
                                |ui| {
                                    modal_label(ui, tr.discord_webhook_label);
                                    widgets::secret_input(
                                        ui,
                                        &mut remote.discord.webhook_url,
                                        tr.discord_webhook_hint,
                                    );
                                },
                                |ui| discord_tutorial(ui, tr),
                            );
                            if discord_clicked {
                                test_channel = Some(Channel::Discord);
                            }

                            ui.add_space(14.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(format!("ℹ  {}", tr.unsupported_title))
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.unsupported_intro)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                });
                            ui.add_space(8.0);
                            unsupported_card(
                                ui,
                                tr.whatsapp_unsupported_title,
                                tr.whatsapp_unsupported_body,
                                whatsapp_icon.as_ref(),
                            );
                            ui.add_space(8.0);
                            unsupported_card(
                                ui,
                                tr.signal_unsupported_title,
                                tr.signal_unsupported_body,
                                signal_icon.as_ref(),
                            );
                            ui.add_space(8.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(format!("💡  {}", tr.unsupported_use_instead))
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );

                            ui.add_space(8.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(format!("🔒  {}", tr.credentials_note))
                                        .font(theme::regular(11.5))
                                        .color(theme::p().faint),
                                )
                                .wrap(),
                            );
                        }

                        if show_app {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_data);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.data_location_platform())
                                            .font(theme::regular(12.5))
                                            .color(theme::p().muted),
                                    );
                                    ui.add_space(3.0);
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(data_path.display().to_string())
                                                .font(theme::medium(12.0))
                                                .color(theme::p().text_soft),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(10.0);
                                    if compact {
                                        if widgets::button_full(
                                            ui,
                                            &format!("📤  {}", tr.export_backup),
                                            ButtonKind::Secondary,
                                            36.0,
                                        )
                                        .clicked()
                                        {
                                            do_export = Some(storage::BackupScope::Everything);
                                        }
                                        ui.add_space(6.0);
                                        if widgets::button_full(
                                            ui,
                                            &format!("📥  {}", tr.import_backup),
                                            ButtonKind::Secondary,
                                            36.0,
                                        )
                                        .clicked()
                                        {
                                            do_import = Some(storage::BackupScope::Everything);
                                        }
                                    } else {
                                        ui.horizontal(|ui| {
                                            let export_response = widgets::button_compact(
                                                ui,
                                                &format!("📤  {}", tr.export_backup),
                                                ButtonKind::Secondary,
                                                36.0,
                                                13.0,
                                            );
                                            if let Some(scope) = backup_scope_menu(
                                                ui,
                                                &export_response,
                                                tr,
                                                egui::RectAlign::BOTTOM_START,
                                                6.0,
                                                250.0,
                                            ) {
                                                do_export = Some(scope);
                                            } else {
                                                #[cfg(not(target_os = "android"))]
                                                if export_response.clicked() {
                                                    do_export =
                                                        Some(storage::BackupScope::Everything);
                                                }
                                            }
                                            let import_response = widgets::button_compact(
                                                ui,
                                                &format!("📥  {}", tr.import_backup),
                                                ButtonKind::Secondary,
                                                36.0,
                                                13.0,
                                            );
                                            if let Some(scope) = backup_scope_menu(
                                                ui,
                                                &import_response,
                                                tr,
                                                egui::RectAlign::BOTTOM_START,
                                                6.0,
                                                250.0,
                                            ) {
                                                do_import = Some(scope);
                                            } else {
                                                #[cfg(not(target_os = "android"))]
                                                if import_response.clicked() {
                                                    do_import =
                                                        Some(storage::BackupScope::Everything);
                                                }
                                            }
                                        });
                                    }
                                    ui.add_space(4.0);
                                    widgets::selectable_label(
                                        ui,
                                        Label::new(
                                            RichText::new(tr.backup_hint_platform())
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                });

                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_about);
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Memori")
                                            .font(theme::semibold(15.0))
                                            .color(theme::p().text),
                                    );
                                    ui.label(
                                        RichText::new(tr.about_version(storage::APP_VERSION))
                                            .font(theme::regular(12.5))
                                            .color(theme::p().muted),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(tr.about_tagline)
                                            .font(theme::regular(12.5))
                                            .color(theme::p().text_soft),
                                    );
                                    ui.add_space(8.0);
                                    if widgets::button_icon_sized(
                                        ui,
                                        github_icon.as_ref(),
                                        tr.github_button,
                                        ButtonKind::Secondary,
                                        34.0,
                                        12.5,
                                    )
                                    .on_hover_text(tr.open_repo_hint)
                                    .clicked()
                                    {
                                        open_repo = true;
                                    }
                                });
                            });
                        }
                    });

                ui.add_space(if very_short { 3.0 } else { 16.0 });
                if very_short {
                    if widgets::button_full(ui, tr.close, ButtonKind::Primary, 32.0).clicked() {
                        close = true;
                    }
                } else if compact {
                    if widgets::button_full(ui, tr.close, ButtonKind::Primary, 40.0).clicked() {
                        close = true;
                    }
                    ui.add_space(6.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(tr.autosave_note)
                                .font(theme::regular(12.0))
                                .color(theme::p().faint),
                        )
                        .wrap(),
                    );
                } else {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                                .clicked()
                            {
                                close = true;
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(tr.autosave_note)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().faint),
                                );
                            });
                        });
                    });
                }
            });

        if response.should_close() {
            close = true;
        }

        if close {
            self.settings_open = false;
        }
        self.settings_tab = settings_tab;
        if let Some(format) = new_date_format {
            if self.store.settings.date_format != format {
                self.store.settings.date_format = format;
                self.persist();
            }
        }
        if let Some(format) = new_time_format {
            if self.store.settings.time_format != format {
                self.store.settings.time_format = format;
                self.persist();
            }
        }
        #[cfg(not(target_os = "android"))]
        if let Some(value) = new_autostart {
            self.apply_autostart(value);
        }
        #[cfg(not(target_os = "android"))]
        if let Some(value) = new_close_to_tray {
            self.apply_close_to_tray(value);
        }
        #[cfg(not(target_os = "android"))]
        if let Some(setting) = pending_disable_startup {
            self.confirm_disable_startup = Some(setting);
        }
        if let Some(mode) = new_theme {
            self.apply_theme(ctx, mode);
        }
        if let Some(language) = new_language {
            self.apply_language(ctx, language);
        }
        if let Some(enabled) = new_free_games {
            self.apply_free_games_enabled(ctx, enabled);
        }
        let free_games_changed = {
            let fg = &mut self.store.settings.free_games;
            let changed = fg.check_interval_minutes != check_interval
                || fg.platform != platform_filter
                || fg.excluded_stores != excluded_stores;
            if changed {
                fg.check_interval_minutes = check_interval;
                fg.platform = platform_filter;
                fg.excluded_stores = excluded_stores;
                freegames::sanitize_settings(fg);
            }
            changed
        };
        if free_games_changed {
            self.persist();
        }
        if notification_sounds != self.store.settings.notification_sounds {
            self.store.settings.notification_sounds = notification_sounds;
            self.persist();
        }
        if let Some(delivery) = new_notification_delivery {
            if self.store.settings.notification_delivery != delivery {
                self.store.settings.notification_delivery = delivery;
                if !delivery.includes_app() {
                    self.store.settings.show_window_on_notify = false;
                    self.clear_pending_popups();
                }
                self.persist();
            }
        }
        #[cfg(not(target_os = "android"))]
        if let Some(value) = new_show_window_on_notify {
            let can_open = self.store.settings.notification_delivery.includes_app();
            let next = value && can_open;
            if self.store.settings.show_window_on_notify != next {
                self.store.settings.show_window_on_notify = next;
                self.persist();
            }
        }
        if let Some(kind) = pick_sound {
            self.begin_sound_pick(kind);
        }
        self.remote_help = remote_help;
        if remote != self.store.settings.remote {
            let old = &self.store.settings.remote;
            if remote.telegram.bot_token != old.telegram.bot_token
                || remote.telegram.chat_id != old.telegram.chat_id
            {
                self.remote_status[Channel::Telegram.index()] = None;
            }
            if remote.discord.webhook_url != old.discord.webhook_url {
                self.remote_status[Channel::Discord.index()] = None;
            }
            self.store.settings.remote = remote;
            self.persist();
        }
        if let Some(channel) = test_channel {
            let remote = &self.store.settings.remote;
            let filled = match channel {
                Channel::Telegram => {
                    !remote.telegram.bot_token.trim().is_empty()
                        && !remote.telegram.chat_id.trim().is_empty()
                }
                Channel::Discord => !remote.discord.webhook_url.trim().is_empty(),
            };
            if filled {
                self.spawn_remote_test(ctx, channel);
            } else {
                let message = self.tr().test_missing_fields;
                self.toast(ToastKind::Error, message);
            }
        }
        if let Some(scope) = do_export {
            self.begin_export(scope);
        }
        if let Some(scope) = do_import {
            self.begin_import(scope);
        }
        if open_repo {
            let _ = open_external("https://github.com/Kapie77/Memori");
        }
    }

    #[cfg(target_os = "android")]
    fn android_pick(&mut self, mode: DialogMode, mime: &str) {
        let request = next_android_request();
        self.android_dialog = Some(AndroidDialogState {
            request,
            mode,
            temp_path: None,
        });
        crate::android::pick_file(request, mime);
    }

    #[cfg(target_os = "android")]
    fn android_save(&mut self, mode: DialogMode, name: &str, mime: &str, temp_path: PathBuf) {
        let request = next_android_request();
        self.android_dialog = Some(AndroidDialogState {
            request,
            mode,
            temp_path: Some(temp_path.clone()),
        });
        crate::android::save_file(request, name, mime, &temp_path);
    }

    #[cfg(target_os = "android")]
    fn android_poll_dialog(&mut self) {
        let Some(state) = self.android_dialog.as_ref() else {
            return;
        };
        let request = state.request;
        let Some(result) = crate::android::take_file_result(request) else {
            return;
        };
        let Some(state) = self.android_dialog.take() else {
            return;
        };
        let mode = state.mode;
        let cleanup = state.temp_path;
        match result {
            crate::android::AndroidFileResult::Cancelled => {
                if matches!(mode, DialogMode::ExportCalendar) {
                    self.calendar_export_filter = None;
                }
            }
            crate::android::AndroidFileResult::Error(err) => {
                if matches!(mode, DialogMode::ExportCalendar) {
                    self.calendar_export_filter = None;
                }
                let message = match mode {
                    DialogMode::Import(_)
                    | DialogMode::ImportCalendar
                    | DialogMode::EventImage
                    | DialogMode::EventSound
                    | DialogMode::SoundFile(_) => self.tr().import_failed(&err),
                    _ => self.tr().save_failed(&err),
                };
                self.toast(ToastKind::Error, message);
            }
            crate::android::AndroidFileResult::Picked(path) => {
                match mode {
                    DialogMode::Import(scope) => self.finish_import(&path, scope),
                    DialogMode::ImportCalendar => self.finish_calendar_import_file(&path),
                    DialogMode::EventImage => self.finish_event_image(&path),
                    DialogMode::EventSound => self.finish_event_sound(&path),
                    DialogMode::SoundFile(kind) => self.finish_sound_pick(kind, &path),
                    _ => {}
                }
                let _ = std::fs::remove_file(&path);
            }
            crate::android::AndroidFileResult::Saved(display_name) => match mode {
                DialogMode::Export(scope) => self.finish_android_export(&display_name, scope),
                DialogMode::ExportCalendar => {
                    self.finish_android_calendar_export(&display_name);
                }
                _ => {}
            },
        }
        if let Some(temp) = cleanup {
            let _ = std::fs::remove_file(temp);
        }
    }

    #[cfg(target_os = "android")]
    fn finish_android_export(&mut self, display_name: &str, scope: storage::BackupScope) {
        let tr = self.tr();
        let reminders = if scope.includes_reminders() {
            self.store.reminders.len()
        } else {
            0
        };
        let events = if scope.includes_calendar() {
            self.store.calendar_events.len()
        } else {
            0
        };
        let count_text = backup_scope_counts(&tr, scope, reminders, events);
        let message = tr.export_done(&count_text, display_name);
        self.toast(ToastKind::Success, message);
    }

    #[cfg(target_os = "android")]
    fn finish_android_calendar_export(&mut self, display_name: &str) {
        let tr = self.tr();
        let filter = self
            .calendar_export_filter
            .take()
            .unwrap_or(CalendarExportFilter::All);
        let count = self.filtered_calendar_events(&filter).len();
        let message = tr.calendar_exported_toast(&tr.events_count(count), display_name);
        self.toast(ToastKind::Success, message);
    }

    #[cfg(not(target_os = "android"))]
    fn file_dialog_ui(&mut self, ctx: &Context) {
        let (picked, finished) = {
            let Some(dialog) = self.file_dialog.as_mut() else {
                return;
            };
            dialog.update(ctx);
            let picked = dialog.take_picked();
            // `Cancelled` e `Closed` também encerram o diálogo: sem isto o app
            // ficaria preso com `file_dialog = Some(..)` e os modais não abririam.
            let finished = !matches!(dialog.state(), DialogState::Open);
            (picked, finished)
        };

        if finished {
            let mode = self.dialog_mode.take();
            self.file_dialog = None;
            if let Some(path) = picked {
                match mode {
                    Some(DialogMode::Export(scope)) => self.finish_export(&path, scope),
                    Some(DialogMode::Import(scope)) => self.finish_import(&path, scope),
                    Some(DialogMode::ExportCalendar) => self.finish_calendar_export(&path),
                    Some(DialogMode::ImportCalendar) => self.finish_calendar_import_file(&path),
                    Some(DialogMode::EventImage) => self.finish_event_image(&path),
                    Some(DialogMode::EventSound) => self.finish_event_sound(&path),
                    Some(DialogMode::SoundFile(kind)) => self.finish_sound_pick(kind, &path),
                    None => {}
                }
            } else if matches!(mode, Some(DialogMode::ExportCalendar)) {
                self.calendar_export_filter = None;
            }
        }
    }

    fn toasts_ui(&mut self, ctx: &Context) {
        if self.toasts.is_empty() {
            return;
        }
        let tr = self.tr();
        let mut dismiss: Option<usize> = None;
        egui::Area::new(Id::unique("toasts-area"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-22.0, -22.0))
            .order(Order::Foreground)
            .show(ctx, |ui| {
                let max_toast = (ctx.content_rect().width() - 36.0).clamp(240.0, 440.0);
                ui.set_max_width(max_toast);
                for (index, toast) in self.toasts.iter().enumerate() {
                    let color = toast.kind.color();
                    let glyph = toast.kind.glyph();
                    egui::Frame::new()
                        .fill(theme::p().surface_2)
                        .corner_radius(theme::rounded(12))
                        .inner_margin(Margin::symmetric(14, 12))
                        .stroke(Stroke::new(1.0, theme::alpha(color, 130)))
                        .shadow(Shadow {
                            offset: [0, 8],
                            blur: 26,
                            spread: 0,
                            color: theme::p().toast_shadow,
                        })
                        .show(ui, |ui| {
                            let content_width = (max_toast - 28.0).max(180.0);
                            let icon_size = 18.0;
                            let close_size = 24.0;
                            let gap = 10.0;
                            let text_width =
                                (content_width - icon_size - close_size - gap * 2.0).max(80.0);
                            let text_color = theme::p().text;
                            let painter = ui.painter().clone();
                            let text_galley = painter.layout(
                                toast.message.clone(),
                                theme::medium(13.0),
                                text_color,
                                text_width,
                            );
                            let text_size = text_galley.size();
                            let row_height = text_size.y.max(close_size).max(icon_size);
                            let (row_rect, _) = ui.allocate_exact_size(
                                vec2(content_width, row_height),
                                Sense::hover(),
                            );

                            // Ícone centralizado verticalmente na linha inteira.
                            let icon_rect = Rect::from_center_size(
                                pos2(row_rect.left() + icon_size / 2.0, row_rect.center().y),
                                Vec2::splat(icon_size),
                            );
                            let icon_galley = painter.layout_no_wrap(
                                glyph.to_string(),
                                theme::semibold(15.0),
                                color,
                            );
                            painter.galley(
                                pos2(
                                    icon_rect.center().x - icon_galley.size().x / 2.0,
                                    icon_rect.center().y - icon_galley.size().y / 2.0,
                                ),
                                icon_galley,
                                color,
                            );

                            // Texto com largura medida, centralizado verticalmente.
                            let text_pos = pos2(
                                icon_rect.right() + gap,
                                row_rect.center().y - text_size.y / 2.0,
                            );
                            painter.galley(text_pos, text_galley, text_color);

                            // Botão fechar centralizado verticalmente à direita.
                            let close_rect = Rect::from_center_size(
                                pos2(row_rect.right() - close_size / 2.0, row_rect.center().y),
                                Vec2::splat(close_size),
                            );
                            let close_response = ui
                                .scope_builder(
                                    egui::UiBuilder::new()
                                        .id_salt(("toast-close", index))
                                        .max_rect(close_rect)
                                        .layout(Layout::centered_and_justified(
                                            egui::Direction::TopDown,
                                        )),
                                    |ui| {
                                        widgets::icon_button(ui, "×", ButtonKind::Ghost, close_size)
                                    },
                                )
                                .inner
                                .on_hover_text(tr.close);
                            if close_response.clicked() {
                                dismiss = Some(index);
                            }
                        });
                    ui.add_space(8.0);
                }
            });
        if let Some(index) = dismiss {
            if index < self.toasts.len() {
                self.toasts.remove(index);
            }
        }
    }
}

fn picker_year_label(ui: &mut Ui, year: i32, transition: Option<(i32, i32, f32)>) {
    let width = ui.available_width().max(60.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    let painter = ui.painter().clone();
    let font = theme::semibold(15.0);
    let fg = theme::p().text;
    if let Some((old_year, direction, eased)) = transition {
        let clip = painter.with_clip_rect(rect.shrink2(vec2(0.0, 1.0)));
        let dir = direction as f32;
        let slide = 12.0 * (1.0 - eased);
        let old_color = theme::alpha(fg, ((1.0 - eased).clamp(0.0, 1.0) * 190.0) as u8);
        let new_color = theme::alpha(fg, (eased.clamp(0.0, 1.0) * 255.0) as u8);
        let old_galley = painter.layout_no_wrap(old_year.to_string(), font.clone(), old_color);
        let new_galley = painter.layout_no_wrap(year.to_string(), font, new_color);
        let base_y = rect.center().y - new_galley.size().y / 2.0;
        clip.galley(
            pos2(
                rect.center().x - new_galley.size().x / 2.0,
                base_y + dir * slide,
            ),
            new_galley,
            new_color,
        );
        clip.galley(
            pos2(
                rect.center().x - old_galley.size().x / 2.0,
                base_y - dir * slide,
            ),
            old_galley,
            old_color,
        );
    } else {
        let galley = painter.layout_no_wrap(year.to_string(), font, fg);
        painter.galley(
            pos2(
                rect.center().x - galley.size().x / 2.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            fg,
        );
    }
}

fn month_year_button(
    ui: &mut Ui,
    month: &str,
    year: i32,
    transition: Option<(i32, i32, f32)>,
) -> egui::Response {
    let height: f32 = 34.0;
    let font = theme::medium(14.0);
    let fg = theme::p().text;
    let month_galley = ui
        .painter()
        .layout_no_wrap(month.to_string(), font.clone(), fg);
    let year_galley = ui
        .painter()
        .layout_no_wrap(year.to_string(), font.clone(), fg);
    let space_w = ui
        .painter()
        .layout_no_wrap(" ".to_string(), font.clone(), fg)
        .size()
        .x;
    let month_w = month_galley.size().x;
    let year_w = year_galley.size().x;
    let content_w = month_w + space_w + year_w;
    let pad_x = (height * 0.44).max(12.0);
    let width = content_w + pad_x * 2.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());

    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();
    let mut bg = theme::blend(theme::p().surface_2, theme::p().surface_3, hover_t);
    if pressed {
        bg = theme::p().secondary_pressed;
    }
    let radius = theme::rounded((height * 0.3).clamp(6.0, 13.0) as u8);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, bg);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, theme::p().border),
        egui::StrokeKind::Inside,
    );
    let highlight = theme::alpha(theme::WHITE, (10.0 + 14.0 * hover_t) as u8);
    painter.line_segment(
        [
            pos2(rect.left() + radius.nw as f32, rect.top() + 1.0),
            pos2(rect.right() - radius.nw as f32, rect.top() + 1.0),
        ],
        Stroke::new(1.0, highlight),
    );

    let start_x = rect.center().x - content_w / 2.0;
    painter.galley(
        pos2(start_x, rect.center().y - month_galley.size().y / 2.0),
        month_galley,
        fg,
    );
    let year_left = start_x + month_w + space_w;
    if let Some((old_year, direction, eased)) = transition {
        let year_clip = Rect::from_min_max(
            pos2(year_left, rect.top() + 2.0),
            pos2(year_left + year_w, rect.bottom() - 2.0),
        );
        let clipped = painter.with_clip_rect(year_clip);
        let dir = direction as f32;
        let slide = 14.0 * (1.0 - eased);
        let old_color = theme::alpha(fg, ((1.0 - eased).clamp(0.0, 1.0) * 190.0) as u8);
        let new_color = theme::alpha(fg, (eased.clamp(0.0, 1.0) * 255.0) as u8);
        let old_galley = painter.layout_no_wrap(old_year.to_string(), font.clone(), old_color);
        let new_galley = painter.layout_no_wrap(year.to_string(), font.clone(), new_color);
        let base_y = rect.center().y - new_galley.size().y / 2.0;
        clipped.galley(pos2(year_left, base_y + dir * slide), new_galley, new_color);
        clipped.galley(pos2(year_left, base_y - dir * slide), old_galley, old_color);
    } else {
        painter.galley(
            pos2(year_left, rect.center().y - year_galley.size().y / 2.0),
            year_galley,
            fg,
        );
    }

    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let owned = format!("{month} {year}");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, owned.clone()));
    response
}

fn history_image_key(id: Uuid) -> String {
    format!("history-{id}")
}

fn window_icon_data(pending: usize) -> Option<Arc<egui::IconData>> {
    let (rgba, width, height) = tray::render_icon_rgba(ICON_PNG, 64, pending)?;
    Some(Arc::new(egui::IconData {
        rgba,
        width,
        height,
    }))
}

fn free_game_kind_label(tr: &Tr, game: &FreeGame) -> &'static str {
    if game.key_giveaway {
        tr.free_games_kind_key
    } else {
        match game.kind {
            FreeGameKind::Game => tr.free_games_kind_game,
            FreeGameKind::EarlyAccess => tr.free_games_kind_early_access,
        }
    }
}

fn free_game_card_ui(
    ui: &mut Ui,
    game: &FreeGame,
    tr: &Tr,
    upcoming: bool,
    cover: Option<&TextureHandle>,
    store_icon: Option<&TextureHandle>,
    date_format: DateFormat,
    time_format: TimeFormat,
    preview: &mut Option<ImagePreview>,
) -> bool {
    let mut open_clicked = false;
    let fill = if upcoming {
        theme::p().chip_selected_bg
    } else {
        theme::p().surface
    };
    let stroke = if upcoming {
        Stroke::new(1.5, theme::p().border_strong)
    } else {
        Stroke::new(1.0, theme::p().border)
    };
    let compact = ui.available_width() < 560.0;
    egui::Frame::new()
        .fill(fill)
        .corner_radius(theme::rounded(14))
        .inner_margin(Margin::symmetric(
            if compact { 12 } else { 16 },
            if compact { 12 } else { 14 },
        ))
        .stroke(stroke)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let kind_label = free_game_kind_label(tr, game);
            let badges = |ui: &mut Ui| {
                widgets::chip_icon(
                    ui,
                    store_icon,
                    "🎮",
                    &game.store,
                    theme::p().muted,
                    theme::p().surface_2,
                    Some(theme::p().border),
                );
                widgets::chip(
                    ui,
                    tr.free_games_free_label,
                    theme::WHITE,
                    theme::free_tag_bg(),
                    None,
                );
                if game.key_giveaway {
                    widgets::chip(
                        ui,
                        &format!("🎯  {kind_label}"),
                        theme::key_giveaway_fg(),
                        theme::key_giveaway_soft(),
                        Some(theme::key_giveaway_stroke()),
                    );
                } else if game.kind == FreeGameKind::EarlyAccess {
                    widgets::chip(
                        ui,
                        &format!("✨  {kind_label}"),
                        theme::p().accent_hover,
                        theme::accent_soft(),
                        Some(theme::alpha(theme::p().accent, 80)),
                    );
                }
            };
            let details = |ui: &mut Ui| {
                ui.add_space(5.0);
                widgets::selectable_label(
                    ui,
                    Label::new(
                        RichText::new(&game.title)
                            .font(theme::semibold(16.0))
                            .color(theme::p().text),
                    )
                    .wrap(),
                );
                if !game.description.is_empty() {
                    ui.add_space(2.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(truncate_chars(&game.description, 220))
                                .font(theme::regular(12.5))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    if let Some(worth) = &game.worth {
                        widgets::chip(
                            ui,
                            &format!("💰  {worth}"),
                            theme::p().muted,
                            theme::p().surface_2,
                            Some(theme::p().border),
                        );
                    }
                    if let Some(start) = game.starts_at.filter(|_| upcoming) {
                        widgets::chip(
                            ui,
                            &format!(
                                "📌  {} {}",
                                tr.free_games_starts_label,
                                tr.format_local_full_with(start, date_format, time_format)
                            ),
                            theme::p().text_soft,
                            theme::p().surface_2,
                            Some(theme::p().border),
                        );
                    }
                    if let Some(end) = game.end_at {
                        widgets::chip(
                            ui,
                            &format!(
                                "📌  {} {}",
                                tr.free_games_ends_label,
                                tr.format_local_full_with(end, date_format, time_format)
                            ),
                            theme::p().text_soft,
                            theme::p().surface_2,
                            Some(theme::p().border),
                        );
                    } else if !upcoming {
                        widgets::chip(
                            ui,
                            &format!("📌  {}", tr.free_games_no_end),
                            theme::p().muted,
                            theme::p().surface_2,
                            Some(theme::p().border),
                        );
                    }
                });
            };
            if compact {
                let width = ui.available_width().max(80.0);
                let height = (width * 9.0 / 16.0).clamp(110.0, 180.0);
                let cover_response = free_game_cover_ui(ui, cover, Vec2::new(width, height), 10);
                if cover_response.clicked() {
                    if let Some(texture) = cover {
                        *preview = Some(ImagePreview {
                            texture: texture.clone(),
                            title: game.title.clone(),
                        });
                    }
                }
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    badges(ui);
                });
                details(ui);
                ui.add_space(8.0);
                if upcoming {
                    widgets::button_disabled(
                        ui,
                        &format!("⏳  {}", tr.free_games_coming_soon),
                        36.0,
                        12.5,
                    );
                } else if widgets::button_full(
                    ui,
                    &format!("🔗  {}", tr.free_games_open_offer),
                    ButtonKind::Primary,
                    36.0,
                )
                .clicked()
                {
                    open_clicked = true;
                }
            } else {
                ui.horizontal(|ui| {
                    let cover_response = free_game_cover_ui(
                        ui,
                        cover,
                        Vec2::new(GAME_CARD_IMAGE_W, GAME_CARD_IMAGE_H),
                        10,
                    );
                    if cover_response.clicked() {
                        if let Some(texture) = cover {
                            *preview = Some(ImagePreview {
                                texture: texture.clone(),
                                title: game.title.clone(),
                            });
                        }
                    }
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            badges(ui);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if upcoming {
                                    widgets::button_disabled(
                                        ui,
                                        &format!("⏳  {}", tr.free_games_coming_soon),
                                        34.0,
                                        12.5,
                                    );
                                } else if widgets::button_sized(
                                    ui,
                                    &format!("🔗  {}", tr.free_games_open_offer),
                                    ButtonKind::Primary,
                                    34.0,
                                    12.5,
                                )
                                .clicked()
                                {
                                    open_clicked = true;
                                }
                            });
                        });
                        details(ui);
                    });
                });
            }
        });
    open_clicked
}

fn setting_row(ui: &mut Ui, title: &str, description: &str, toggle: impl FnOnce(&mut Ui)) {
    setting_row_with_badge(ui, title, None, description, toggle);
}

fn setting_row_with_badge(
    ui: &mut Ui,
    title: &str,
    badge: Option<&str>,
    description: &str,
    toggle: impl FnOnce(&mut Ui),
) {
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle(ui);
                    ui.add_space(6.0);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                            widgets::selectable_label(
                                ui,
                                Label::new(
                                    RichText::new(title)
                                        .font(theme::semibold(13.5))
                                        .color(theme::p().text),
                                )
                                .wrap(),
                            );
                            if let Some(badge) = badge {
                                widgets::chip(
                                    ui,
                                    badge,
                                    theme::p().success_bright,
                                    theme::success_soft(),
                                    Some(theme::alpha(theme::p().success, 100)),
                                );
                            }
                        });
                        widgets::selectable_label(
                            ui,
                            Label::new(
                                RichText::new(description)
                                    .font(theme::regular(12.0))
                                    .color(theme::p().muted),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        });
}

/// Caixa de instruções dentro de um cartão de notificação remota.
fn tutorial_box(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(12, 10))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn tutorial_heading(ui: &mut Ui, text: &str) {
    widgets::selectable_label(
        ui,
        Label::new(
            RichText::new(text)
                .font(theme::semibold(12.5))
                .color(theme::p().text),
        )
        .wrap(),
    );
}

fn tutorial_step(ui: &mut Ui, number: usize, text: &str) {
    widgets::selectable_label(
        ui,
        Label::new(
            RichText::new(format!("{number}.  {text}"))
                .font(theme::regular(12.0))
                .color(theme::p().text_soft),
        )
        .wrap(),
    );
}

fn tutorial_code(ui: &mut Ui, code: &str) {
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(6))
        .inner_margin(Margin::symmetric(8, 6))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::selectable_label(
                ui,
                Label::new(
                    RichText::new(code)
                        .font(theme::code(11.5))
                        .color(theme::p().cyan),
                )
                .wrap(),
            );
        });
}

fn chat_id_formats_table(ui: &mut Ui, tr: &Tr) {
    let rows = [
        (tr.chat_id_private, tr.chat_id_private_format, "123456789"),
        (tr.chat_id_group, tr.chat_id_group_format, "-987654321"),
        (
            tr.chat_id_supergroup,
            tr.chat_id_supergroup_format,
            "-1001234567890",
        ),
    ];
    if ui.available_width() < 400.0 {
        for (index, (kind, format, example)) in rows.into_iter().enumerate() {
            if index > 0 {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
            }
            widgets::selectable_label(
                ui,
                Label::new(
                    RichText::new(kind)
                        .font(theme::semibold(11.5))
                        .color(theme::p().text_soft),
                )
                .wrap(),
            );
            widgets::selectable_label(
                ui,
                Label::new(
                    RichText::new(format)
                        .font(theme::regular(11.5))
                        .color(theme::p().muted),
                )
                .wrap(),
            );
            widgets::selectable_label(
                ui,
                Label::new(
                    RichText::new(example)
                        .font(theme::code(11.5))
                        .color(theme::p().cyan),
                )
                .wrap(),
            );
        }
        return;
    }
    egui::Grid::new("chat-id-formats")
        .num_columns(3)
        .spacing(vec2(16.0, 6.0))
        .show(ui, |ui| {
            for header in [tr.chat_id_type, tr.chat_id_format, tr.chat_id_example] {
                ui.label(
                    RichText::new(header)
                        .font(theme::semibold(11.5))
                        .color(theme::p().muted),
                );
            }
            ui.end_row();
            for (kind, format, example) in rows {
                ui.label(
                    RichText::new(kind)
                        .font(theme::regular(11.5))
                        .color(theme::p().text_soft),
                );
                ui.label(
                    RichText::new(format)
                        .font(theme::regular(11.5))
                        .color(theme::p().text_soft),
                );
                ui.label(
                    RichText::new(example)
                        .font(theme::code(11.5))
                        .color(theme::p().cyan),
                );
                ui.end_row();
            }
        });
}

fn telegram_tutorial(ui: &mut Ui, tr: &Tr) {
    tutorial_box(ui, |ui| {
        tutorial_heading(ui, tr.telegram_help_create_title);
        ui.add_space(2.0);
        tutorial_step(ui, 1, tr.telegram_help_step_1);
        tutorial_step(ui, 2, tr.telegram_help_step_2);
        tutorial_step(ui, 3, tr.telegram_help_step_3);
        tutorial_step(ui, 4, tr.telegram_help_step_4);

        ui.add_space(10.0);
        tutorial_heading(ui, tr.telegram_help_chat_title);
        ui.add_space(2.0);
        tutorial_step(ui, 1, tr.telegram_help_chat_step_1);
        tutorial_step(ui, 2, tr.telegram_help_chat_step_2);
        ui.add_space(4.0);
        tutorial_code(ui, tr.telegram_get_updates_url);
        ui.add_space(4.0);
        tutorial_step(ui, 3, tr.telegram_help_chat_step_3);

        ui.add_space(10.0);
        tutorial_heading(ui, tr.telegram_chat_formats_title);
        ui.add_space(2.0);
        chat_id_formats_table(ui, tr);
    });
}

fn discord_tutorial(ui: &mut Ui, tr: &Tr) {
    tutorial_box(ui, |ui| {
        tutorial_heading(ui, tr.discord_help_title);
        ui.add_space(2.0);
        tutorial_step(ui, 1, tr.discord_help_step_1);
        tutorial_step(ui, 2, tr.discord_help_step_2);
        tutorial_step(ui, 3, tr.discord_help_step_3);
    });
}

/// Cartão de configuração de um canal remoto (Telegram ou Discord).
/// Devolve `true` quando o botão de enviar teste foi clicado.
#[allow(clippy::too_many_arguments)]
fn remote_card(
    ui: &mut Ui,
    tr: &Tr,
    icon: Option<&TextureHandle>,
    title: &str,
    description: &str,
    enabled: &mut bool,
    testing: bool,
    status: Option<&Result<(), String>>,
    tutorial_open: &mut bool,
    fields: impl FnOnce(&mut Ui),
    tutorial: impl FnOnce(&mut Ui),
) -> bool {
    let mut clicked = false;
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    widgets::toggle(ui, enabled, title).on_hover_text(tr.enabled_label);
                    ui.add_space(8.0);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.horizontal(|ui| {
                            if let Some(texture) = icon {
                                draw_icon(ui, texture, 38.0);
                                ui.add_space(4.0);
                            }
                            ui.vertical(|ui| {
                                widgets::selectable_label(
                                    ui,
                                    Label::new(
                                        RichText::new(title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    )
                                    .wrap(),
                                );
                                widgets::selectable_label(
                                    ui,
                                    Label::new(
                                        RichText::new(description)
                                            .font(theme::regular(12.0))
                                            .color(theme::p().muted),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                    });
                });
            });
            ui.add_space(8.0);
            fields(ui);
            ui.add_space(8.0);
            let help_label = if *tutorial_open {
                tr.tutorial_hide
            } else {
                tr.tutorial_show
            };
            if widgets::button_sized(ui, help_label, ButtonKind::Ghost, 30.0, 12.0).clicked() {
                *tutorial_open = !*tutorial_open;
            }
            if *tutorial_open {
                ui.add_space(2.0);
                tutorial(ui);
            }
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                let label = if testing { tr.sending } else { tr.send_test };
                if widgets::button_sized(ui, label, ButtonKind::Secondary, 34.0, 12.5).clicked()
                    && !testing
                {
                    clicked = true;
                }
                if !testing {
                    if let Some(result) = status {
                        let (text, color) = match result {
                            Ok(()) => (tr.status_ok.to_string(), theme::p().success),
                            Err(err) => (tr.status_failed(err), theme::p().danger),
                        };
                        widgets::selectable_label(
                            ui,
                            Label::new(RichText::new(text).font(theme::regular(12.0)).color(color))
                                .wrap(),
                        );
                    }
                }
            });
        });
    clicked
}

// ---------------------------------------------------------------------------
// Funções auxiliares
// ---------------------------------------------------------------------------

/// Cartão informativo de um canal sem suporte (WhatsApp, Signal).
fn unsupported_card(ui: &mut Ui, title: &str, body: &str, icon: Option<&TextureHandle>) {
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(texture) = icon {
                    draw_icon(ui, texture, 34.0);
                    ui.add_space(2.0);
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .font(theme::semibold(13.0))
                            .color(theme::p().text),
                    );
                    ui.add_space(2.0);
                    widgets::selectable_label(
                        ui,
                        Label::new(
                            RichText::new(body)
                                .font(theme::regular(12.0))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                });
            });
        });
}

/// Botão compacto com o ícone de um canal remoto e um ponto de status:
/// verde quando as notificações remotas do canal estão ativas, neutro quando
/// inativas. Clicar abre as configurações de notificações remotas.
fn remote_status_button(
    ui: &mut Ui,
    icon: Option<&TextureHandle>,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let painter = ui.painter().clone();
    let palette = theme::p();
    let radius = theme::rounded(9);
    painter.rect_filled(
        rect,
        radius,
        theme::blend(palette.surface_2, palette.surface_3, hover_t),
    );
    let border = if active {
        theme::alpha(palette.success, 130)
    } else {
        palette.border
    };
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(21.0));
    if let Some(texture) = icon {
        let tint = if active {
            Color32::WHITE
        } else {
            Color32::from_rgb(130, 130, 138)
        };
        painter.image(
            texture.id(),
            icon_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            tint,
        );
    } else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "•",
            theme::bold(18.0),
            if active {
                palette.success
            } else {
                palette.muted
            },
        );
    }
    let dot = pos2(rect.right() - 7.0, rect.bottom() - 7.0);
    painter.circle_filled(dot, 5.0, palette.surface_2);
    painter.circle_filled(
        dot,
        3.4,
        if active {
            palette.success
        } else {
            palette.faint
        },
    );
    let owned = tooltip.to_string();
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, owned.clone()));
    response
}

/// Desenha um ícone quadrado (com cantos arredondados) a partir de uma textura.
fn draw_icon(ui: &mut Ui, texture: &TextureHandle, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().image(
        texture.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    response
}

/// Miniatura de um registro de notificação (capa do jogo, imagem do evento ou
/// um cartão ilustrado com o ícone da categoria).
fn notification_thumb_ui(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    glyph: &str,
    fg: Color32,
    bg: Color32,
    size: Vec2,
) -> egui::Response {
    if let Some(texture) = texture {
        let tex_size = texture.resolution_vec2();
        let uv = if tex_size.x > 0.0 && tex_size.y > 0.0 {
            let scale = (size.x / tex_size.x).max(size.y / tex_size.y);
            let uv_w = (size.x / (tex_size.x * scale)).min(1.0);
            let uv_h = (size.y / (tex_size.y * scale)).min(1.0);
            let half_w = uv_w * 0.5;
            let half_h = uv_h * 0.5;
            Rect::from_min_max(
                pos2(0.5 - half_w, 0.5 - half_h),
                pos2(0.5 + half_w, 0.5 + half_h),
            )
        } else {
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
        };
        let response = ui.add(
            egui::Image::from_texture((texture.id(), size))
                .fit_to_exact_size(size)
                .maintain_aspect_ratio(false)
                .uv(uv)
                .sense(Sense::click())
                .corner_radius(theme::rounded(10))
                .bg_fill(theme::p().surface_2),
        );
        ui.painter().rect_stroke(
            response.rect,
            theme::rounded(10),
            Stroke::new(1.0, theme::p().border),
            egui::StrokeKind::Inside,
        );
        response.on_hover_cursor(egui::CursorIcon::ZoomIn)
    } else {
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, theme::rounded(10), bg);
        let ring = (size.y * 0.30).min(34.0);
        painter.circle_stroke(rect.center(), ring, Stroke::new(1.0, theme::alpha(fg, 60)));
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            theme::bold((size.y * 0.38).max(18.0)),
            fg,
        );
        painter.rect_stroke(
            rect,
            theme::rounded(10),
            Stroke::new(1.0, theme::alpha(fg, 80)),
            egui::StrokeKind::Inside,
        );
        response
    }
}

/// Desenha uma capa de jogo com corte "cover" e cantos arredondados.
/// Sem textura, mostra um espaço reservado com o ícone de controle.
fn free_game_cover_ui(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    size: Vec2,
    radius: u8,
) -> egui::Response {
    if let Some(texture) = texture {
        let tex_size = texture.resolution_vec2();
        let uv = if tex_size.x > 0.0 && tex_size.y > 0.0 {
            let scale = (size.x / tex_size.x).max(size.y / tex_size.y);
            let uv_w = (size.x / (tex_size.x * scale)).min(1.0);
            let uv_h = (size.y / (tex_size.y * scale)).min(1.0);
            let half_w = uv_w * 0.5;
            let half_h = uv_h * 0.5;
            Rect::from_min_max(
                pos2(0.5 - half_w, 0.5 - half_h),
                pos2(0.5 + half_w, 0.5 + half_h),
            )
        } else {
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
        };
        let response = ui.add(
            egui::Image::from_texture((texture.id(), size))
                .fit_to_exact_size(size)
                .maintain_aspect_ratio(false)
                .uv(uv)
                .sense(Sense::click())
                .corner_radius(theme::rounded(radius))
                .bg_fill(theme::p().surface_2),
        );
        ui.painter().rect_stroke(
            response.rect,
            theme::rounded(radius),
            Stroke::new(1.0, theme::p().border),
            egui::StrokeKind::Inside,
        );
        response.on_hover_cursor(egui::CursorIcon::ZoomIn)
    } else {
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, theme::rounded(radius), theme::p().surface_2);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "🎮",
            theme::bold((size.y * 0.30).max(16.0)),
            theme::p().faint,
        );
        painter.rect_stroke(
            rect,
            theme::rounded(radius),
            Stroke::new(1.0, theme::p().border),
            egui::StrokeKind::Inside,
        );
        response
    }
}

/// Desenha uma imagem preenchendo o retângulo (corte proporcional "cover").
fn draw_cover_image(ui: &mut Ui, texture: &TextureHandle, size: Vec2) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let tex_size = texture.resolution_vec2();
    let uv = if tex_size.x > 0.0 && tex_size.y > 0.0 {
        let scale = (size.x / tex_size.x).max(size.y / tex_size.y);
        let uv_w = (size.x / (tex_size.x * scale)).min(1.0);
        let uv_h = (size.y / (tex_size.y * scale)).min(1.0);
        let half_w = uv_w * 0.5;
        let half_h = uv_h * 0.5;
        Rect::from_min_max(
            pos2(0.5 - half_w, 0.5 - half_h),
            pos2(0.5 + half_w, 0.5 + half_h),
        )
    } else {
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
    };
    let painter = ui.painter().clone();
    painter.image(texture.id(), rect, uv, Color32::WHITE);
    painter.rect_stroke(
        rect,
        theme::rounded(10),
        Stroke::new(1.0, theme::p().border),
        egui::StrokeKind::Inside,
    );
    response.on_hover_cursor(egui::CursorIcon::ZoomIn)
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        text.to_string()
    } else if max_chars <= 1 {
        "…".to_string()
    } else {
        let mut out: String = text.chars().take(max_chars - 1).collect();
        out.push('…');
        out
    }
}

fn load_texture_from_bytes(ctx: &Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    Some(ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR))
}

fn load_icon_texture(ctx: &Context) -> Option<TextureHandle> {
    load_texture_from_bytes(ctx, "memori-logo", LOGO_PNG)
}

fn normalize_link(raw: &str, tr: &Tr) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.chars().any(|c| c.is_whitespace()) {
        return Err(tr.error_link_spaces.to_string());
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("https://{trimmed}"))
    }
}

fn link_url(link: &str) -> String {
    let trimmed = link.trim();
    let lower = trimmed.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    }
}

fn display_file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| path.to_string())
}

fn display_link(link: &str) -> String {
    let mut text = link.trim();
    for prefix in ["https://", "http://", "mailto:"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest;
            break;
        }
    }
    let text = text.trim_end_matches('/');
    if text.chars().count() > 42 {
        let cut: String = text.chars().take(39).collect();
        format!("{cut}...")
    } else {
        text.to_string()
    }
}

fn matches_search(reminder: &Reminder, query: &str) -> bool {
    reminder.title.to_lowercase().contains(query)
        || reminder.notes.to_lowercase().contains(query)
        || reminder.link.to_lowercase().contains(query)
}

fn capitalize_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut result: String = first.to_uppercase().collect();
            result.push_str(chars.as_str());
            result
        }
        None => String::new(),
    }
}

#[cfg(target_os = "android")]
fn android_temp_path(name: &str) -> PathBuf {
    let dir = storage::cache_dir().join("memori-save");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(name)
}

fn open_external(url: &str) -> Result<(), String> {
    #[cfg(not(target_os = "android"))]
    {
        open::that(url).map_err(|err| err.to_string())
    }
    #[cfg(target_os = "android")]
    {
        crate::android::open_url(url);
        Ok(())
    }
}

fn is_mobile_ui(ctx: &Context) -> bool {
    let rect = ctx.content_rect();
    rect.width() < 760.0 || (rect.width() < 980.0 && rect.height() < 520.0)
}

/// Layout compacto para telas estreitas e também para telas baixas (ex.:
/// celular em paisagem ou com o teclado aberto).
fn is_compact_ui(ctx: &Context) -> bool {
    is_mobile_ui(ctx) || ctx.content_rect().height() < 560.0
}

#[cfg(not(target_os = "android"))]
fn file_dialog_labels(tr: &Tr) -> FileDialogLabels {
    FileDialogLabels {
        title_select_directory: tr.fd_title_select_directory.to_string(),
        title_select_file: tr.fd_title_select_file.to_string(),
        title_select_multiple: tr.fd_title_select_multiple.to_string(),
        title_save_file: tr.fd_title_save_file.to_string(),
        cancel: tr.fd_cancel.to_string(),
        overwrite: tr.fd_overwrite.to_string(),
        reload: tr.fd_reload.to_string(),
        working_directory: tr.fd_working_directory.to_string(),
        select_all: tr.fd_select_all.to_string(),
        show_hidden: tr.fd_show_hidden.to_string(),
        show_system_files: tr.fd_show_system_files.to_string(),
        heading_pinned: tr.fd_heading_pinned.to_string(),
        heading_places: tr.fd_heading_places.to_string(),
        heading_devices: tr.fd_heading_devices.to_string(),
        heading_removable_devices: tr.fd_heading_removable_devices.to_string(),
        home_dir: tr.fd_home_dir.to_string(),
        desktop_dir: tr.fd_desktop_dir.to_string(),
        documents_dir: tr.fd_documents_dir.to_string(),
        downloads_dir: tr.fd_downloads_dir.to_string(),
        audio_dir: tr.fd_audio_dir.to_string(),
        pictures_dir: tr.fd_pictures_dir.to_string(),
        videos_dir: tr.fd_videos_dir.to_string(),
        pin_folder: tr.fd_pin_folder.to_string(),
        unpin_folder: tr.fd_unpin_folder.to_string(),
        rename_pinned_folder: tr.fd_rename_pinned_folder.to_string(),
        selected_directory: tr.fd_selected_directory.to_string(),
        selected_file: tr.fd_selected_file.to_string(),
        selected_items: tr.fd_selected_items.to_string(),
        file_name: tr.fd_file_name.to_string(),
        file_filter_all_files: tr.fd_file_filter_all_files.to_string(),
        save_extension_any: tr.fd_save_extension_any.to_string(),
        open_button: tr.fd_open_button.to_string(),
        save_button: tr.fd_save_button.to_string(),
        cancel_button: tr.fd_cancel_button.to_string(),
        overwrite_file_modal_text: tr.fd_overwrite_file_modal_text.to_string(),
        err_empty_folder_name: tr.fd_err_empty_folder_name.to_string(),
        err_empty_file_name: tr.fd_err_empty_file_name.to_string(),
        err_directory_exists: tr.fd_err_directory_exists.to_string(),
        err_file_exists: tr.fd_err_file_exists.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(title: &str, calendar: Option<&str>, source: Option<&str>) -> CalendarEvent {
        let mut event = CalendarEvent::new_annual(title, "", 1, 1, 9, 0, None, None, Utc::now());
        event.calendar = calendar.map(str::to_string);
        event.source = source.map(str::to_string);
        event
    }

    #[test]
    fn calendar_export_groups_and_filters_events() {
        let tr = Language::En.tr();
        let events = vec![
            event("A", Some("Trabalho"), None),
            event("B", Some("trabalho"), None),
            event("C", Some("Família"), None),
            event("D", None, Some("chinese")),
            event("E", None, None),
        ];

        let (groups, untagged) = calendar_export_groups(&events, &tr);
        assert_eq!(
            groups,
            vec![
                ("Chinese Holidays".to_string(), 1),
                ("Família".to_string(), 1),
                ("Trabalho".to_string(), 2),
            ]
        );
        assert_eq!(untagged, 1);

        let all = filter_calendar_events(&events, &CalendarExportFilter::All, &tr);
        assert_eq!(all.len(), 5);
        let work = filter_calendar_events(
            &events,
            &CalendarExportFilter::Label("Trabalho".into()),
            &tr,
        );
        assert_eq!(
            work.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(),
            vec!["A", "B"]
        );
        let chinese = filter_calendar_events(
            &events,
            &CalendarExportFilter::Label("Chinese Holidays".into()),
            &tr,
        );
        assert_eq!(
            chinese.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(),
            vec!["D"]
        );
        let untagged_events = filter_calendar_events(&events, &CalendarExportFilter::Untagged, &tr);
        assert_eq!(
            untagged_events
                .iter()
                .map(|e| e.title.as_str())
                .collect::<Vec<_>>(),
            vec!["E"]
        );
    }

    #[test]
    fn calendar_tag_suggestions_filter_by_typed_name() {
        let tags = vec![
            "Chinese Holidays".to_string(),
            "Família".to_string(),
            "Trabalho".to_string(),
        ];
        assert_eq!(
            matching_calendar_tags(&tags, "  "),
            vec!["Chinese Holidays", "Família", "Trabalho"]
        );
        assert_eq!(
            matching_calendar_tags(&tags, "holi"),
            vec!["Chinese Holidays"]
        );
        assert_eq!(matching_calendar_tags(&tags, "TRAB"), vec!["Trabalho"]);
        assert_eq!(matching_calendar_tags(&tags, "fam"), vec!["Família"]);
        assert!(matching_calendar_tags(&tags, "missing").is_empty());
    }

    #[test]
    fn calendar_export_slugifies_names() {
        assert_eq!(
            slugify_calendar_name("Trabalho & Estudos"),
            "trabalho-estudos"
        );
        assert_eq!(slugify_calendar_name("Família"), "família");
        assert_eq!(slugify_calendar_name("  !!!  "), "calendar");
        assert_eq!(slugify_calendar_name("中文"), "中文");
        assert_eq!(slugify_calendar_name(&"a".repeat(50)).len(), 32);
    }
}
