//! Export the board as a Levha JSON file, and restore one from disk.

use chrono::Local;
use eframe::egui;

use crate::app::LevhaApp;
use crate::i18n::t;
use crate::store;

impl LevhaApp {
    /// Asks where to put a copy of the board and settings, then writes it.
    pub(crate) fn start_export(&mut self, ctx: &egui::Context) {
        let today = Local::now().date_naive();
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Levha JSON", &["json"])
            .set_file_name(store::export_file_name(today))
            .save_file()
        else {
            return;
        };
        let text = match store::save(&path, &self.board, self.prefs) {
            Ok(()) => t().export_done,
            Err(_) => t().export_failed,
        };
        self.note(ctx, text);
    }

    /// Asks for a Levha JSON file and replaces the board with it. Ctrl+Z undoes.
    /// Returns true when the board was replaced, so settings can close.
    pub(crate) fn start_restore_file(&mut self, ctx: &egui::Context) -> bool {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Levha JSON", &["json"])
            .pick_file()
        else {
            return false;
        };
        match store::read_backup(&path) {
            Some(board) => {
                self.replace_board(board);
                // A backup taken with 1.6+ may have a sibling `-files` folder.
                let _ = store::restore_attachments(&self.path, &path);
                self.note(ctx, t().restored_backup);
                true
            }
            None => {
                self.note(ctx, t().backup_unreadable);
                false
            }
        }
    }
}
