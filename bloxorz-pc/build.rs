// SPDX-License-Identifier: GPL-3.0-or-later
// Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(target_os = "windows")]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Bloxorz PC Port");
        res.set("FileDescription", "Bloxorz Native PC Port (Recomp)");
        res.set("CompanyName", "Oficina-do-Berg");
        res.set("LegalCopyright", "Port (C) 2026 Oficina-do-Berg — GPL-3.0-or-later");
        res.set("OriginalFilename", "Bloxorz.exe");
        res.set("Comments", "https://github.com/Oficina-do-Berg/Bloxorz-Port");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Could not embed Windows icon resource: {e}");
        }
    }
}
