// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - modelo de dados dos lembretes recorrentes.

use chrono::{DateTime, Datelike, Duration, Local, Months, NaiveDate, Timelike, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::chinese;
use crate::hijri;
use crate::i18n::{Language, Tr};
use crate::theme::ThemeMode;

/// Unidade de recorrência de um lembrete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntervalUnit {
    Seconds,
    Minutes,
    Hours,
    Days,
    Weeks,
    Months,
    Years,
}

impl IntervalUnit {
    pub const ALL: [IntervalUnit; 7] = [
        IntervalUnit::Seconds,
        IntervalUnit::Minutes,
        IntervalUnit::Hours,
        IntervalUnit::Days,
        IntervalUnit::Weeks,
        IntervalUnit::Months,
        IntervalUnit::Years,
    ];

    /// Soma `amount` unidades a `base`, respeitando o calendário
    /// (ex.: 31/01 + 1 mês = 28/02 em anos não bissextos).
    pub fn add_to(self, base: DateTime<Utc>, amount: u32) -> DateTime<Utc> {
        let amount = amount.max(1);
        match self {
            IntervalUnit::Seconds => base + Duration::seconds(i64::from(amount)),
            IntervalUnit::Minutes => base + Duration::minutes(i64::from(amount)),
            IntervalUnit::Hours => base + Duration::hours(i64::from(amount)),
            IntervalUnit::Days => base + Duration::days(i64::from(amount)),
            IntervalUnit::Weeks => base + Duration::days(i64::from(amount) * 7),
            IntervalUnit::Months => base
                .checked_add_months(Months::new(amount))
                .unwrap_or(base + Duration::days(i64::from(amount) * 30)),
            IntervalUnit::Years => base
                .checked_add_months(Months::new(amount.saturating_mul(12)))
                .unwrap_or(base + Duration::days(i64::from(amount) * 365)),
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_created_at() -> DateTime<Utc> {
    Utc::now()
}

/// Um lembrete recorrente.
///
/// O ciclo atual começa em `anchor` (a última vez que o usuário deu "check",
/// ou o momento da criação) e vence em `anchor + interval`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reminder {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub notes: String,
    /// Link opcional (ex.: página de login do e-mail).
    #[serde(default)]
    pub link: String,
    pub interval_value: u32,
    pub interval_unit: IntervalUnit,
    /// Início do ciclo atual (última conferência ou criação).
    pub anchor: DateTime<Utc>,
    #[serde(default = "default_true")]
    pub active: bool,
    /// A cada quantos minutos repetir o aviso depois que vencer (0 = não repetir).
    #[serde(default)]
    pub repeat_every_minutes: u32,
    /// Quantas vezes o aviso é repetido além do primeiro.
    #[serde(default)]
    pub repeat_max: u32,
    /// Aviso único: dispara uma vez e é concluído ao ser marcado como feito.
    #[serde(default)]
    pub one_time: bool,
    /// Quantos avisos já foram disparados no ciclo atual.
    #[serde(default)]
    pub notified: u32,
    /// Próximo aviso repetido agendado (se houver).
    #[serde(default)]
    pub next_notification_at: Option<DateTime<Utc>>,
    #[serde(default = "default_created_at")]
    pub created_at: DateTime<Utc>,
}

impl Reminder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        title: impl Into<String>,
        notes: impl Into<String>,
        link: impl Into<String>,
        interval_value: u32,
        interval_unit: IntervalUnit,
        repeat_every_minutes: u32,
        repeat_max: u32,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            notes: notes.into().trim().to_string(),
            link: link.into().trim().to_string(),
            interval_value: interval_value.max(1),
            interval_unit,
            anchor: now,
            active: true,
            repeat_every_minutes,
            repeat_max,
            one_time: false,
            notified: 0,
            next_notification_at: None,
            created_at: now,
        }
    }

    pub fn with_one_time(mut self, one_time: bool) -> Self {
        self.one_time = one_time;
        if one_time {
            self.repeat_every_minutes = 0;
            self.repeat_max = 0;
        }
        self
    }

    /// Aviso único já concluído pelo botão "Conferido".
    pub fn is_completed(&self) -> bool {
        self.one_time && !self.active && self.notified > 0
    }

    /// Próxima data em que o lembrete vence.
    pub fn next_due(&self) -> DateTime<Utc> {
        self.interval_unit.add_to(self.anchor, self.interval_value)
    }

    /// Duração total do ciclo atual, em segundos (mínimo 1).
    pub fn cycle_seconds(&self) -> f64 {
        (self.next_due() - self.anchor).num_seconds().max(1) as f64
    }

    /// Fração do ciclo já percorrida (0.0 a 1.0). Vencido = 1.0.
    pub fn progress(&self, now: DateTime<Utc>) -> f32 {
        if self.is_completed() {
            return 1.0;
        }
        if !self.active {
            return 0.0;
        }
        let elapsed = (now - self.anchor).num_seconds() as f64;
        (elapsed / self.cycle_seconds()).clamp(0.0, 1.0) as f32
    }

    /// Está ativo e já passou (ou chegou) da data de vencimento?
    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        self.active && now >= self.next_due()
    }

    /// "a cada 6 meses" / "every 6 months"
    pub fn interval_phrase(&self, tr: &Tr) -> String {
        tr.interval_phrase(self.interval_value, self.interval_unit)
    }

    /// Total de avisos por ciclo (o primeiro + as repetições).
    pub fn notifications_per_cycle(&self) -> u32 {
        if self.one_time {
            1
        } else if self.repeat_every_minutes > 0 {
            1 + self.repeat_max
        } else {
            1
        }
    }

    /// Resumo curto do plano de avisos, para exibição.
    pub fn repeat_phrase(&self, tr: &Tr) -> Option<String> {
        if self.one_time || self.repeat_every_minutes == 0 || self.repeat_max == 0 {
            return None;
        }
        Some(tr.repeat_phrase(
            self.repeat_max,
            &tr.humanize_minutes(self.repeat_every_minutes),
        ))
    }

    /// Reinicia o ciclo: a contagem recomeça a partir de `now`.
    /// Em um lembrete único, marca o aviso como concluído.
    pub fn check(&mut self, now: DateTime<Utc>) {
        if self.one_time {
            self.complete();
            return;
        }
        self.anchor = now;
        self.notified = 0;
        self.next_notification_at = None;
    }

    fn complete(&mut self) {
        self.active = false;
        self.notified = self.notified.max(1);
        self.next_notification_at = None;
    }

    /// Descrição do tempo restante (ou atraso) em relação a `now`.
    pub fn countdown_label(&self, now: DateTime<Utc>, tr: &Tr) -> String {
        if self.is_completed() {
            return tr.status_completed.to_string();
        }
        if !self.active {
            return tr.status_paused.to_string();
        }
        let due = self.next_due();
        if now >= due {
            tr.countdown_due(&tr.humanize_span(due, now))
        } else {
            tr.countdown_in(&tr.humanize_span(now, due))
        }
    }

    /// Rótulo curto para o "pill" de status.
    pub fn status_label(&self, now: DateTime<Utc>, tr: &Tr) -> String {
        if self.is_completed() {
            return tr.status_completed.to_string();
        }
        if !self.active {
            return tr.status_paused.to_string();
        }
        let due = self.next_due();
        if now >= due {
            return tr.status_due.to_string();
        }
        let remaining = due - now;
        let days = remaining.num_days();
        if days >= 60 {
            tr.status_in_compact(&tr.compact_span(now, due))
        } else if days >= 1 {
            tr.status_in_days(days)
        } else {
            let hours = remaining.num_hours();
            if hours >= 1 {
                tr.status_in_hours(hours)
            } else if remaining.num_minutes() >= 1 {
                tr.status_soon.to_string()
            } else {
                let seconds = remaining.num_seconds();
                if seconds >= 1 {
                    tr.status_in_seconds(seconds)
                } else {
                    tr.status_soon.to_string()
                }
            }
        }
    }

    /// Verifica se é hora de disparar um aviso. Se for, atualiza o estado
    /// interno e devolve quantos avisos já foram disparados no ciclo (incluindo este).
    pub fn take_due_notification(&mut self, now: DateTime<Utc>) -> Option<u32> {
        if !self.active || self.is_completed() {
            return None;
        }
        if now < self.next_due() {
            return None;
        }
        let should_fire = match self.next_notification_at {
            Some(at) => now >= at,
            None => self.notified == 0,
        };
        if !should_fire {
            return None;
        }

        let total = self.notifications_per_cycle();
        if self.notified >= total {
            self.next_notification_at = None;
            return None;
        }

        self.notified += 1;
        if self.notified < total {
            let every = self.repeat_every_minutes.max(1);
            self.next_notification_at = Some(now + Duration::minutes(i64::from(every)));
        } else {
            self.next_notification_at = None;
        }
        Some(self.notified)
    }
}

/// Regra de data de um evento anual do calendário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CalendarRule {
    /// Data fixa no ano (ex.: 25 de dezembro).
    Annual { month: u32, day: u32 },
    /// Data fixa no calendário juliano (ex.: 25 de dezembro juliano =
    /// 7 de janeiro no calendário gregoriano).
    JulianAnnual { month: u32, day: u32 },
    /// Data móvel calculada a partir do Domingo de Páscoa.
    Easter {
        #[serde(default)]
        offset_days: i32,
    },
    /// Data móvel calculada a partir da Páscoa ortodoxa (computus juliano
    /// convertido para o calendário gregoriano).
    OrthodoxEaster {
        #[serde(default)]
        offset_days: i32,
    },
    /// Data móvel: enésimo dia da semana do mês (ex.: segundo domingo de maio).
    /// `weekday`: 0 = segunda-feira ... 6 = domingo.
    /// `nth`: 1 a 5, ou -1 para o último dia da semana do mês.
    NthWeekday { month: u32, weekday: u32, nth: i32 },
    /// Data no calendário islâmico Hijri (Umm al-Qura): mês 1-12, dia 1-30.
    /// Como o ano Hijri é mais curto, a data gregoriana muda a cada ano e
    /// pode ocorrer duas vezes no mesmo ano gregoriano.
    Hijri { month: u32, day: u32 },
    /// Data no calendário lunar chinês: mês regular 1-12, dia 1-30.
    /// O dia 30 é ajustado ao último dia real do mês (29 ou 30), então
    /// `{ month: 12, day: 30 }` representa a véspera do Ano Novo Chinês.
    ChineseLunar { month: u32, day: u32 },
    /// Termo solar Qingming (4 ou 5 de abril), usado no calendário chinês.
    Qingming,
}

impl Default for CalendarRule {
    fn default() -> Self {
        Self::Annual { month: 1, day: 1 }
    }
}

impl CalendarRule {
    /// A data varia de um ano para o outro?
    pub fn is_movable(self) -> bool {
        !matches!(self, Self::Annual { .. } | Self::JulianAnnual { .. })
    }

    /// Próxima ocorrência de uma data Hijri a partir de `from` (inclusive).
    fn hijri_next_occurrence(month: u32, day: u32, from: NaiveDate) -> Option<NaiveDate> {
        if !(1..=12).contains(&month) || !(1..=30).contains(&day) {
            return None;
        }
        let approx = ((from.year() - 622) * 33) / 32;
        let first_year = (approx - 2).max(hijri::HIJRI_MIN_YEAR);
        let last_year = (approx + 3).min(hijri::HIJRI_MAX_YEAR);
        let mut best: Option<NaiveDate> = None;
        for hy in first_year..=last_year {
            if let Some(date) = hijri::hijri_to_gregorian(hy, month, day) {
                if date >= from && best.is_none_or(|current| date < current) {
                    best = Some(date);
                }
            }
        }
        best
    }

    /// Próxima ocorrência de uma data lunar chinesa a partir de `from`
    /// (inclusive). O ano lunar começa em janeiro/fevereiro, então datas do
    /// início do ano gregoriano pertencem ao ano lunar anterior.
    fn chinese_next_occurrence(month: u32, day: u32, from: NaiveDate) -> Option<NaiveDate> {
        if !(1..=12).contains(&month) || !(1..=30).contains(&day) {
            return None;
        }
        let first_year = from.year() - 1;
        let last_year = from.year() + 1;
        let mut best: Option<NaiveDate> = None;
        for ly in first_year..=last_year {
            if let Some(date) = chinese::lunar_to_gregorian(ly, month, day) {
                if date >= from && best.is_none_or(|current| date < current) {
                    best = Some(date);
                }
            }
        }
        best
    }

    /// Data da regra em um determinado ano gregoriano (se a regra for válida).
    /// Para datas Hijri e chinesas, retorna a primeira ocorrência no ano
    /// gregoriano.
    pub fn date_in_year(self, year: i32) -> Option<NaiveDate> {
        match self {
            Self::Annual { month, day } => {
                if !(1..=12).contains(&month) {
                    return None;
                }
                let max_day = days_in_month(year, month);
                NaiveDate::from_ymd_opt(year, month, day.clamp(1, max_day))
            }
            Self::JulianAnnual { month, day } => {
                if !(1..=12).contains(&month) {
                    return None;
                }
                for julian_year in [year, year - 1, year + 1] {
                    if let Some(date) = julian_to_gregorian(julian_year, month, day) {
                        if date.year() == year {
                            return Some(date);
                        }
                    }
                }
                None
            }
            Self::Easter { offset_days } => {
                let easter = easter_date(year)?;
                easter.checked_add_signed(Duration::days(i64::from(offset_days)))
            }
            Self::OrthodoxEaster { offset_days } => {
                let easter = orthodox_easter_date(year)?;
                easter.checked_add_signed(Duration::days(i64::from(offset_days)))
            }
            Self::NthWeekday {
                month,
                weekday,
                nth,
            } => {
                if !(1..=12).contains(&month) || weekday > 6 || nth == 0 || nth < -1 || nth > 5 {
                    return None;
                }
                let first = NaiveDate::from_ymd_opt(year, month, 1)?;
                let first_weekday = first.weekday().num_days_from_monday() as i64;
                let delta = (i64::from(weekday) - first_weekday).rem_euclid(7);
                let days = i64::from(days_in_month(year, month));
                if nth == -1 {
                    let last_offset = days - 1;
                    let last_weekday = (first_weekday + last_offset).rem_euclid(7);
                    let back = (last_weekday - i64::from(weekday)).rem_euclid(7);
                    first.checked_add_signed(Duration::days(last_offset - back))
                } else {
                    let offset = delta + i64::from(nth - 1) * 7;
                    if offset >= days {
                        None
                    } else {
                        first.checked_add_signed(Duration::days(offset))
                    }
                }
            }
            Self::Hijri { month, day } => {
                let start = NaiveDate::from_ymd_opt(year, 1, 1)?;
                let end = NaiveDate::from_ymd_opt(year, 12, 31)?;
                let first = Self::hijri_next_occurrence(month, day, start)?;
                (first <= end).then_some(first)
            }
            Self::ChineseLunar { month, day } => {
                let start = NaiveDate::from_ymd_opt(year, 1, 1)?;
                let end = NaiveDate::from_ymd_opt(year, 12, 31)?;
                let first = Self::chinese_next_occurrence(month, day, start)?;
                (first <= end).then_some(first)
            }
            Self::Qingming => chinese::qingming_date(year),
        }
    }

    /// Próxima ocorrência da regra a partir de `from` (inclusive).
    pub fn next_occurrence(self, from: NaiveDate) -> Option<NaiveDate> {
        match self {
            Self::Hijri { month, day } => return Self::hijri_next_occurrence(month, day, from),
            Self::ChineseLunar { month, day } => {
                return Self::chinese_next_occurrence(month, day, from);
            }
            _ => {}
        }
        for offset in 0..=8 {
            let year = from.year() + offset;
            if let Some(date) = self.date_in_year(year) {
                if date >= from {
                    return Some(date);
                }
            }
        }
        None
    }

    /// A regra acontece exatamente na data informada?
    pub fn occurs_on(self, date: NaiveDate) -> bool {
        match self {
            Self::Hijri { month, day } => {
                Self::hijri_next_occurrence(month, day, date) == Some(date)
            }
            Self::ChineseLunar { month, day } => {
                Self::chinese_next_occurrence(month, day, date) == Some(date)
            }
            _ => self.date_in_year(date.year()) == Some(date),
        }
    }
}

/// Quantidade de dias do mês (1-12) em um determinado ano.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first_next = NaiveDate::from_ymd_opt(next_year, next_month, 1);
    let first_this = NaiveDate::from_ymd_opt(year, month.clamp(1, 12), 1);
    match (first_this, first_next) {
        (Some(a), Some(b)) => (b - a).num_days().max(28) as u32,
        _ => 31,
    }
}

/// Domingo de Páscoa (calendário gregoriano) pelo algoritmo de Meeus/Jones/Butcher.
pub fn easter_date(year: i32) -> Option<NaiveDate> {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32)
}

/// Domingo de Páscoa ortodoxa (computus juliano convertido para o calendário
/// gregoriano).
pub fn orthodox_easter_date(year: i32) -> Option<NaiveDate> {
    let a = year % 4;
    let b = year % 7;
    let c = year % 19;
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let month = (d + e + 114) / 31;
    let day = ((d + e + 114) % 31) + 1;
    julian_to_gregorian(year, month as u32, day as u32)
}

/// Converte uma data do calendário juliano para o calendário gregoriano.
pub fn julian_to_gregorian(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let leap = year.rem_euclid(4) == 0;
    let max_day = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if day < 1 || day > max_day {
        return None;
    }
    // Dia juliano (JDN) a partir da data juliana.
    let a = (14 - month as i64) / 12;
    let y = i64::from(year) + 4800 - a;
    let m = i64::from(month) + 12 * a - 3;
    let jdn = i64::from(day) + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083;
    // Data gregoriana a partir do JDN.
    let a = jdn + 32044;
    let b = (4 * a + 3) / 146097;
    let c = a - 146097 * b / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    let day = e - (153 * m + 2) / 5 + 1;
    let month = m + 3 - 12 * (m / 10);
    let year = 100 * b + d - 4800 + m / 10;
    NaiveDate::from_ymd_opt(year as i32, month as u32, day as u32)
}

/// Um evento anual do calendário (separado dos lembretes recorrentes).
///
/// Dispara um popup uma vez por ano, na data e no horário programados.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rule: CalendarRule,
    #[serde(default)]
    pub hour: u32,
    #[serde(default)]
    pub minute: u32,
    /// Imagem opcional como data URL (base64).
    #[serde(default)]
    pub image: Option<String>,
    /// Som específico deste evento (opcional). Quando ausente, usa o som
    /// padrão de eventos do calendário definido nas configurações.
    #[serde(default)]
    pub sound: Option<NotificationSound>,
    /// Arquivo de áudio próprio opcional para este evento.
    #[serde(default)]
    pub sound_custom: Option<String>,
    /// Áudio próprio embutido como data URL apenas em exportações/importações.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound_custom_data: Option<String>,
    /// Ano em que o popup já foi exibido por último.
    #[serde(default)]
    pub last_fired_year: Option<i32>,
    /// Data exata em que o popup foi exibido por último. Permite que uma data
    /// Hijri ou lunar chinesa dispare duas vezes no mesmo ano gregoriano.
    #[serde(default)]
    pub last_fired_on: Option<NaiveDate>,
    /// Calendário de origem (ex.: `western`, `brazil`, `islamic`, `chinese`, `import`).
    #[serde(default)]
    pub source: Option<String>,
    /// Nome/tag do calendário do usuário ao qual o evento pertence (opcional).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<String>,
    #[serde(default = "default_created_at")]
    pub created_at: DateTime<Utc>,
}

impl CalendarEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn new_annual(
        title: impl Into<String>,
        description: impl Into<String>,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        let month = month.clamp(1, 12);
        let max_day = days_in_month(2024, month);
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::Annual {
                month,
                day: day.clamp(1, max_day),
            },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    pub fn with_easter(
        title: impl Into<String>,
        description: impl Into<String>,
        offset_days: i32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::Easter { offset_days },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_orthodox_easter(
        title: impl Into<String>,
        description: impl Into<String>,
        offset_days: i32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::OrthodoxEaster { offset_days },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_julian_annual(
        title: impl Into<String>,
        description: impl Into<String>,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::JulianAnnual {
                month: month.clamp(1, 12),
                day: day.clamp(1, 31),
            },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_hijri(
        title: impl Into<String>,
        description: impl Into<String>,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::Hijri {
                month: month.clamp(1, 12),
                day: day.clamp(1, 30),
            },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_chinese_lunar(
        title: impl Into<String>,
        description: impl Into<String>,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::ChineseLunar {
                month: month.clamp(1, 12),
                day: day.clamp(1, 30),
            },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_qingming(
        title: impl Into<String>,
        description: impl Into<String>,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::Qingming,
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_nth_weekday(
        title: impl Into<String>,
        description: impl Into<String>,
        month: u32,
        weekday: u32,
        nth: i32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        let nth = if nth == 0 { 1 } else { nth.clamp(-1, 5) };
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::NthWeekday {
                month: month.clamp(1, 12),
                weekday: weekday.min(6),
                nth,
            },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            last_fired_on: None,
            source,
            calendar: None,
            created_at: now,
        }
    }

    /// Data do evento em um determinado ano (se a regra for válida).
    pub fn date_in_year(&self, year: i32) -> Option<NaiveDate> {
        self.rule.date_in_year(year)
    }

    /// O evento acontece nessa data?
    pub fn occurs_on(&self, date: NaiveDate) -> bool {
        self.rule.occurs_on(date)
    }

    /// Próxima ocorrência a partir de `from` (inclusive).
    pub fn next_occurrence(&self, from: NaiveDate) -> Option<NaiveDate> {
        self.rule.next_occurrence(from)
    }

    /// Data exibida no popup/calendário para a ocorrência atual.
    pub fn popup_date(&self, today: NaiveDate) -> NaiveDate {
        self.last_fired_on
            .or_else(|| self.date_in_year(today.year()))
            .or_else(|| self.next_occurrence(today))
            .unwrap_or(today)
    }

    /// Se o evento acontece hoje e o horário já passou, marca o dia como já
    /// exibido (evita um popup imediato ao criar um evento para hoje mais cedo).
    pub fn suppress_if_passed_today(&mut self, now: DateTime<Local>) {
        let today = now.date_naive();
        if self.occurs_on(today) && (self.hour, self.minute) <= (now.hour(), now.minute()) {
            self.last_fired_year = Some(today.year());
            self.last_fired_on = Some(today);
        }
    }

    /// Verifica se é hora de exibir o popup anual. Se for, marca a data atual.
    pub fn take_due(&mut self, now: DateTime<Local>) -> bool {
        let today = now.date_naive();
        if self.last_fired_on == Some(today) {
            return false;
        }
        // Compatibilidade com dados antigos ainda sem `last_fired_on`.
        if self.last_fired_on.is_none() && self.last_fired_year == Some(today.year()) {
            return false;
        }
        if !self.occurs_on(today) {
            return false;
        }
        if (self.hour, self.minute) > (now.hour(), now.minute()) {
            return false;
        }
        self.last_fired_year = Some(today.year());
        self.last_fired_on = Some(today);
        true
    }
}

/// Configurações do Telegram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TelegramSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub bot_token: String,
    #[serde(default)]
    pub chat_id: String,
}

impl TelegramSettings {
    /// Ativado e com credenciais preenchidas.
    pub fn is_ready(&self) -> bool {
        self.enabled && !self.bot_token.trim().is_empty() && !self.chat_id.trim().is_empty()
    }
}

/// Configurações do Discord.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct DiscordSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub webhook_url: String,
}

impl DiscordSettings {
    /// Ativado e com webhook preenchido.
    pub fn is_ready(&self) -> bool {
        self.enabled && !self.webhook_url.trim().is_empty()
    }
}

/// Configurações das notificações remotas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RemoteSettings {
    #[serde(default)]
    pub telegram: TelegramSettings,
    #[serde(default)]
    pub discord: DiscordSettings,
}

/// Ordem de exibição das datas (Auto segue o idioma da interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DateFormat {
    #[default]
    Auto,
    Mdy,
    Dmy,
    Ymd,
}

impl DateFormat {
    pub const ALL: [DateFormat; 4] = [
        DateFormat::Auto,
        DateFormat::Mdy,
        DateFormat::Dmy,
        DateFormat::Ymd,
    ];
}

/// Formato de horário (Auto usa 12h em inglês e 24h em português/espanhol).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeFormat {
    #[default]
    Auto,
    TwelveHour,
    TwentyFourHour,
}

impl TimeFormat {
    pub const ALL: [TimeFormat; 3] = [
        TimeFormat::Auto,
        TimeFormat::TwelveHour,
        TimeFormat::TwentyFourHour,
    ];
}

/// Filtro de plataforma para ofertas de jogos grátis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlatformFilter {
    #[default]
    All,
    Pc,
    Console,
    Mobile,
}

impl PlatformFilter {
    pub const ALL: [PlatformFilter; 4] = [
        PlatformFilter::All,
        PlatformFilter::Pc,
        PlatformFilter::Console,
        PlatformFilter::Mobile,
    ];
}

pub const DEFAULT_FREE_GAMES_INTERVAL_MINUTES: u32 = 15;

fn default_free_games_interval() -> u32 {
    DEFAULT_FREE_GAMES_INTERVAL_MINUTES
}

/// Configurações do recurso "Free Games" (alertas de jogos grátis).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeGamesSettings {
    /// O usuário ativou os alertas de jogos grátis.
    #[serde(default)]
    pub enabled: bool,
    /// A primeira verificação já registrou as ofertas existentes sem alertar.
    #[serde(default)]
    pub initialized: bool,
    /// Ofertas já vistas (ids no formato `gamerpower:123` / `epic:abc`).
    #[serde(default)]
    pub seen: Vec<String>,
    /// Intervalo entre verificações automáticas, em minutos.
    #[serde(default = "default_free_games_interval")]
    pub check_interval_minutes: u32,
    /// Plataforma exibida/alertada: todas, PC, console ou celular.
    #[serde(default)]
    pub platform: PlatformFilter,
    /// Lojas ocultadas pelo usuário (vazio = todas as lojas).
    #[serde(default)]
    pub excluded_stores: Vec<String>,
}

impl Default for FreeGamesSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            initialized: false,
            seen: Vec::new(),
            check_interval_minutes: DEFAULT_FREE_GAMES_INTERVAL_MINUTES,
            platform: PlatformFilter::All,
            excluded_stores: Vec::new(),
        }
    }
}

/// Tipo de notificação registrada no histórico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Reminder,
    Calendar,
    FreeGame,
}

impl NotificationKind {
    pub const ALL: [NotificationKind; 3] = [
        NotificationKind::Reminder,
        NotificationKind::Calendar,
        NotificationKind::FreeGame,
    ];
}

/// Onde as notificações locais são entregues ao usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NotificationDelivery {
    /// Notificação do sistema (Windows) e popup dentro do app.
    #[default]
    Both,
    /// Apenas notificação do sistema (Windows).
    System,
    /// Apenas popup dentro do app.
    App,
}

impl NotificationDelivery {
    pub const ALL: [NotificationDelivery; 3] = [
        NotificationDelivery::Both,
        NotificationDelivery::System,
        NotificationDelivery::App,
    ];

    pub fn includes_system(self) -> bool {
        matches!(
            self,
            NotificationDelivery::Both | NotificationDelivery::System
        )
    }

    pub fn includes_app(self) -> bool {
        matches!(self, NotificationDelivery::Both | NotificationDelivery::App)
    }
}

/// Registro de uma notificação que já foi exibida ao usuário.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRecord {
    #[serde(default)]
    pub id: Uuid,
    pub kind: NotificationKind,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default = "default_created_at")]
    pub occurred_at: DateTime<Utc>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub link: Option<String>,
}

/// Limite de registros mantidos no histórico de notificações.
pub const MAX_NOTIFICATION_HISTORY: usize = 500;

/// Sons disponíveis para as notificações nativas e popups do app.
///
/// Cada tipo de notificação tem o próprio conjunto de áudios embutidos:
/// lembretes (4), eventos do calendário (4) e jogos grátis (5), além da opção
/// silenciosa. Os nomes antigos (`chime`, `bell`, `fanfare`) continuam sendo
/// aceitos na leitura para preservar configurações já salvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NotificationSound {
    #[serde(alias = "chime")]
    #[default]
    Reminder1,
    Reminder2,
    Reminder3,
    Reminder4,
    #[serde(alias = "bell")]
    Calendar1,
    Calendar2,
    Calendar3,
    Calendar4,
    #[serde(alias = "fanfare")]
    FreeGame1,
    FreeGame2,
    FreeGame3,
    FreeGame4,
    FreeGame5,
    /// Sem som.
    Silent,
}

impl NotificationSound {
    pub const REMINDER_CLIPS: [NotificationSound; 4] = [
        NotificationSound::Reminder1,
        NotificationSound::Reminder2,
        NotificationSound::Reminder3,
        NotificationSound::Reminder4,
    ];

    pub const CALENDAR_CLIPS: [NotificationSound; 4] = [
        NotificationSound::Calendar1,
        NotificationSound::Calendar2,
        NotificationSound::Calendar3,
        NotificationSound::Calendar4,
    ];

    pub const FREE_GAME_CLIPS: [NotificationSound; 5] = [
        NotificationSound::FreeGame1,
        NotificationSound::FreeGame2,
        NotificationSound::FreeGame3,
        NotificationSound::FreeGame4,
        NotificationSound::FreeGame5,
    ];

    /// Áudios embutidos oferecidos para um tipo de notificação.
    pub fn clips(kind: NotificationKind) -> &'static [NotificationSound] {
        match kind {
            NotificationKind::Reminder => &Self::REMINDER_CLIPS,
            NotificationKind::Calendar => &Self::CALENDAR_CLIPS,
            NotificationKind::FreeGame => &Self::FREE_GAME_CLIPS,
        }
    }

    pub fn default_for(kind: NotificationKind) -> NotificationSound {
        match kind {
            NotificationKind::Reminder => NotificationSound::Reminder1,
            NotificationKind::Calendar => NotificationSound::Calendar1,
            NotificationKind::FreeGame => NotificationSound::FreeGame1,
        }
    }

    /// Indica se o áudio pertence ao conjunto do tipo informado (ou é silencioso).
    pub fn belongs_to(self, kind: NotificationKind) -> bool {
        match self {
            NotificationSound::Silent => true,
            NotificationSound::Reminder1
            | NotificationSound::Reminder2
            | NotificationSound::Reminder3
            | NotificationSound::Reminder4 => kind == NotificationKind::Reminder,
            NotificationSound::Calendar1
            | NotificationSound::Calendar2
            | NotificationSound::Calendar3
            | NotificationSound::Calendar4 => kind == NotificationKind::Calendar,
            NotificationSound::FreeGame1
            | NotificationSound::FreeGame2
            | NotificationSound::FreeGame3
            | NotificationSound::FreeGame4
            | NotificationSound::FreeGame5 => kind == NotificationKind::FreeGame,
        }
    }

    /// Ajusta um som antigo ou de outro tipo para o conjunto correto.
    pub fn normalized_for(self, kind: NotificationKind) -> NotificationSound {
        if self.belongs_to(kind) {
            self
        } else {
            Self::default_for(kind)
        }
    }
}

/// Sons escolhidos para cada tipo de notificação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationSounds {
    #[serde(
        default = "default_reminder_sound",
        deserialize_with = "deserialize_reminder_sound"
    )]
    pub reminder: NotificationSound,
    #[serde(
        default = "default_calendar_sound",
        deserialize_with = "deserialize_calendar_sound"
    )]
    pub calendar: NotificationSound,
    #[serde(
        default = "default_free_game_sound",
        deserialize_with = "deserialize_free_game_sound"
    )]
    pub free_game: NotificationSound,
    /// Arquivo de áudio próprio escolhido pelo usuário (substitui o som embutido).
    #[serde(default)]
    pub reminder_custom: Option<String>,
    #[serde(default)]
    pub calendar_custom: Option<String>,
    #[serde(default)]
    pub free_game_custom: Option<String>,
    /// Volume das notificações locais (0 a 100; padrão 100).
    #[serde(default = "default_notification_volume")]
    pub volume: u32,
}

impl NotificationSounds {
    pub fn sound(&self, kind: NotificationKind) -> NotificationSound {
        let value = match kind {
            NotificationKind::Reminder => self.reminder,
            NotificationKind::Calendar => self.calendar,
            NotificationKind::FreeGame => self.free_game,
        };
        value.normalized_for(kind)
    }

    pub fn custom_path(&self, kind: NotificationKind) -> Option<&str> {
        match kind {
            NotificationKind::Reminder => self.reminder_custom.as_deref(),
            NotificationKind::Calendar => self.calendar_custom.as_deref(),
            NotificationKind::FreeGame => self.free_game_custom.as_deref(),
        }
    }

    pub fn slot_mut(
        &mut self,
        kind: NotificationKind,
    ) -> (&mut NotificationSound, &mut Option<String>) {
        match kind {
            NotificationKind::Reminder => (&mut self.reminder, &mut self.reminder_custom),
            NotificationKind::Calendar => (&mut self.calendar, &mut self.calendar_custom),
            NotificationKind::FreeGame => (&mut self.free_game, &mut self.free_game_custom),
        }
    }

    pub fn has_custom_file(&self, kind: NotificationKind) -> bool {
        self.custom_path(kind)
            .is_some_and(|path| !path.trim().is_empty())
    }

    /// Corrige escolhas antigas ou incompatíveis de acordo com o tipo.
    pub fn normalize(&mut self) {
        self.reminder = self.reminder.normalized_for(NotificationKind::Reminder);
        self.calendar = self.calendar.normalized_for(NotificationKind::Calendar);
        self.free_game = self.free_game.normalized_for(NotificationKind::FreeGame);
        self.volume = self.volume.min(100);
    }
}

fn deserialize_reminder_sound<'de, D>(deserializer: D) -> Result<NotificationSound, D::Error>
where
    D: Deserializer<'de>,
{
    let value = NotificationSound::deserialize(deserializer)?;
    Ok(value.normalized_for(NotificationKind::Reminder))
}

fn deserialize_calendar_sound<'de, D>(deserializer: D) -> Result<NotificationSound, D::Error>
where
    D: Deserializer<'de>,
{
    let value = NotificationSound::deserialize(deserializer)?;
    Ok(value.normalized_for(NotificationKind::Calendar))
}

fn deserialize_free_game_sound<'de, D>(deserializer: D) -> Result<NotificationSound, D::Error>
where
    D: Deserializer<'de>,
{
    let value = NotificationSound::deserialize(deserializer)?;
    Ok(value.normalized_for(NotificationKind::FreeGame))
}

fn default_reminder_sound() -> NotificationSound {
    NotificationSound::Reminder1
}

fn default_calendar_sound() -> NotificationSound {
    NotificationSound::Calendar1
}

fn default_free_game_sound() -> NotificationSound {
    NotificationSound::FreeGame1
}

fn default_notification_volume() -> u32 {
    100
}

impl Default for NotificationSounds {
    fn default() -> Self {
        Self {
            reminder: default_reminder_sound(),
            calendar: default_calendar_sound(),
            free_game: default_free_game_sound(),
            reminder_custom: None,
            calendar_custom: None,
            free_game_custom: None,
            volume: default_notification_volume(),
        }
    }
}

/// Configurações persistidas do aplicativo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Ao fechar a janela, continuar rodando na bandeja do sistema.
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    /// Iniciar automaticamente com o sistema (padrão: ligado).
    #[serde(default = "default_true")]
    pub autostart: bool,
    /// Já explicamos ao usuário que o app continua na bandeja?
    #[serde(default)]
    pub tray_hint_shown: bool,
    /// Idioma da interface (padrão: inglês).
    #[serde(default)]
    pub language: Language,
    /// Tema visual (padrão: escuro).
    #[serde(default)]
    pub theme: ThemeMode,
    /// Ordem de exibição das datas.
    #[serde(default)]
    pub date_format: DateFormat,
    /// Formato de exibição dos horários.
    #[serde(default)]
    pub time_format: TimeFormat,
    /// Canais de notificação remota (Telegram, Discord).
    #[serde(default)]
    pub remote: RemoteSettings,
    /// Se o calendário padrão já foi ativado automaticamente na primeira execução.
    #[serde(default)]
    pub calendar_seeded: bool,
    /// Calendários prontos desativados pelo usuário (podem ser ativados de novo).
    #[serde(default)]
    pub disabled_calendar_packs: Vec<String>,
    /// Calendários prontos removidos definitivamente (ficam ocultos da lista).
    #[serde(default)]
    pub removed_calendar_packs: Vec<String>,
    /// Alertas de jogos grátis.
    #[serde(default)]
    pub free_games: FreeGamesSettings,
    /// Sons das notificações (lembrete, calendário e jogo grátis).
    #[serde(default)]
    pub notification_sounds: NotificationSounds,
    /// Onde as notificações locais são entregues (padrão: sistema e app).
    #[serde(default)]
    pub notification_delivery: NotificationDelivery,
    /// Abrir/focar a janela do app quando uma notificação local chegar.
    #[serde(default)]
    pub show_window_on_notify: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            autostart: true,
            tray_hint_shown: false,
            language: Language::En,
            theme: ThemeMode::Dark,
            date_format: DateFormat::Auto,
            time_format: TimeFormat::Auto,
            remote: RemoteSettings::default(),
            calendar_seeded: false,
            disabled_calendar_packs: Vec::new(),
            removed_calendar_packs: Vec::new(),
            free_games: FreeGamesSettings::default(),
            notification_sounds: NotificationSounds::default(),
            notification_delivery: NotificationDelivery::Both,
            show_window_on_notify: false,
        }
    }
}

/// Conteúdo do arquivo de dados (`reminders.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Store {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub reminders: Vec<Reminder>,
    #[serde(default)]
    pub calendar_events: Vec<CalendarEvent>,
    #[serde(default)]
    pub notifications_history: Vec<NotificationRecord>,
    #[serde(default)]
    pub settings: Settings,
}

fn default_version() -> u32 {
    1
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: 1,
            reminders: Vec::new(),
            calendar_events: Vec::new(),
            notifications_history: Vec::new(),
            settings: Settings::default(),
        }
    }
}

/// Ordem de exibição da lista de eventos do calendário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventSort {
    /// Próxima ocorrência a partir de hoje (eventos que estão por vir primeiro).
    Upcoming,
    /// Ordem crescente no ano: janeiro → dezembro.
    MonthAscending,
}

impl Store {
    /// Ordena para exibição: vencidos primeiro (mais atrasados primeiro),
    /// depois os ativos por proximidade e, por fim, os pausados.
    pub fn sorted_reminders(&self, now: DateTime<Utc>) -> Vec<&Reminder> {
        let mut list: Vec<&Reminder> = self.reminders.iter().collect();
        list.sort_by_key(|r| {
            let bucket = if r.is_completed() {
                3
            } else if !r.active {
                2
            } else if r.is_due(now) {
                0
            } else {
                1
            };
            (bucket, r.next_due())
        });
        list
    }

    pub fn due_count(&self, now: DateTime<Utc>) -> usize {
        self.reminders.iter().filter(|r| r.is_due(now)).count()
    }

    pub fn active_count(&self) -> usize {
        self.reminders.iter().filter(|r| r.active).count()
    }

    pub fn paused_count(&self) -> usize {
        self.reminders
            .iter()
            .filter(|r| !r.active && !r.is_completed())
            .count()
    }

    /// Eventos que acontecem na data informada, ordenados por horário.
    pub fn events_on(&self, date: NaiveDate) -> Vec<&CalendarEvent> {
        let mut list: Vec<&CalendarEvent> = self
            .calendar_events
            .iter()
            .filter(|e| e.occurs_on(date))
            .collect();
        list.sort_by_key(|e| (e.hour, e.minute, e.title.clone()));
        list
    }

    /// Ordena os eventos conforme o filtro escolhido na tela de eventos.
    pub fn sorted_events_by(&self, from: NaiveDate, sort: EventSort) -> Vec<&CalendarEvent> {
        let mut list: Vec<&CalendarEvent> = self.calendar_events.iter().collect();
        match sort {
            EventSort::Upcoming => list.sort_by_key(|e| {
                (
                    e.next_occurrence(from).unwrap_or(from),
                    e.hour,
                    e.minute,
                    e.title.clone(),
                )
            }),
            EventSort::MonthAscending => list.sort_by_key(|e| {
                let date = e.date_in_year(from.year()).unwrap_or(from);
                (date.month(), date.day(), e.hour, e.minute, e.title.clone())
            }),
        }
        list
    }

    /// Adiciona uma notificação ao histórico, mantendo apenas as mais recentes.
    pub fn record_notification(&mut self, record: NotificationRecord) {
        self.notifications_history.push(record);
        if self.notifications_history.len() > MAX_NOTIFICATION_HISTORY {
            let extra = self.notifications_history.len() - MAX_NOTIFICATION_HISTORY;
            self.notifications_history.drain(0..extra);
        }
    }
}

/// Filtro da lista lateral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Due,
    Active,
    Paused,
}

impl Filter {
    pub fn matches(self, r: &Reminder, now: DateTime<Utc>) -> bool {
        match self {
            Filter::All => true,
            Filter::Due => r.is_due(now),
            Filter::Active => r.active,
            Filter::Paused => !r.active && !r.is_completed(),
        }
    }

    pub fn label(self, tr: &Tr) -> &'static str {
        match self {
            Filter::All => tr.filter_all,
            Filter::Due => tr.filter_due,
            Filter::Active => tr.filter_active,
            Filter::Paused => tr.filter_paused,
        }
    }

    pub fn title(self, tr: &Tr) -> &'static str {
        match self {
            Filter::All => tr.filter_title_all,
            Filter::Due => tr.filter_title_due,
            Filter::Active => tr.filter_title_active,
            Filter::Paused => tr.filter_title_paused,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap()
    }

    #[test]
    fn months_clamp_to_end_of_month() {
        let jan31 = dt(2027, 1, 31, 12, 0);
        let result = IntervalUnit::Months.add_to(jan31, 1);
        assert_eq!(result, dt(2027, 2, 28, 12, 0));
        let six = IntervalUnit::Months.add_to(dt(2026, 8, 31, 9, 0), 6);
        assert_eq!(six, dt(2027, 2, 28, 9, 0));
    }

    #[test]
    fn due_and_check_reset_cycle() {
        let start = dt(2026, 1, 1, 0, 0);
        let now = dt(2026, 1, 1, 0, 0);
        let r = Reminder::new("E-mail", "", "", 6, IntervalUnit::Months, 0, 0, start);
        assert_eq!(r.next_due(), dt(2026, 7, 1, 0, 0));
        assert!(!r.is_due(now));
        assert!(r.is_due(dt(2026, 7, 2, 0, 0)));

        let mut r = r;
        let check_time = dt(2026, 7, 2, 10, 0);
        assert_eq!(r.take_due_notification(dt(2026, 6, 30, 0, 0)), None);
        assert_eq!(r.take_due_notification(check_time), Some(1));
        assert_eq!(r.take_due_notification(check_time), None);
        r.check(check_time);
        assert_eq!(r.next_due(), dt(2027, 1, 2, 10, 0));
        assert_eq!(r.notified, 0);
        assert!(r.next_notification_at.is_none());
    }

    #[test]
    fn repeat_notifications_up_to_limit() {
        let start = dt(2026, 1, 1, 0, 0);
        let mut r = Reminder::new("Backup", "", "", 1, IntervalUnit::Days, 10, 2, start);
        let due = r.next_due();
        assert_eq!(r.take_due_notification(due), Some(1));
        assert_eq!(r.next_notification_at, Some(due + Duration::minutes(10)));
        assert_eq!(r.take_due_notification(due + Duration::minutes(5)), None);
        assert_eq!(
            r.take_due_notification(due + Duration::minutes(10)),
            Some(2)
        );
        assert_eq!(
            r.take_due_notification(due + Duration::minutes(25)),
            Some(3)
        );
        assert_eq!(r.take_due_notification(due + Duration::minutes(90)), None);
        assert!(r.next_notification_at.is_none());
    }

    #[test]
    fn one_time_reminder_fires_once_and_completes() {
        let start = dt(2026, 1, 1, 0, 0);
        let mut r = Reminder::new("Passport", "", "", 1, IntervalUnit::Days, 10, 2, start)
            .with_one_time(true);
        assert_eq!(r.notifications_per_cycle(), 1);
        assert_eq!(r.repeat_every_minutes, 0);
        assert_eq!(r.repeat_max, 0);
        let due = r.next_due();
        assert_eq!(r.take_due_notification(due), Some(1));
        assert_eq!(r.take_due_notification(due + Duration::hours(1)), None);
        r.check(due);
        assert!(r.is_completed());
        assert!(!r.is_due(due + Duration::hours(2)));
        assert_eq!(r.take_due_notification(due + Duration::hours(3)), None);
    }

    #[test]
    fn humanize_spans() {
        let a = dt(2026, 1, 15, 10, 0);
        let tr = Language::PtBr.tr();
        assert_eq!(tr.humanize_span(a, dt(2026, 7, 15, 10, 0)), "6 meses");
        assert_eq!(
            tr.humanize_span(a, dt(2026, 6, 27, 10, 0)),
            "5 meses e 12 dias"
        );
        assert_eq!(
            tr.humanize_span(a, dt(2026, 1, 18, 14, 0)),
            "3 dias e 4 horas"
        );
        assert_eq!(
            tr.humanize_span(a, dt(2026, 1, 15, 12, 15)),
            "2 horas e 15 minutos"
        );
        assert_eq!(
            tr.humanize_span(a, dt(2026, 1, 15, 10, 0)),
            "menos de 1 minuto"
        );
        assert_eq!(
            tr.humanize_span(a, a + Duration::seconds(30)),
            "30 segundos"
        );
        assert_eq!(tr.humanize_span(a, a + Duration::seconds(1)), "1 segundo");
    }

    #[test]
    fn short_interval_units_and_seconds_status() {
        let base = dt(2026, 1, 1, 0, 0);
        assert_eq!(
            IntervalUnit::Seconds.add_to(base, 45),
            base + Duration::seconds(45)
        );
        assert_eq!(
            IntervalUnit::Minutes.add_to(base, 2),
            base + Duration::minutes(2)
        );
        assert_eq!(
            IntervalUnit::Hours.add_to(base, 3),
            base + Duration::hours(3)
        );
        assert_eq!(
            serde_json::to_string(&IntervalUnit::Seconds).unwrap(),
            "\"seconds\""
        );
        assert_eq!(
            serde_json::to_string(&IntervalUnit::Minutes).unwrap(),
            "\"minutes\""
        );
        assert_eq!(
            serde_json::to_string(&IntervalUnit::Hours).unwrap(),
            "\"hours\""
        );
        let reminder = Reminder::new("Fast", "", "", 45, IntervalUnit::Seconds, 0, 0, base);
        let en = Language::En.tr();
        let pt = Language::PtBr.tr();
        assert_eq!(
            reminder.status_label(base + Duration::seconds(15), en),
            "In 30 s"
        );
        assert_eq!(
            reminder.status_label(base + Duration::seconds(15), pt),
            "Em 30 s"
        );
        assert_eq!(
            reminder.countdown_label(base + Duration::seconds(15), en),
            "in 30 seconds"
        );
        assert_eq!(
            reminder.countdown_label(base + Duration::seconds(45), en),
            "Overdue by less than 1 minute"
        );
    }

    #[test]
    fn settings_default_to_autostart_background_and_english() {
        let settings = Settings::default();
        assert!(settings.autostart);
        assert!(settings.close_to_tray);
        assert_eq!(settings.language, Language::En);
        assert_eq!(settings.theme, ThemeMode::Dark);
        assert!(!settings.remote.telegram.enabled);
        assert!(!settings.remote.discord.enabled);
        assert_eq!(settings.notification_delivery, NotificationDelivery::Both);
        assert!(!settings.show_window_on_notify);

        // Arquivo antigo, sem os campos novos, recebe os padrões.
        let old: Store = serde_json::from_str(r#"{"version":1,"reminders":[]}"#).unwrap();
        assert!(old.settings.autostart);
        assert!(old.settings.close_to_tray);
        assert_eq!(old.settings.language, Language::En);
        assert_eq!(old.settings.theme, ThemeMode::Dark);
        assert_eq!(
            old.settings.notification_delivery,
            NotificationDelivery::Both
        );
        assert!(!old.settings.show_window_on_notify);
    }

    #[test]
    fn notification_delivery_serializes_and_reports_channels() {
        let both = NotificationDelivery::default();
        assert!(both.includes_system());
        assert!(both.includes_app());
        assert!(!NotificationDelivery::System.includes_app());
        assert!(NotificationDelivery::System.includes_system());
        assert!(NotificationDelivery::App.includes_app());
        assert!(!NotificationDelivery::App.includes_system());

        let json = serde_json::to_string(&NotificationDelivery::App).unwrap();
        assert_eq!(json, "\"app\"");
        let back: NotificationDelivery = serde_json::from_str("\"system\"").unwrap();
        assert_eq!(back, NotificationDelivery::System);
    }

    #[test]
    fn theme_mode_serializes() {
        let json = serde_json::to_string(&ThemeMode::Light).unwrap();
        assert_eq!(json, "\"light\"");
        let back: ThemeMode = serde_json::from_str("\"dark\"").unwrap();
        assert_eq!(back, ThemeMode::Dark);
    }

    #[test]
    fn reminder_phrases_follow_language() {
        let base = dt(2026, 1, 1, 0, 0);
        let reminder = Reminder::new("Backup", "", "", 1, IntervalUnit::Days, 15, 3, base);
        let en = Language::En.tr();
        assert_eq!(reminder.interval_phrase(en), "every 1 day");
        assert_eq!(
            reminder.repeat_phrase(en).as_deref(),
            Some("repeats 3 more times every 15 minutes")
        );
        let es = Language::Es.tr();
        assert_eq!(
            reminder.repeat_phrase(es).as_deref(),
            Some("se repite 3 veces más cada 15 minutos")
        );
    }

    #[test]
    fn store_roundtrip_json() {
        let mut store = Store::default();
        store.reminders.push(Reminder::new(
            "Entrar no e-mail",
            "Para não perder a conta",
            "https://mail.google.com",
            6,
            IntervalUnit::Months,
            15,
            3,
            dt(2026, 12, 16, 12, 0),
        ));
        let json = serde_json::to_string_pretty(&store).unwrap();
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.reminders.len(), 1);
        assert_eq!(back.reminders[0].title, "Entrar no e-mail");
        assert_eq!(back.reminders[0].interval_value, 6);
        assert_eq!(back.reminders[0].interval_unit, IntervalUnit::Months);
    }

    #[test]
    fn easter_dates_are_correct() {
        assert_eq!(easter_date(2025), NaiveDate::from_ymd_opt(2025, 4, 20));
        assert_eq!(easter_date(2026), NaiveDate::from_ymd_opt(2026, 4, 5));
        assert_eq!(easter_date(2027), NaiveDate::from_ymd_opt(2027, 3, 28));
        assert_eq!(easter_date(2024), NaiveDate::from_ymd_opt(2024, 3, 31));
    }

    #[test]
    fn orthodox_easter_and_julian_dates_are_correct() {
        assert_eq!(
            orthodox_easter_date(2023),
            NaiveDate::from_ymd_opt(2023, 4, 16)
        );
        assert_eq!(
            orthodox_easter_date(2024),
            NaiveDate::from_ymd_opt(2024, 5, 5)
        );
        assert_eq!(
            orthodox_easter_date(2025),
            NaiveDate::from_ymd_opt(2025, 4, 20)
        );
        assert_eq!(
            orthodox_easter_date(2026),
            NaiveDate::from_ymd_opt(2026, 4, 12)
        );
        assert_eq!(
            orthodox_easter_date(2027),
            NaiveDate::from_ymd_opt(2027, 5, 2)
        );

        // Datas fixas julianas convertidas para o gregoriano.
        assert_eq!(
            julian_to_gregorian(2026, 12, 25),
            NaiveDate::from_ymd_opt(2027, 1, 7)
        );
        assert_eq!(
            julian_to_gregorian(2027, 1, 6),
            NaiveDate::from_ymd_opt(2027, 1, 19)
        );
        assert_eq!(
            julian_to_gregorian(2027, 8, 15),
            NaiveDate::from_ymd_opt(2027, 8, 28)
        );
        assert_eq!(julian_to_gregorian(2027, 2, 30), None);
        assert_eq!(julian_to_gregorian(2027, 13, 1), None);

        let christmas = CalendarRule::JulianAnnual { month: 12, day: 25 };
        assert!(!christmas.is_movable());
        assert_eq!(
            christmas.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 1, 7)
        );
        assert!(christmas.occurs_on(NaiveDate::from_ymd_opt(2027, 1, 7).unwrap()));
        assert_eq!(
            christmas.next_occurrence(NaiveDate::from_ymd_opt(2027, 1, 8).unwrap()),
            NaiveDate::from_ymd_opt(2028, 1, 7)
        );
        let json = serde_json::to_string(&christmas).unwrap();
        assert!(json.contains("\"kind\":\"julian_annual\""));
        assert_eq!(
            serde_json::from_str::<CalendarRule>(&json).unwrap(),
            christmas
        );

        let pascha = CalendarRule::OrthodoxEaster { offset_days: 0 };
        assert!(pascha.is_movable());
        assert_eq!(
            pascha.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 5, 2)
        );
        let ascension = CalendarRule::OrthodoxEaster { offset_days: 39 };
        assert_eq!(
            ascension.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 6, 10)
        );
        let json = serde_json::to_string(&pascha).unwrap();
        assert!(json.contains("\"kind\":\"orthodox_easter\""));
        assert_eq!(serde_json::from_str::<CalendarRule>(&json).unwrap(), pascha);
    }

    #[test]
    fn calendar_event_annual_and_easter_occurrences() {
        let now = dt(2026, 1, 1, 0, 0);
        let christmas = CalendarEvent::new_annual(
            "Natal",
            "Feliz Natal!",
            12,
            25,
            9,
            30,
            None,
            Some("western".into()),
            now,
        );
        assert_eq!(
            christmas.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 12, 25)
        );
        assert!(christmas.occurs_on(NaiveDate::from_ymd_opt(2026, 12, 25).unwrap()));
        assert!(!christmas.occurs_on(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()));
        assert_eq!(
            christmas.next_occurrence(NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()),
            NaiveDate::from_ymd_opt(2027, 12, 25)
        );

        let easter = CalendarEvent::with_easter("Páscoa", "", 0, 9, 0, None, None, now);
        assert_eq!(
            easter.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 4, 5)
        );
        assert_eq!(
            easter.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 3, 28)
        );

        // 29 de fevereiro cai em 28/02 em anos não bissextos.
        let leap = CalendarEvent::new_annual("Bissexto", "", 2, 29, 0, 0, None, None, now);
        assert_eq!(
            leap.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 2, 28)
        );
        assert_eq!(
            leap.date_in_year(2028),
            NaiveDate::from_ymd_opt(2028, 2, 29)
        );
    }

    #[test]
    fn calendar_rule_nth_weekday_and_last_occurrence() {
        // Segundo domingo de maio (Dia das Mães): 10/05/2026 e 09/05/2027.
        let mothers_day = CalendarRule::NthWeekday {
            month: 5,
            weekday: 6,
            nth: 2,
        };
        assert!(mothers_day.is_movable());
        let json = serde_json::to_string(&mothers_day).unwrap();
        assert_eq!(
            serde_json::from_str::<CalendarRule>(&json).unwrap(),
            mothers_day
        );
        assert_eq!(
            mothers_day.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 5, 10)
        );
        assert_eq!(
            mothers_day.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 5, 9)
        );
        // Último domingo de outubro de 2026 = 25/10/2026.
        let last_sunday = CalendarRule::NthWeekday {
            month: 10,
            weekday: 6,
            nth: -1,
        };
        assert_eq!(
            last_sunday.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 10, 25)
        );
        // Quinta quinta-feira de abril de 2026 = 30/04/2026; em novembro de 2025 não existe.
        let fifth_thursday = CalendarRule::NthWeekday {
            month: 4,
            weekday: 3,
            nth: 5,
        };
        assert_eq!(
            fifth_thursday.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 4, 30)
        );
        let fifth_thursday_nov = CalendarRule::NthWeekday {
            month: 11,
            weekday: 3,
            nth: 5,
        };
        assert_eq!(fifth_thursday_nov.date_in_year(2025), None);
        assert!(!CalendarRule::Annual { month: 1, day: 1 }.is_movable());
        assert_eq!(
            CalendarRule::NthWeekday {
                month: 13,
                weekday: 0,
                nth: 1
            }
            .date_in_year(2026),
            None
        );
    }

    #[test]
    fn calendar_event_fires_once_per_year_at_scheduled_time() {
        use chrono::TimeZone;
        let now = dt(2026, 1, 1, 0, 0);
        let mut event = CalendarEvent::new_annual("Natal", "", 12, 25, 9, 0, None, None, now);
        let before = Local.with_ymd_and_hms(2026, 12, 25, 8, 59, 0).unwrap();
        let at = Local.with_ymd_and_hms(2026, 12, 25, 9, 0, 0).unwrap();
        let next_year = Local.with_ymd_and_hms(2027, 12, 25, 9, 0, 0).unwrap();
        assert!(!event.take_due(before));
        assert!(event.take_due(at));
        assert!(!event.take_due(at));
        assert_eq!(event.last_fired_year, Some(2026));
        assert_eq!(event.last_fired_on, NaiveDate::from_ymd_opt(2026, 12, 25));
        assert!(event.take_due(next_year));
        assert_eq!(event.last_fired_year, Some(2027));
        assert_eq!(event.last_fired_on, NaiveDate::from_ymd_opt(2027, 12, 25));
    }

    #[test]
    fn annual_rule_after_date_returns_next_year() {
        // Depois de 27/12/2026, 02/12 deve mostrar a próxima ocorrência em 2027.
        let rule = CalendarRule::Annual { month: 12, day: 2 };
        assert_eq!(
            rule.next_occurrence(NaiveDate::from_ymd_opt(2026, 12, 27).unwrap()),
            NaiveDate::from_ymd_opt(2027, 12, 2)
        );
        assert_eq!(
            rule.next_occurrence(NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()),
            NaiveDate::from_ymd_opt(2026, 12, 2)
        );
    }

    #[test]
    fn calendar_rule_hijri_occurrences_and_serialization() {
        // 1 Ramadan 1448 = 08/02/2027; 1 Ramadan 1449 = 28/01/2028.
        let ramadan = CalendarRule::Hijri { month: 9, day: 1 };
        assert!(ramadan.is_movable());
        let json = serde_json::to_string(&ramadan).unwrap();
        assert!(json.contains("\"kind\":\"hijri\""));
        assert_eq!(
            serde_json::from_str::<CalendarRule>(&json).unwrap(),
            ramadan
        );
        assert_eq!(
            ramadan.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 2, 8)
        );
        assert_eq!(
            ramadan.next_occurrence(NaiveDate::from_ymd_opt(2026, 12, 27).unwrap()),
            NaiveDate::from_ymd_opt(2027, 2, 8)
        );
        assert_eq!(
            ramadan.next_occurrence(NaiveDate::from_ymd_opt(2027, 2, 9).unwrap()),
            NaiveDate::from_ymd_opt(2028, 1, 28)
        );

        // 27 Rajab 1448 = 05/01/2027 e 27 Rajab 1449 = 25/12/2027: duas
        // ocorrências no mesmo ano gregoriano.
        let isra = CalendarEvent::with_hijri(
            "Isra e Miraj",
            "",
            7,
            27,
            9,
            0,
            None,
            Some("islamic".into()),
            dt(2026, 12, 1, 0, 0),
        );
        let first_year = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        let second_year = NaiveDate::from_ymd_opt(2027, 12, 25).unwrap();
        assert_eq!(isra.date_in_year(2027), Some(first_year));
        assert_eq!(isra.next_occurrence(first_year), Some(first_year));
        assert_eq!(
            isra.next_occurrence(NaiveDate::from_ymd_opt(2027, 1, 6).unwrap()),
            Some(second_year)
        );
        assert!(isra.occurs_on(first_year));
        assert!(isra.occurs_on(second_year));

        let mut event = isra;
        use chrono::TimeZone;
        let first_fire = Local.with_ymd_and_hms(2027, 1, 5, 9, 0, 0).unwrap();
        assert!(event.take_due(first_fire));
        assert!(!event.take_due(first_fire));
        assert_eq!(event.last_fired_on, Some(first_year));
        assert_eq!(event.last_fired_year, Some(2027));
        let second_fire = Local.with_ymd_and_hms(2027, 12, 25, 9, 0, 0).unwrap();
        assert!(event.take_due(second_fire));
        assert_eq!(event.last_fired_on, Some(second_year));

        // Dia 30 em mês de 29 dias é ajustado ao último dia real (29 Ramadã).
        let ramadan_30 = CalendarRule::Hijri { month: 9, day: 30 };
        assert_eq!(
            ramadan_30.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 3, 8)
        );
    }

    #[test]
    fn calendar_rule_chinese_lunar_and_qingming_occurrences_and_serialization() {
        let cny = CalendarRule::ChineseLunar { month: 1, day: 1 };
        assert!(cny.is_movable());
        let json = serde_json::to_string(&cny).unwrap();
        assert!(json.contains("\"kind\":\"chinese_lunar\""));
        assert_eq!(serde_json::from_str::<CalendarRule>(&json).unwrap(), cny);
        assert_eq!(cny.date_in_year(2027), NaiveDate::from_ymd_opt(2027, 2, 6));
        assert_eq!(cny.date_in_year(2028), NaiveDate::from_ymd_opt(2028, 1, 26));
        assert_eq!(
            cny.next_occurrence(NaiveDate::from_ymd_opt(2026, 12, 27).unwrap()),
            NaiveDate::from_ymd_opt(2027, 2, 6)
        );
        assert_eq!(
            cny.next_occurrence(NaiveDate::from_ymd_opt(2027, 2, 7).unwrap()),
            NaiveDate::from_ymd_opt(2028, 1, 26)
        );
        assert!(cny.occurs_on(NaiveDate::from_ymd_opt(2027, 2, 6).unwrap()));
        assert!(!cny.occurs_on(NaiveDate::from_ymd_opt(2027, 2, 7).unwrap()));

        // O dia 30 do 12º mês lunar cai no último dia real (29 em 2026):
        // véspera do Ano Novo Chinês de 2027 = 05/02/2027.
        let eve = CalendarRule::ChineseLunar { month: 12, day: 30 };
        assert_eq!(eve.date_in_year(2027), NaiveDate::from_ymd_opt(2027, 2, 5));
        assert_eq!(
            eve.next_occurrence(NaiveDate::from_ymd_opt(2027, 2, 6).unwrap()),
            NaiveDate::from_ymd_opt(2028, 1, 25)
        );
        assert!(eve.occurs_on(NaiveDate::from_ymd_opt(2027, 2, 5).unwrap()));
        assert!(!eve.occurs_on(NaiveDate::from_ymd_opt(2027, 2, 6).unwrap()));

        assert_eq!(
            CalendarRule::ChineseLunar { month: 5, day: 5 }.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 6, 9)
        );
        assert_eq!(
            CalendarRule::ChineseLunar { month: 8, day: 15 }.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 9, 15)
        );
        assert_eq!(
            CalendarRule::ChineseLunar { month: 9, day: 9 }.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 10, 8)
        );

        let qingming = CalendarRule::Qingming;
        assert!(qingming.is_movable());
        let json = serde_json::to_string(&qingming).unwrap();
        assert!(json.contains("\"kind\":\"qingming\""));
        assert_eq!(
            serde_json::from_str::<CalendarRule>(&json).unwrap(),
            qingming
        );
        assert_eq!(
            qingming.date_in_year(2024),
            NaiveDate::from_ymd_opt(2024, 4, 4)
        );
        assert_eq!(
            qingming.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 4, 5)
        );
        assert_eq!(
            qingming.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 4, 5)
        );
        assert_eq!(
            qingming.date_in_year(2028),
            NaiveDate::from_ymd_opt(2028, 4, 4)
        );
        assert_eq!(
            qingming.next_occurrence(NaiveDate::from_ymd_opt(2027, 4, 6).unwrap()),
            NaiveDate::from_ymd_opt(2028, 4, 4)
        );
        assert!(qingming.occurs_on(NaiveDate::from_ymd_opt(2027, 4, 5).unwrap()));
        assert!(!qingming.occurs_on(NaiveDate::from_ymd_opt(2027, 4, 6).unwrap()));

        // O evento lunar dispara uma vez por ocorrência e permite duas
        // ocorrências lunares no mesmo ano gregoriano (a véspera pode cair em
        // janeiro e em dezembro).
        let mut event = CalendarEvent::with_chinese_lunar(
            "Véspera",
            "",
            12,
            30,
            9,
            0,
            None,
            Some("chinese".into()),
            dt(2026, 12, 1, 0, 0),
        );
        use chrono::TimeZone;
        let fire = Local.with_ymd_and_hms(2027, 2, 5, 9, 0, 0).unwrap();
        assert!(event.take_due(fire));
        assert!(!event.take_due(fire));
        assert_eq!(
            event.last_fired_on,
            Some(NaiveDate::from_ymd_opt(2027, 2, 5).unwrap())
        );
        let next_fire = Local.with_ymd_and_hms(2028, 1, 25, 9, 0, 0).unwrap();
        assert!(event.take_due(next_fire));
        assert_eq!(
            event.last_fired_on,
            Some(NaiveDate::from_ymd_opt(2028, 1, 25).unwrap())
        );

        // O dia 30 em mês lunar de 29 dias é ajustado ao último dia real.
        let short_month = CalendarRule::ChineseLunar { month: 12, day: 30 };
        assert_eq!(
            short_month.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 2, 5)
        );

        // Regras inválidas não geram ocorrência.
        assert_eq!(
            CalendarRule::ChineseLunar { month: 13, day: 1 }.date_in_year(2027),
            None
        );
        assert_eq!(
            CalendarRule::ChineseLunar { month: 1, day: 31 }
                .next_occurrence(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()),
            None
        );
    }

    #[test]
    fn store_roundtrip_with_calendar_events() {
        let mut store = Store::default();
        let mut event = CalendarEvent::new_annual(
            "Natal",
            "Feliz Natal!",
            12,
            25,
            9,
            0,
            None,
            Some("western".into()),
            dt(2026, 1, 1, 0, 0),
        );
        event.sound = Some(NotificationSound::Calendar1);
        event.sound_custom = Some("C:\\sounds\\natal.mp3".into());
        store.calendar_events.push(event);
        let json = serde_json::to_string_pretty(&store).unwrap();
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.calendar_events.len(), 1);
        assert_eq!(back.calendar_events[0].title, "Natal");
        assert_eq!(
            back.calendar_events[0].rule,
            CalendarRule::Annual { month: 12, day: 25 }
        );
        assert_eq!(
            back.calendar_events[0].sound,
            Some(NotificationSound::Calendar1)
        );
        assert_eq!(
            back.calendar_events[0].sound_custom.as_deref(),
            Some("C:\\sounds\\natal.mp3")
        );

        // Arquivo antigo, sem calendário, carrega vazio.
        let old: Store =
            serde_json::from_str(r#"{"version":1,"reminders":[],"settings":{}}"#).unwrap();
        assert!(old.calendar_events.is_empty());
        assert!(!old.settings.calendar_seeded);
        assert!(old.notifications_history.is_empty());
        assert!(old.settings.notification_sounds.reminder_custom.is_none());
        assert!(old.settings.notification_sounds.calendar_custom.is_none());
        assert!(old.settings.notification_sounds.free_game_custom.is_none());

        // Evento antigo, sem `last_fired_on`, continua carregando.
        let old_event: CalendarEvent = serde_json::from_str(
            r#"{"id":"00000000-0000-0000-0000-000000000001","title":"Natal","rule":{"kind":"annual","month":12,"day":25},"last_fired_year":2026}"#,
        )
        .unwrap();
        assert_eq!(old_event.last_fired_year, Some(2026));
        assert!(old_event.last_fired_on.is_none());
    }

    #[test]
    fn notification_sounds_have_distinct_category_clips_and_legacy_aliases() {
        assert_eq!(
            NotificationSound::clips(NotificationKind::Reminder).len(),
            4
        );
        assert_eq!(
            NotificationSound::clips(NotificationKind::Calendar).len(),
            4
        );
        assert_eq!(
            NotificationSound::clips(NotificationKind::FreeGame).len(),
            5
        );
        for sound in NotificationSound::REMINDER_CLIPS {
            assert!(sound.belongs_to(NotificationKind::Reminder));
            assert!(!sound.belongs_to(NotificationKind::Calendar));
            assert!(!sound.belongs_to(NotificationKind::FreeGame));
        }
        for sound in NotificationSound::CALENDAR_CLIPS {
            assert!(sound.belongs_to(NotificationKind::Calendar));
            assert!(!sound.belongs_to(NotificationKind::Reminder));
            assert!(!sound.belongs_to(NotificationKind::FreeGame));
        }
        for sound in NotificationSound::FREE_GAME_CLIPS {
            assert!(sound.belongs_to(NotificationKind::FreeGame));
            assert!(!sound.belongs_to(NotificationKind::Reminder));
            assert!(!sound.belongs_to(NotificationKind::Calendar));
        }

        // Configurações antigas (chime/bell/fanfare) migram para o primeiro áudio do tipo certo.
        let legacy: Settings = serde_json::from_str(
            r#"{"notification_sounds":{"reminder":"chime","calendar":"bell","free_game":"fanfare"}}"#,
        )
        .unwrap();
        assert_eq!(
            legacy.notification_sounds.reminder,
            NotificationSound::Reminder1
        );
        assert_eq!(
            legacy.notification_sounds.calendar,
            NotificationSound::Calendar1
        );
        assert_eq!(
            legacy.notification_sounds.free_game,
            NotificationSound::FreeGame1
        );

        // Valores de outro tipo são normalizados ao carregar.
        let mixed: NotificationSounds =
            serde_json::from_str(r#"{"reminder":"bell","calendar":"fanfare","free_game":"chime"}"#)
                .unwrap();
        assert_eq!(mixed.reminder, NotificationSound::Reminder1);
        assert_eq!(mixed.calendar, NotificationSound::Calendar1);
        assert_eq!(mixed.free_game, NotificationSound::FreeGame1);

        let custom: NotificationSounds = serde_json::from_str(
            r#"{"reminder":"reminder3","calendar":"calendar4","free_game":"free_game5"}"#,
        )
        .unwrap();
        assert_eq!(custom.reminder, NotificationSound::Reminder3);
        assert_eq!(custom.calendar, NotificationSound::Calendar4);
        assert_eq!(custom.free_game, NotificationSound::FreeGame5);
    }

    #[test]
    fn notification_volume_defaults_and_clamps() {
        assert_eq!(NotificationSounds::default().volume, 100);

        let legacy: NotificationSounds =
            serde_json::from_str(r#"{"reminder":"reminder1"}"#).unwrap();
        assert_eq!(legacy.volume, 100);

        let custom: NotificationSounds = serde_json::from_str(r#"{"volume":35}"#).unwrap();
        assert_eq!(custom.volume, 35);

        let mut too_loud: NotificationSounds = serde_json::from_str(r#"{"volume":250}"#).unwrap();
        assert_eq!(too_loud.volume, 250);
        too_loud.normalize();
        assert_eq!(too_loud.volume, 100);
    }

    #[test]
    fn calendar_pack_states_default_to_empty() {
        let old: Store =
            serde_json::from_str(r#"{"version":1,"reminders":[],"settings":{}}"#).unwrap();
        assert!(old.settings.disabled_calendar_packs.is_empty());
        assert!(old.settings.removed_calendar_packs.is_empty());

        let stored: Settings = serde_json::from_str(
            r#"{"disabled_calendar_packs":["brazil"],"removed_calendar_packs":["western"]}"#,
        )
        .unwrap();
        assert_eq!(stored.disabled_calendar_packs, vec!["brazil".to_string()]);
        assert_eq!(stored.removed_calendar_packs, vec!["western".to_string()]);
    }

    #[test]
    fn notification_history_caps_and_keeps_newest() {
        let base = dt(2026, 1, 1, 0, 0);
        let mut store = Store::default();
        let total = MAX_NOTIFICATION_HISTORY + 5;
        for index in 0..total {
            store.record_notification(NotificationRecord {
                id: Uuid::new_v4(),
                kind: NotificationKind::Reminder,
                title: format!("n-{index}"),
                body: String::new(),
                occurred_at: base + Duration::minutes(index as i64),
                image_url: None,
                link: None,
            });
        }
        assert_eq!(store.notifications_history.len(), MAX_NOTIFICATION_HISTORY);
        assert_eq!(store.notifications_history.first().unwrap().title, "n-5");
        assert_eq!(
            store.notifications_history.last().unwrap().title,
            format!("n-{}", total - 1)
        );

        let json = serde_json::to_string_pretty(&store).unwrap();
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.notifications_history.len(), MAX_NOTIFICATION_HISTORY);
    }

    #[test]
    fn events_sort_upcoming_and_month_ascending() {
        let base = dt(2026, 1, 1, 0, 0);
        let mut store = Store::default();
        for (title, month, day) in [
            ("Marco", 3, 10),
            ("Janeiro", 1, 20),
            ("Natal", 12, 25),
            ("Junho", 6, 1),
        ] {
            store.calendar_events.push(CalendarEvent::new_annual(
                title, "", month, day, 9, 0, None, None, base,
            ));
        }
        let today = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
        let upcoming: Vec<&str> = store
            .sorted_events_by(today, EventSort::Upcoming)
            .into_iter()
            .map(|event| event.title.as_str())
            .collect();
        assert_eq!(upcoming, ["Natal", "Janeiro", "Marco", "Junho"]);
        let ascending: Vec<&str> = store
            .sorted_events_by(today, EventSort::MonthAscending)
            .into_iter()
            .map(|event| event.title.as_str())
            .collect();
        assert_eq!(ascending, ["Janeiro", "Marco", "Junho", "Natal"]);
    }
}
