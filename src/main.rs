#![windows_subsystem = "windows"]
mod download;
mod model;
mod portable;
mod tools;
mod ui;
mod window;

use anyhow::{Context, Result};
use std::env;

fn app() -> Result<()> {
    let arg = env::args().nth(1);
    if matches!(arg.as_deref(), Some("--version" | "-v")) {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let exe = env::current_exe()?;
    let root = exe.parent().context("Thiếu thư mục ứng dụng.")?.to_owned();
    match arg.as_deref() {
        Some("--prepare-tools") => {
            tools::engine(
                &root,
                &tools::Transfer {
                    stop: &Default::default(),
                    note: &|s| println!("{s}"),
                },
            )?;
            return Ok(());
        }
        Some("--register") => {
            tools::register(&exe)?;
            tools::extension(&root)?;
            return Ok(());
        }
        _ => {}
    }
    let initial = match arg.as_deref() {
        Some("--update-failed") => {
            ui::Launch::InvalidLink("Cập nhật thất bại. Đã giữ lại bản cũ.".into())
        }
        Some("--after-update") => ui::Launch::Updated,
        Some("--uninstall") => ui::Launch::Uninstall,
        Some(value) => match model::youtube_url(value) {
            Ok(url) => ui::Launch::Download(Some(url)),
            Err(e) => ui::Launch::InvalidLink(e.to_string()),
        },
        None => ui::Launch::Download(None),
    };
    let icon = image::load_from_memory_with_format(
        include_bytes!("../app/icon_Youtube.ico"),
        image::ImageFormat::Ico,
    )?
    .into_rgba8();
    window::run(root, initial, icon)
}
fn main() {
    if let Err(e) = app() {
        eprintln!("{e:#}");
        if !env::args().nth(1).is_some_and(|s| s.starts_with("--")) {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("YouTube Downloader")
                .set_description(format!("{e:#}"))
                .show();
        }
        std::process::exit(1);
    }
}
