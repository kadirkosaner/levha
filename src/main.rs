#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod calendar_view;
mod card_modal;
mod card_sections;
mod command_palette;
mod desktop;
mod dialogs;
mod export;
mod filter;
mod fonts;
mod history;
mod i18n;
mod icons;
mod import_dialog;
mod markdown;
mod model;
mod reminders;
mod selection;
mod settings;
mod store;
mod summary_view;
mod sync;
mod system;
mod table_view;
mod templates;
mod theme;
mod trello;
mod update;
mod welcome;
mod widgets;

fn main() -> eframe::Result {
    if desktop::already_running(&store::data_path()) {
        return Ok(());
    }
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 820.0])
        .with_min_inner_size([880.0, 620.0])
        .with_title("Levha")
        .with_app_id("levha");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/levha.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Levha",
        options,
        Box::new(|cc| Ok(Box::new(app::LevhaApp::new(cc)))),
    )
}
