// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - instância única (o Android já garante uma única Activity por tarefa).

use std::sync::mpsc::Sender;

use uuid::Uuid;

use crate::notify::NotifyAction;

pub fn parse_command(raw: &str) -> Option<NotifyAction> {
    let trimmed = raw.trim().trim_matches('"');
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("reminders-check://")
        .or_else(|| lower.strip_prefix("reminders-check:"))
        .unwrap_or(&lower);
    let rest = rest.trim().trim_matches('/');
    if rest == "open" {
        return Some(NotifyAction::Open);
    }
    rest.strip_prefix("check/")
        .or_else(|| rest.strip_prefix("check:"))
        .and_then(|id| Uuid::parse_str(id.trim().trim_matches('/')).ok())
        .map(NotifyAction::Check)
}

pub fn forward(_action: &NotifyAction) -> bool {
    false
}

pub fn start_listener(_action_tx: Sender<NotifyAction>, _ctx: egui::Context) {}
