// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - inicialização automática (não se aplica ao Android).

pub fn migrate_legacy() {}

pub fn is_enabled() -> bool {
    false
}

pub fn set_enabled(_enabled: bool) -> Result<(), String> {
    Ok(())
}
