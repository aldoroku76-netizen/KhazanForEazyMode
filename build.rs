fn main() {
    #[cfg(windows)]
    {
        let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
        if target_env == "gnu" {
            if let Ok(out_dir) = std::env::var("OUT_DIR") {
                let out = std::path::PathBuf::from(out_dir);
                let icon_dest = out.join("icon.ico");
                if std::fs::copy("assets/icon.ico", &icon_dest).is_ok() {
                    let rc_path = out.join("app.rc");
                    let obj_path = out.join("app_res.o");
                    let rc_body = "1 ICON \"icon.ico\"\n";
                    if std::fs::write(&rc_path, rc_body).is_ok() {
                        let status = std::process::Command::new("windres")
                            .current_dir(&out)
                            .args(["-i", "app.rc", "-o", "app_res.o", "-O", "coff"])
                            .status();
                        if matches!(status, Ok(s) if s.success()) {
                            println!("cargo:rustc-link-arg={}", obj_path.display());
                            println!("cargo:rerun-if-changed=assets/icon.ico");
                            return;
                        }
                    }
                }
            }
        }

        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "KhazanForEazyMode");
        res.set(
            "FileDescription",
            "Unofficial Single-Player Accessibility Trainer for The First Berserker: Khazan",
        );
        res.set("LegalCopyright", "Copyright (c) 2026 Timotius");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon resource: {err}");
        }
    }
}
