//! Quick add: a small window for putting a card on the board without
//! looking for the right list first. Ctrl+Alt+Space opens it from anywhere
//! in Windows, as does the tray menu; if Levha was in the tray, it goes back
//! there once the card is added.

use super::*;

pub(crate) struct QuickAdd {
    title: String,
    project: u64,
    column: u64,
    /// Back to the tray afterwards, because that's where it came from.
    rehide: bool,
}

impl LevhaApp {
    /// Opens quick add on the open project's first list that isn't folded.
    pub(crate) fn open_quick_add(&mut self, rehide: bool) {
        let Some(project) = self.board.active().or_else(|| {
            self.board
                .project_order
                .first()
                .and_then(|id| self.board.projects.get(id))
        }) else {
            return;
        };
        let column = project
            .column_order
            .iter()
            .copied()
            .find(|id| project.columns.get(id).is_some_and(|c| !c.collapsed))
            .or_else(|| project.column_order.first().copied());
        let Some(column) = column else {
            return;
        };
        self.dialog = Dialog::QuickAdd(QuickAdd {
            title: String::new(),
            project: project.id,
            column,
            rehide,
        });
    }

    /// Checks for the shortcut or the tray item, once a frame.
    pub(super) fn poll_quick_add(&mut self) {
        if let Some(was_hidden) = self.desktop.take_quick_add() {
            // Whatever was open stays as it was, except another quick add.
            if matches!(self.dialog, Dialog::None | Dialog::QuickAdd(_)) {
                self.open_quick_add(was_hidden);
            }
        }
    }

    /// Returns false once the window should close.
    pub(super) fn quick_add_modal(&mut self, ctx: &egui::Context, state: &mut QuickAdd) -> bool {
        let p = self.palette;
        let mut add = false;
        let mut close = false;
        let projects: Vec<(u64, String)> = self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
            .map(|project| (project.id, project.name.clone()))
            .collect();
        let Some(project) = self.board.projects.get(&state.project) else {
            return false;
        };
        let lists: Vec<(u64, String)> = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .map(|column| (column.id, column.title.clone()))
            .collect();
        let response = egui::Modal::new(Id::unique("quick-add"))
            .frame(modal_frame(p, 24))
            .show(ctx, |ui| {
                ui.set_width(400.0);
                ui.label(
                    RichText::new(t().quick_add)
                        .font(semibold(17.0))
                        .color(p.ink),
                );
                ui.label(
                    RichText::new(t().quick_add_hint)
                        .size(13.0)
                        .color(p.text_secondary),
                );
                ui.add_space(8.0);
                let field = ui.add(
                    TextEdit::singleline(&mut state.title)
                        .hint_text(t().quick_add_placeholder)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(10, 8)),
                );
                if ui.memory(|memory| memory.focused().is_none()) {
                    field.request_focus();
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let name = |list: &[(u64, String)], id: u64| {
                        list.iter()
                            .find(|(other, _)| *other == id)
                            .map(|(_, name)| name.clone())
                            .unwrap_or_default()
                    };
                    let mut project_choice = state.project;
                    egui::ComboBox::from_id_salt("quick-add-project")
                        .selected_text(name(&projects, state.project))
                        .width(180.0)
                        .show_ui(ui, |ui| {
                            for (id, title) in &projects {
                                ui.selectable_value(&mut project_choice, *id, title);
                            }
                        });
                    egui::ComboBox::from_id_salt("quick-add-list")
                        .selected_text(name(&lists, state.column))
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for (id, title) in &lists {
                                ui.selectable_value(&mut state.column, *id, title);
                            }
                        });
                    if project_choice != state.project {
                        // The new project's first list.
                        state.project = project_choice;
                        if let Some(first) = self
                            .board
                            .projects
                            .get(&project_choice)
                            .and_then(|project| project.column_order.first())
                        {
                            state.column = *first;
                        }
                    }
                });
                ui.add_space(10.0);
                let enter = ui.input(|input| input.key_pressed(Key::Enter));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if (accent_button(ui, t().add_card, p).clicked() || enter)
                        && !state.title.trim().is_empty()
                    {
                        add = true;
                    }
                    if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                        close = true;
                    }
                });
            });
        if response.should_close() {
            close = true;
        }
        if add {
            let list = self
                .board
                .projects
                .get(&state.project)
                .and_then(|project| project.columns.get(&state.column))
                .map(|column| column.title.clone())
                .unwrap_or_default();
            if self
                .board
                .add_card(state.project, state.column, &state.title, "", now_unix())
                .is_some()
            {
                self.touch();
                self.note(ctx, fill(t().quick_added, &[&list]));
            }
        }
        if add || close {
            if state.rehide {
                self.desktop.hide_window();
            }
            return false;
        }
        true
    }
}
