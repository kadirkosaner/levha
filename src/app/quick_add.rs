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
    /// The new card's date, when it is added from a day of the calendar.
    due: Option<NaiveDate>,
    /// The time of day, when it is added from the hours of a week.
    time: Option<crate::model::TimeOfDay>,
    /// Dates and labels in the title stay plain words.
    plain: bool,
}

impl LevhaApp {
    /// Quick add for a day picked on the calendar.
    pub(crate) fn open_quick_add_on(
        &mut self,
        day: NaiveDate,
        time: Option<crate::model::TimeOfDay>,
    ) {
        self.open_quick_add(false);
        if let Dialog::QuickAdd(state) = &mut self.dialog {
            state.due = Some(day);
            state.time = time;
        }
    }

    /// Opens quick add on the open project, at the list a card last went to
    /// from here, or the first one that isn't folded.
    pub(crate) fn open_quick_add(&mut self, rehide: bool) {
        let Some(project) = self.board.active().or_else(|| {
            self.board
                .project_order
                .first()
                .and_then(|id| self.board.projects.get(id))
        }) else {
            return;
        };
        let last = self
            .quick_add_last
            .filter(|(id, column)| *id == project.id && project.columns.contains_key(column))
            .map(|(_, column)| column);
        let first = project
            .column_order
            .iter()
            .copied()
            .find(|id| project.columns.get(id).is_some_and(|c| !c.collapsed))
            .or_else(|| project.column_order.first().copied());
        let Some(column) = last.or(first) else {
            return;
        };
        self.dialog = Dialog::QuickAdd(QuickAdd {
            title: String::new(),
            project: project.id,
            column,
            rehide,
            due: None,
            time: None,
            plain: false,
        });
    }

    /// Checks for the shortcut or the tray item, once a frame.
    pub(super) fn poll_quick_add(&mut self) {
        if let Some(was_hidden) = self.desktop.take_quick_add() {
            // Whatever was open stays as it was, half-typed cards included.
            if matches!(self.dialog, Dialog::None) {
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
        let labels = project.labels.clone();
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
                        .font(semibold(18.0))
                        .color(p.ink),
                );
                if let Some(due) = state.due {
                    let mut text = format!("{}: {}", t().due_date, format_long(due));
                    if let Some(time) = state.time {
                        text = format!("{text} {}", time.label());
                    }
                    ui.label(RichText::new(text).size(13.0).color(p.text_secondary));
                }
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
                let typed = board_view::typed_title(&state.title, state.plain, &labels, self.today);
                if typed.found() {
                    let text = typed.summary(&labels, self.today);
                    state.plain = board_view::typed_note(ui, &text, p);
                } else if state.title.is_empty() {
                    state.plain = false;
                    let hint = RichText::new(t().quick_add_smart_hint);
                    ui.label(hint.size(12.0).color(p.text_tertiary));
                }
                ui.add_space(6.0);
                // The project and the list share the width.
                let half = (ui.available_width() - 8.0) / 2.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let name = |list: &[(u64, String)], id: u64| {
                        list.iter()
                            .find(|(other, _)| *other == id)
                            .map(|(_, name)| name.clone())
                            .unwrap_or_default()
                    };
                    let mut project_choice = state.project;
                    egui::ComboBox::from_id_salt("quick-add-project")
                        .selected_text(name(&projects, state.project))
                        .width(half)
                        .truncate()
                        .show_ui(ui, |ui| {
                            for (id, title) in &projects {
                                ui.selectable_value(&mut project_choice, *id, title);
                            }
                        });
                    egui::ComboBox::from_id_salt("quick-add-list")
                        .selected_text(name(&lists, state.column))
                        .width(half)
                        .truncate()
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
                    let ready = !state.title.trim().is_empty();
                    let button = ui
                        .add_enabled_ui(ready, |ui| accent_button(ui, t().add_card, p))
                        .inner;
                    if ready && (button.clicked() || enter) {
                        add = true;
                    }
                    if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                        close = true;
                    }
                });
            });
        if self.modal_closes(&response) {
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
            let mut typed = board_view::typed_title(&state.title, state.plain, &labels, self.today);
            // A day picked on the calendar holds unless another was typed; a
            // time alone means that day.
            if typed.due.is_none() || typed.day_guessed {
                typed.due = state.due.or(typed.due);
                typed.time = typed.time.or(state.time);
            }
            let added = self
                .board
                .add_typed_card(state.project, state.column, &typed, now_unix());
            if added.is_some() {
                self.quick_add_last = Some((state.project, state.column));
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
