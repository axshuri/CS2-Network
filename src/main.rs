#![windows_subsystem = "windows"]
mod activity_logger;
mod asn_lookup;
mod compare;
mod dashboard_components;
mod discovery;
mod dns;
mod export;
mod firewall;
mod geoip_service;
mod ip_classifier;
mod progress_manager;
mod relay_summary;
mod route;
mod route_analyzer_ui;
mod store;
mod ui;
mod ui_theme;
use anyhow::{Context, Result};
use std::path::PathBuf;
fn folder() -> Result<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA unavailable")?)
        .join("CS2NetworkIntelligence");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}
fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
fn alert(text: &str) {
    use windows::{
        core::{w, PCWSTR},
        Win32::{Foundation::HWND, UI::WindowsAndMessaging::*},
    };
    let buf: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            HWND::default(),
            PCWSTR(buf.as_ptr()),
            w!("CS2 Network Intelligence"),
            MB_OK,
        );
    }
}
fn start() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    if mode.as_deref() == Some("--startup-check") {
        return ui::startup_check();
    }
    if mode.as_deref() == Some("--firewall") {
        firewall::elevated(&args.next().context("Missing plan ID")?)?;
        alert("Operation complete. Inspect the rule inventory again. Connectivity remains inconclusive.");
        return Ok(());
    }
    let app = ui::App::new()?;
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1250., 810.])
            .with_min_inner_size([780., 530.]),
        ..Default::default()
    };
    eframe::run_native(
        "CS2 Network Intelligence",
        options,
        Box::new(move |_| Ok(Box::new(app))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
fn main() {
    if let Err(e) = start() {
        if !std::env::args().any(|a| a == "--startup-check") {
            alert(&format!("{e:#}"));
        }
        std::process::exit(1)
    }
}
