//! The first-start window that asks for the interface language, with the
//! computer's language already chosen.
//!
//! Windows is often set to English even where people would rather read
//! another language, so guessing alone isn't enough. Picking a language here
//! also rebuilds the sample board in it, as long as nothing has been changed
//! on that board yet.

use eframe::egui::{self, Align, Id, Layout, RichText, Sense, Stroke, vec2};

use crate::app::LevhaApp;
use crate::i18n::{self, Lang, t};
use crate::model::Board;
use crate::widgets::{accent_button, brand, caption, modal_frame, semibold};

/// Languages side by side, and the size of one: all of them fit the smallest
/// window.
const TILES: usize = 4;
const TILE: egui::Vec2 = vec2(152.0, 32.0);

impl LevhaApp {
    /// Returns false once the window should close.
    pub(crate) fn welcome_modal(&mut self, ctx: &egui::Context, choice: &mut Lang) -> bool {
        let p = self.palette;
        let mut picked = None;
        let mut done = false;
        let response = egui::Modal::new(Id::unique("welcome"))
            .frame(modal_frame(p, 28))
            .show(ctx, |ui| {
                ui.set_width(TILES as f32 * (TILE.x + 6.0) - 6.0);
                brand(ui, p);
                ui.add_space(14.0);
                ui.label(
                    RichText::new(t().welcome_title)
                        .font(semibold(20.0))
                        .color(p.ink),
                );
                caption(ui, t().welcome_body, p);
                ui.add_space(14.0);
                egui::Grid::new("welcome-languages")
                    .num_columns(TILES)
                    .spacing(vec2(6.0, 6.0))
                    .show(ui, |ui| {
                        for (index, lang) in Lang::ALL.into_iter().enumerate() {
                            if language_tile(ui, lang, lang == *choice, p).clicked() {
                                picked = Some(lang);
                            }
                            if index % TILES == TILES - 1 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(18.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                    if accent_button(ui, t().continue_button, p).clicked() || enter {
                        done = true;
                    }
                });
            });

        // Show the window in the language as soon as it is picked.
        if let Some(lang) = picked {
            *choice = lang;
            self.preview_language(ctx, lang);
        }
        if done || response.should_close() {
            self.finish_welcome(ctx, *choice);
            return false;
        }
        true
    }

    fn preview_language(&mut self, ctx: &egui::Context, lang: Lang) {
        let fonts_differ = lang.is_cjk() || i18n::current().is_cjk();
        i18n::set(lang);
        if fonts_differ {
            crate::fonts::install(ctx, lang);
        }
    }

    fn finish_welcome(&mut self, ctx: &egui::Context, lang: Lang) {
        let rebuild = self.untouched_sample && self.sample_language != lang;
        self.preview_language(ctx, lang);
        self.set_language(ctx, lang);
        if rebuild {
            // Not an edit the person made, so it isn't kept for undo.
            self.board = Board::sample(crate::store::now_unix());
            self.reset_history();
            self.touch();
        }
    }
}

fn language_tile(
    ui: &mut egui::Ui,
    lang: Lang,
    selected: bool,
    p: crate::theme::Palette,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(TILE, Sense::click());
    let fill = if selected {
        p.accent
    } else if response.hovered() {
        p.hover
    } else {
        p.card
    };
    let text = if selected { p.on_accent } else { p.ink };
    ui.painter().rect_filled(rect, 8, fill);
    if !selected {
        ui.painter()
            .rect_stroke(rect, 8, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    }
    ui.painter().text(
        rect.left_center() + vec2(12.0, 0.0),
        egui::Align2::LEFT_CENTER,
        lang.native_name(),
        if selected {
            semibold(13.5)
        } else {
            egui::FontId::proportional(13.5)
        },
        text,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
