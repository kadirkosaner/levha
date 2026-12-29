//! Project settings: everything about one project in one window — its
//! name and colour, the board ground, labels, custom fields, the archive,
//! and deleting it.

use super::*;
use crate::card_fields::{self, FieldEdit, FieldOp};
use crate::card_modal::color_grid;
use crate::widgets::danger_button;

pub(crate) struct ProjectSettings {
    id: u64,
    name: String,
    label_edit: Option<LabelEdit>,
    field_edit: Option<FieldEdit>,
}

enum Ask {
    Rename(String),
    Color(u8),
    Ground(u8),
    SaveLabel {
        id: Option<u64>,
        name: String,
        color: u8,
    },
    DeleteLabel(u64),
    Field(FieldOp),
    Archive,
    Delete,
}

impl LevhaApp {
    pub(crate) fn open_project_settings(&mut self, id: u64) {
        let Some(project) = self.board.projects.get(&id) else {
            return;
        };
        self.dialog = Dialog::ProjectSettings(Box::new(ProjectSettings {
            id,
            name: project.name.clone(),
            label_edit: None,
            field_edit: None,
        }));
    }

    /// Returns false once the window should close.
    pub(super) fn project_settings_modal(
        &mut self,
        ctx: &egui::Context,
        state: &mut ProjectSettings,
    ) -> bool {
        let p = self.palette;
        let Some(project) = self.board.projects.get(&state.id) else {
            return false;
        };
        let color = project.color_index();
        let ground = project.ground;
        let labels = project.labels.clone();
        let fields = project.fields.clone();
        let archived = project.archived.len();
        let mut asks: Vec<Ask> = Vec::new();
        let mut keep = true;
        let max_height = (ctx.content_rect().height() - 140.0).max(300.0);

        let response = egui::Modal::new(Id::unique(("project-settings", state.id)))
            .frame(modal_frame(p, 24))
            .show(ctx, |ui| {
                ui.set_width(460.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t().project_settings)
                            .font(semibold(18.0))
                            .color(p.ink),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if quiet_icon(ui, icons::CLOSE, p).clicked() {
                            keep = false;
                        }
                    });
                });
                ui.add_space(8.0);
                ScrollArea::vertical()
                    .max_height(max_height)
                    .min_scrolled_height(max_height.min(620.0))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        overline(ui, t().project_name, p);
                        let field = ui.add(
                            TextEdit::singleline(&mut state.name)
                                .desired_width(f32::INFINITY)
                                .margin(Margin::symmetric(10, 6)),
                        );
                        if field.lost_focus() || (field.changed() && !field.has_focus()) {
                            asks.push(Ask::Rename(state.name.clone()));
                        }
                        ui.add_space(10.0);
                        overline(ui, t().project_color, p);
                        color_grid(ui, Some(color), p, |pick| asks.push(Ask::Color(pick)));
                        ui.add_space(14.0);

                        overline(ui, t().board_ground, p);
                        ui.horizontal_wrapped(|ui| {
                            for index in 0..BACKGROUND_COUNT {
                                if ground_swatch(ui, index, p, vec2(52.0, 36.0), index == ground)
                                    .clicked()
                                {
                                    asks.push(Ask::Ground(index));
                                }
                            }
                        });
                        ui.add_space(14.0);

                        overline(ui, t().labels, p);
                        label_section(ui, &mut state.label_edit, &labels, p, &mut asks);
                        ui.add_space(14.0);

                        overline(ui, t().fields, p);
                        let mut ops = Vec::new();
                        card_fields::editor(ui, &mut state.field_edit, &fields, p, &mut ops);
                        asks.extend(ops.into_iter().map(Ask::Field));
                        ui.add_space(14.0);

                        overline(ui, t().archive, p);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(fill(t().archived_count, &[&archived]))
                                    .size(13.0)
                                    .color(p.text_secondary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if outline_icon_button(ui, icons::ARCHIVE, t().open_archive, p)
                                    .clicked()
                                {
                                    asks.push(Ask::Archive);
                                }
                            });
                        });
                        ui.add_space(18.0);
                        ui.separator();
                        ui.add_space(6.0);
                        if danger_menu_item(ui, t().delete_project_menu, p).clicked() {
                            asks.push(Ask::Delete);
                        }
                    });
            });
        if response.should_close() {
            keep = false;
        }
        // A name typed but not yet confirmed still counts on close.
        if !keep {
            asks.push(Ask::Rename(state.name.clone()));
        }

        let id = state.id;
        let mut changed = false;
        for ask in asks {
            match ask {
                Ask::Rename(name) => {
                    if !name.trim().is_empty() {
                        changed |= self.board.rename_project(id, &name);
                    }
                }
                Ask::Color(color) => changed |= self.board.set_project_color(id, color),
                Ask::Ground(ground) => changed |= self.board.set_ground(id, ground),
                Ask::SaveLabel {
                    id: Some(label),
                    name,
                    color,
                } => changed |= self.board.update_label(id, label, &name, color),
                Ask::SaveLabel {
                    id: None,
                    name,
                    color,
                } => changed |= self.board.add_label(id, &name, color).is_some(),
                Ask::DeleteLabel(label) => changed |= self.board.delete_label(id, label),
                Ask::Field(FieldOp::Save {
                    id: Some(field),
                    name,
                    options,
                    ..
                }) => changed |= self.board.update_field(id, field, &name, &options),
                Ask::Field(FieldOp::Save {
                    id: None,
                    name,
                    kind,
                    options,
                }) => changed |= self.board.add_field(id, &name, kind, &options).is_some(),
                Ask::Field(FieldOp::Delete(field)) => {
                    changed |= self.board.delete_field(id, field);
                }
                Ask::Archive => {
                    if changed {
                        self.touch();
                    }
                    self.open_project(id);
                    self.dialog = Dialog::Archive;
                    return true;
                }
                Ask::Delete => {
                    if changed {
                        self.touch();
                    }
                    self.dialog = Dialog::DeleteProject { id };
                    return true;
                }
            }
        }
        if changed {
            self.touch();
        }
        keep
    }
}

fn label_section(
    ui: &mut egui::Ui,
    label_edit: &mut Option<LabelEdit>,
    labels: &[Label],
    p: Palette,
    asks: &mut Vec<Ask>,
) {
    match label_edit {
        None => {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for label in labels {
                    if label_chip(ui, label, p, true, None, Sense::click())
                        .on_hover_text(t().edit_label)
                        .clicked()
                    {
                        *label_edit = Some(LabelEdit {
                            id: Some(label.id),
                            name: label.name.clone(),
                            color: label.color,
                        });
                    }
                }
                if labels.len() < crate::model::MAX_LABELS
                    && quiet_button(ui, t().new_label_button, p.text_secondary).clicked()
                {
                    *label_edit = Some(LabelEdit {
                        id: None,
                        name: String::new(),
                        color: 0,
                    });
                }
            });
        }
        Some(edit) => {
            let mut done = false;
            let preview = Label {
                id: 0,
                name: edit.name.clone(),
                color: edit.color,
            };
            label_chip(ui, &preview, p, true, None, Sense::hover());
            ui.add(
                TextEdit::singleline(&mut edit.name)
                    .hint_text(t().optional)
                    .desired_width(f32::INFINITY),
            );
            color_grid(ui, Some(edit.color), p, |color| edit.color = color);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if accent_button(ui, t().save, p).clicked() {
                    asks.push(Ask::SaveLabel {
                        id: edit.id,
                        name: edit.name.clone(),
                        color: edit.color,
                    });
                    done = true;
                }
                if quiet_button(ui, t().back, p.text_secondary).clicked() {
                    done = true;
                }
                if let Some(id) = edit.id {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if danger_button(ui, t().delete, p)
                            .on_hover_text(t().label_delete_hint)
                            .clicked()
                        {
                            asks.push(Ask::DeleteLabel(id));
                            done = true;
                        }
                    });
                }
            });
            if done {
                *label_edit = None;
            }
        }
    }
}
