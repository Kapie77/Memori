// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - execução em segundo plano no Android: dispara notificações de
// lembretes e eventos do calendário quando o app não está em primeiro plano
// e mantém o próximo alarme agendado.

use chrono::{Datelike, Local, TimeZone, Utc};
use uuid::Uuid;

use crate::android;
use crate::i18n::Tr;
use crate::model::{NotificationKind, NotificationRecord, NotificationSound, Store};
use crate::remote;

const FOREGROUND_RETRY_MS: i64 = 10_000;

enum RemoteJob {
    Telegram(crate::model::TelegramSettings, String),
    Discord(crate::model::DiscordSettings, String),
}

/// Chamado pelo alarme do Android (Receiver). Executa a lógica de disparo em
/// segundo plano e reagenda o próximo alarme.
pub fn on_alarm() {
    if android::is_app_foreground() {
        android::schedule_alarm(now_millis() + FOREGROUND_RETRY_MS);
        return;
    }

    let data_path = crate::storage::data_file();
    let crate::storage::LoadOutcome { mut store, .. } = crate::storage::load(&data_path);

    let delivery = store.settings.notification_delivery;
    if !delivery.includes_system() {
        android::schedule_alarm(0);
        return;
    }

    let tr = store.settings.language.tr();
    let date_format = store.settings.date_format;
    let time_format = store.settings.time_format;
    let sounds = store.settings.notification_sounds.clone();
    let remote_settings = store.settings.remote.clone();
    let now = Utc::now();
    let now_local = Local::now();

    let mut changed = false;
    let mut resolved_sound: Option<(NotificationSound, Option<String>)> = None;
    let mut remote_jobs: Vec<RemoteJob> = Vec::new();
    let mut records: Vec<NotificationRecord> = Vec::new();

    // Lembretes
    let reminder_sound = (sounds.reminder, sounds.reminder_custom.clone());
    for reminder in &mut store.reminders {
        let Some(seq) = reminder.take_due_notification(now) else {
            continue;
        };
        changed = true;
        if resolved_sound.is_none() {
            resolved_sound = Some(reminder_sound.clone());
        }
        let total = reminder.notifications_per_cycle();
        let due = reminder.next_due();
        let due_text = tr.format_local_full_with(due, date_format, time_format);
        let body = tr.due_body(&due_text, seq, total);
        let title = reminder.title.clone();
        let notes = reminder.notes.clone();
        let link = reminder.link.clone();

        android::notify_reminder(
            &reminder.id.to_string(),
            &title,
            &body,
            tr.toast_done,
            tr.toast_open,
            true,
        );

        let history_body = if notes.trim().is_empty() {
            body.clone()
        } else {
            format!("{body}\n{notes}")
        };
        let history_link = if link.trim().is_empty() {
            None
        } else {
            Some(link.clone())
        };
        records.push(NotificationRecord {
            id: Uuid::new_v4(),
            kind: NotificationKind::Reminder,
            title: title.clone(),
            body: history_body,
            occurred_at: now,
            image_url: None,
            link: history_link,
        });

        let mut text = format!("⏰ {title}\n\n{body}");
        if !notes.is_empty() {
            text.push_str("\n\n");
            text.push_str(&notes);
        }
        if !link.is_empty() {
            text.push_str("\n\n🔗 ");
            text.push_str(&link);
        }
        if remote_settings.telegram.is_ready() {
            remote_jobs.push(RemoteJob::Telegram(
                remote_settings.telegram.clone(),
                text.clone(),
            ));
        }
        if remote_settings.discord.is_ready() {
            remote_jobs.push(RemoteJob::Discord(remote_settings.discord.clone(), text));
        }
    }

    // Eventos do calendário
    for event in &mut store.calendar_events {
        if !event.take_due(now_local) {
            continue;
        }
        changed = true;
        let (sound, custom) = resolve_event_sound(event, &tr, &sounds);
        if resolved_sound.is_none() {
            resolved_sound = Some((sound, custom));
        }
        let body = if event.description.is_empty() {
            tr.popup_calendar_badge.to_string()
        } else {
            event.description.clone()
        };
        let title = event.title.clone();
        let image = event.image.clone();
        android::notify_reminder(
            &Uuid::new_v4().to_string(),
            &title,
            &body,
            tr.toast_done,
            tr.toast_open,
            false,
        );
        records.push(NotificationRecord {
            id: Uuid::new_v4(),
            kind: NotificationKind::Calendar,
            title,
            body,
            occurred_at: now,
            image_url: image,
            link: None,
        });
    }

    for record in records {
        store.record_notification(record);
    }
    if changed {
        let _ = crate::storage::save(&data_path, &store);
    }
    if let Some((sound, custom)) = resolved_sound {
        crate::notify::play_sound(sound, custom.as_deref(), sounds.volume);
    }
    for job in remote_jobs {
        spawn_remote(job);
    }
    reschedule(&store);
}

fn resolve_event_sound(
    event: &crate::model::CalendarEvent,
    _tr: &Tr,
    sounds: &crate::model::NotificationSounds,
) -> (NotificationSound, Option<String>) {
    let custom = event
        .sound_custom
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(str::to_string);
    match (event.sound, custom) {
        (sound, Some(custom)) => (
            sound
                .unwrap_or(sounds.calendar)
                .normalized_for(NotificationKind::Calendar),
            Some(custom),
        ),
        (Some(sound), None) => (sound.normalized_for(NotificationKind::Calendar), None),
        (None, None) => (sounds.calendar, sounds.calendar_custom.clone()),
    }
}

fn spawn_remote(job: RemoteJob) {
    let sent = std::thread::Builder::new()
        .name("memori-background-remote".to_string())
        .spawn(move || match job {
            RemoteJob::Telegram(settings, text) => {
                let _ = remote::send_telegram(&settings, &text);
            }
            RemoteJob::Discord(settings, text) => {
                let _ = remote::send_discord(&settings, &text);
            }
        });
    let _ = sent;
}

fn now_millis() -> i64 {
    Utc::now().timestamp_millis()
}

/// Reagenda (ou cancela) o próximo alarme conforme o estado atual do app.
pub fn reschedule(store: &Store) {
    if !store.settings.notification_delivery.includes_system() {
        android::schedule_alarm(0);
        return;
    }
    match next_trigger_millis(store, Local::now()) {
        Some(millis) => android::schedule_alarm(millis),
        None => android::schedule_alarm(0),
    }
}

/// Calcula o próximo horário absoluto (epoch em milissegundos) em que algum
/// lembrete ou evento precisa disparar uma notificação.
fn next_trigger_millis(store: &Store, now_local: chrono::DateTime<Local>) -> Option<i64> {
    let now_utc = now_local.with_timezone(&Utc);
    let mut earliest: Option<i64> = None;
    let mut consider = |millis: i64| {
        earliest = Some(match earliest {
            Some(current) => current.min(millis),
            None => millis,
        });
    };

    for reminder in &store.reminders {
        if !reminder.active || reminder.is_completed() {
            continue;
        }
        let when = if let Some(at) = reminder.next_notification_at {
            Some(at)
        } else if reminder.notified == 0 {
            Some(reminder.next_due())
        } else {
            None
        };
        if let Some(at) = when {
            let millis = at.timestamp_millis().max(now_utc.timestamp_millis());
            consider(millis);
        }
    }

    let today = now_local.date_naive();
    for event in &store.calendar_events {
        for offset in 0..=8 {
            let year = today.year() + offset;
            if event.last_fired_year == Some(year) {
                continue;
            }
            let Some(date) = event.date_in_year(year) else {
                continue;
            };
            let Some(naive) = date.and_hms_opt(event.hour.min(23), event.minute.min(59), 0) else {
                continue;
            };
            let Some(local) = Local.from_local_datetime(&naive).earliest() else {
                continue;
            };
            if local < now_local {
                if date == today {
                    consider(now_utc.timestamp_millis());
                    break;
                }
                continue;
            }
            consider(local.timestamp_millis());
            break;
        }
    }

    earliest
}
