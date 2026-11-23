#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod card_modal;
mod command_palette;
mod filter;
mod history;
mod i18n;
mod icons;
mod model;
mod settings;
mod store;
mod theme;
mod widgets;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([880.0, 620.0])
            .with_title("Levha"),
        ..Default::default()
    };
    eframe::run_native(
        "Levha",
        options,
        Box::new(|cc| Ok(Box::new(app::LevhaApp::new(cc)))),
    )
}
