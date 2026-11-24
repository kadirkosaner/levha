//! The window that previews a Trello board before importing it.

use eframe::egui::{self, Align, Id, Layout, RichText, ScrollArea, vec2};

use crate::app::{Dialog, LevhaApp};
use crate::i18n::{fill, t};
use crate::trello::{self, Plan};
use crate::widgets::{accent_button, caption, heading, modal_frame, quiet_button, semibold};

pub(crate) struct ImportState {
    /// The file name, shown so the person can tell they picked the right one.
    pub file: String,
    /// Taken out when the import runs.
    pub plan: Option<Plan>,
    pub include_archived: bool,
}

impl LevhaApp {
    /// Asks for a Trello export and opens the preview, or says why it can't.
    pub(crate) fn start_import(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Trello JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        let plan = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| trello::read(&text).ok());
        match plan {
            Some(plan) => {
                self.dialog = Dialog::Import(Box::new(ImportState {
                    file: path
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    plan: Some(plan),
                    include_archived: false,
                }));
            }
            None => self.note(ctx, t().import_failed),
        }
    }

    /// Returns false once the window should close.
    pub(crate) fn import_modal(&mut self, ctx: &egui::Context, state: &mut ImportState) -> bool {
        let p = self.palette;
        let Some(plan) = state.plan.as_ref() else {
            return false;
        };
        let mut run = false;
        let mut cancel = false;
        let response = egui::Modal::new(Id::unique("import-trello"))
            .frame(modal_frame(p, 24))
            .show(ctx, |ui| {
                ui.set_width(500.0);
                heading(ui, t().import_title, p);
                caption(ui, &state.file, p);
                ui.add_space(10.0);
                ui.label(RichText::new(&plan.name).font(semibold(18.0)).color(p.ink));
                ui.add_space(8.0);

                let counts = [
                    plan.list_summary().len(),
                    plan.card_count(),
                    plan.check_item_count(),
                    plan.comment_count(),
                ];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (count, name) in counts.iter().zip(t().import_stats) {
                        egui::Frame::new()
                            .fill(p.hover)
                            .corner_radius(8)
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(95.0);
                                ui.label(
                                    RichText::new(count.to_string())
                                        .font(semibold(20.0))
                                        .color(p.ink),
                                );
                                caption(ui, name, p);
                            });
                    }
                });
                ui.add_space(10.0);

                ScrollArea::vertical()
                    .max_height(170.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (name, cards) in plan.list_summary() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(name).size(13.0).color(p.ink));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    // Clear of the scroll bar.
                                    ui.add_space(14.0);
                                    ui.label(
                                        RichText::new(cards.to_string())
                                            .size(12.5)
                                            .color(p.text_secondary),
                                    );
                                });
                            });
                            ui.separator();
                        }
                    });

                let archived = plan.archived_count();
                if archived > 0 {
                    ui.add_space(4.0);
                    ui.checkbox(
                        &mut state.include_archived,
                        fill(t().import_archived, &[&archived]),
                    );
                }
                ui.add_space(8.0);
                caption(ui, t().import_hint, p);
                ui.add_space(14.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                    if accent_button(ui, &fill(t().import_button, &[&plan.card_count()]), p)
                        .clicked()
                    {
                        run = true;
                    }
                    if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                        cancel = true;
                    }
                });
            });

        if run && let Some(plan) = state.plan.take() {
            let name = plan.name.clone();
            let id = plan.import(&mut self.board, state.include_archived);
            self.show_new_project(id);
            self.touch();
            self.note(ctx, fill(t().import_done, &[&name]));
            return false;
        }
        !(cancel || response.should_close())
    }
}
