#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod domain;
mod services;
mod ui;

use eframe::egui;
use services::{AppSettings, BackgroundRuntime, SharedState, StorageService};
use ui::{icons::build_app_icon, MrTypistApp};

fn main() -> eframe::Result<()> {
    let start_minimized = std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));

    let settings = AppSettings::load();
    let storage = StorageService::new(None);
    let shared = SharedState::new(settings, storage);
    let runtime = BackgroundRuntime::start(std::sync::Arc::clone(&shared));

    let viewport = egui::ViewportBuilder::default()
        .with_title("MrTypist")
        .with_inner_size([980.0, 660.0])
        .with_min_inner_size([800.0, 540.0])
        .with_visible(!start_minimized)
        .with_icon(build_app_icon());

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let shared_for_app = std::sync::Arc::clone(&shared);
    let res = eframe::run_native(
        "MrTypist",
        options,
        Box::new(move |cc| Ok(Box::new(MrTypistApp::new(shared_for_app, cc, start_minimized)))),
    );

    runtime.shutdown();
    res
}
