//! Small modal windows: text entry, confirm, shortcuts and the empty board.

use eframe::egui::{self, Align, Frame, Id, Key, Layout, Margin, RichText, Stroke, TextEdit, vec2};

use crate::app::Dialog;
use crate::i18n::t;
use crate::theme::Palette;
use crate::widgets::{
    accent_button, danger_button, medium, modal_frame, overline, quiet_button, semibold,
};

pub(crate) enum Outcome {
    Open,
    Close,
    Confirm,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn text_modal(
    ctx: &egui::Context,
    p: Palette,
    title: &str,
    description: &str,
    label: &str,
    hint: &str,
    value: &mut String,
    confirm: &str,
) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique(("text-modal", title)))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(17.0)).color(p.ink));
            if !description.is_empty() {
                ui.label(
                    RichText::new(description)
                        .size(13.0)
                        .color(p.text_secondary),
                );
            }
            ui.add_space(6.0);
            overline(ui, label, p);
            let response = ui.add(
                TextEdit::singleline(value)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(10, 8)),
            );
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            let submit = ui.input(|input| input.key_pressed(Key::Enter));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if (accent_button(ui, confirm, p).clicked() || submit) && !value.trim().is_empty() {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

pub(crate) fn limit_modal(ctx: &egui::Context, p: Palette, value: &mut String) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique("limit-modal"))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(
                RichText::new(t().card_limit)
                    .font(semibold(17.0))
                    .color(p.ink),
            );
            ui.label(
                RichText::new(t().card_limit_body)
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(6.0);
            let response = ui.add(
                TextEdit::singleline(value)
                    .hint_text(t().card_limit_example)
                    .desired_width(120.0)
                    .margin(Margin::symmetric(10, 8)),
            );
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            let submit = ui.input(|input| input.key_pressed(Key::Enter));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if accent_button(ui, t().save, p).clicked() || submit {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

pub(crate) fn confirm_modal(
    ctx: &egui::Context,
    p: Palette,
    title: &str,
    description: &str,
    confirm: &str,
) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique(("confirm-modal", title)))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(17.0)).color(p.ink));
            ui.label(
                RichText::new(description)
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if danger_button(ui, confirm, p).clicked() {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

/// Returns false once the window should close.
pub(crate) fn shortcuts_modal(ctx: &egui::Context, p: Palette) -> bool {
    let mut keep = true;
    let rows = t().shortcuts;
    let response = egui::Modal::new(Id::unique("shortcuts"))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(
                RichText::new(t().shortcuts_title)
                    .font(semibold(18.0))
                    .color(p.ink),
            );
            ui.add_space(10.0);
            egui::Grid::new("shortcut-grid")
                .num_columns(2)
                .spacing(vec2(18.0, 8.0))
                .show(ui, |ui| {
                    for (keys, what) in rows {
                        Frame::new()
                            .fill(p.chip)
                            .stroke(Stroke::new(1.0, p.line))
                            .corner_radius(4)
                            .inner_margin(Margin::symmetric(6, 1))
                            .show(ui, |ui| {
                                ui.label(RichText::new(keys).font(medium(12.0)).color(p.ink));
                            });
                        ui.label(RichText::new(what).size(13.0).color(p.text_secondary));
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.label(
                RichText::new(t().shortcuts_note)
                    .size(12.0)
                    .color(p.text_tertiary),
            );
            ui.add_space(6.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if accent_button(ui, t().close, p).clicked() {
                    keep = false;
                }
            });
        });
    if response.should_close() {
        keep = false;
    }
    keep
}

pub(crate) fn empty_state(ui: &mut egui::Ui, dialog: &mut Dialog, p: Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(120.0);
        ui.label(
            RichText::new(t().first_project)
                .font(semibold(22.0))
                .color(p.ink),
        );
        ui.add_space(6.0);
        ui.label(RichText::new(t().first_project_body).color(p.text_secondary));
        ui.add_space(14.0);
        if accent_button(ui, t().create_project, p).clicked() {
            *dialog = Dialog::NewProject {
                name: String::new(),
            };
        }
    });
}
