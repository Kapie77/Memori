// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    let target_is_windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    #[cfg(windows)]
    if target_is_windows {
        if std::path::Path::new("assets/icon.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "Memori");
            res.set("FileDescription", "Memori - never miss what matters");
            res.set(
                "LegalCopyright",
                "Copyright (C) 2026 Kapie77 - GPL-3.0-or-later",
            );
            if let Err(err) = res.compile() {
                println!("cargo:warning=falha ao compilar recursos do Windows: {err}");
            }
        }
    }
}
