//! Small modal windows: text entry, confirm and the empty board.

use eframe::egui::{self, Align, Id, Key, Layout, Margin, RichText, TextEdit};

use crate::app::Dialog;
use crate::i18n::t;
use crate::theme::Palette;
use crate::widgets::{accent_button, danger_button, modal_frame, overline, quiet_button, semibold};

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
    let id = Id::unique(("text-modal", title));
    // Not shown in the frame before this one: it has just been opened.
    let frame = ctx.cumulative_frame_nr();
    let last = ctx.data_mut(|data| data.get_temp::<u64>(id));
    let opened = last.is_none_or(|last| last + 1 < frame);
    ctx.data_mut(|data| data.insert_temp(id, frame));
    let response = egui::Modal::new(id)
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(18.0)).color(p.ink));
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
            if opened {
                // What is there already is selected, ready to be typed over.
                let mut state = TextEdit::load_state(ui.ctx(), response.id).unwrap_or_default();
                let all = egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(value.chars().count()),
                );
                state.cursor.set_char_range(Some(all));
                // Ctrl+Z must not bring back the name of something else.
                state.clear_undoer();
                state.store(ui.ctx(), response.id);
            }
            let submit = ui.input(|input| input.key_pressed(Key::Enter));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let ready = !value.trim().is_empty();
                let button = ui
                    .add_enabled_ui(ready, |ui| accent_button(ui, confirm, p))
                    .inner;
                if ready && (button.clicked() || submit) {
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
                    .font(semibold(18.0))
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
            ui.label(RichText::new(title).font(semibold(18.0)).color(p.ink));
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
                template: None,
            };
        }
    });
}
