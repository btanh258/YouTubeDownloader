#![windows_subsystem = "windows"]
mod bridge;
mod browser;
mod download;
mod http;
mod model;
mod portable;
mod tools;
mod ui;
mod window;

use anyhow::Result;
use std::env;

fn app() -> Result<()> {
    let arg = env::args().nth(1);
    if matches!(arg.as_deref(), Some("--version" | "-v")) {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let exe = env::current_exe()?;
    let root = portable::data_dir()?;
    portable::finish_update(&exe, &root);
    match arg.as_deref() {
        Some("--export-extension") => {
            tools::extension(&root)?;
            return Ok(());
        }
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
    let mut launch_lock = None;
    if !matches!(arg.as_deref(), Some("--after-update" | "--uninstall")) {
        launch_lock = Some(bridge::launch_lock(&root)?);
        if bridge::forward(&root, arg.as_deref().unwrap_or("ytdl://open/"))? {
            return Ok(());
        }
    }
    if root.join("extension/manifest.json").is_file() {
        tools::extension(&root)?;
    }
    let initial = match arg.as_deref() {
        Some("--after-update") => ui::Launch::Updated,
        Some("--uninstall") => ui::Launch::Uninstall,
        Some(value) => match browser::parse(&root, value) {
            Ok(req) => ui::Launch::Browser(req),
            Err(e) => ui::Launch::InvalidLink(e.to_string()),
        },
        None => ui::Launch::Download(None),
    };
    let icon = image::load_from_memory_with_format(
        include_bytes!("../extension/icon-128.png"),
        image::ImageFormat::Png,
    )?
    .into_rgba8();
    window::run(root, initial, icon, launch_lock)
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
