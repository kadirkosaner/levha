#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod calendar_view;
mod card_fields;
mod card_links;
mod card_modal;
mod card_sections;
mod command_palette;
mod desktop;
mod dialogs;
mod export;
mod filter;
mod focus;
mod fonts;
mod history;
mod i18n;
mod icons;
mod ics;
mod import_dialog;
mod links;
mod lists;
mod markdown;
mod mini;
mod model;
mod print;
mod quick_parse;
mod reminders;
mod rules;
mod selection;
mod settings;
mod store;
mod summary_view;
mod sync;
mod system;
mod table_view;
mod templates;
mod theme;
mod timeline_view;
mod timelog;
mod trello;
mod update;
mod week_view;
mod welcome;
mod widgets;
mod window;

fn main() -> eframe::Result {
    // Started by an update: the old version is still closing, so wait
    // for it rather than hand over to it.
    let after_update = std::env::args().any(|arg| arg == update::AFTER_UPDATE);
    if desktop::already_running(&store::data_path(), after_update) {
        return Ok(());
    }
    update::remove_old_exe();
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
    let result = eframe::run_native(
        "Levha",
        options,
        Box::new(|cc| Ok(Box::new(app::LevhaApp::new(cc)))),
    );
    // A Windows program has no console, so without this it would just vanish.
    if let Err(error) = &result {
        let text = i18n::fill(i18n::Lang::from_system().strings().cannot_draw, &[error]);
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Levha")
            .set_description(text)
            .show();
    }
    result
}
