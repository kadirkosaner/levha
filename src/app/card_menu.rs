//! The menu a right-click on a card opens, the same on the board, in the
//! calendar, the table and Today.

use super::*;

#[derive(Clone, Copy)]
pub(crate) enum CardCommand {
    Open,
    /// Ticks the due date done, or not done again.
    ToggleDone,
    ToggleLabel(u64),
    Due(Option<NaiveDate>),
    MoveTo(u64),
    /// To another project, into the list of the same name or its first.
    MoveToProject(u64),
    Priority(u8),
    ToggleMyDay,
    Focus,
    Duplicate,
    /// The checklist on the board, shown or hidden.
    ToggleChecklist,
    /// One checklist item, by position.
    TickItem(usize),
    Select,
    Archive,
}

/// What the menu needs to know about the card and its project.
pub(crate) struct CardMenu<'a> {
    pub card: &'a Card,
    pub board: &'a Board,
    pub project: u64,
    pub labels: &'a [Label],
    /// The project's lists, in order.
    pub lists: &'a [(u64, String)],
    /// The list the card is in.
    pub list: u64,
    pub today: NaiveDate,
    /// Picking cards only means something on the board.
    pub can_select: bool,
}

impl CardMenu<'_> {
    pub(crate) fn show(&self, ui: &mut egui::Ui, p: Palette) -> Option<CardCommand> {
        let mut command = None;
        ui.set_min_width(200.0);
        let mut row = |ui: &mut egui::Ui, text: &str, what: CardCommand| {
            if ui.button(text).clicked() {
                command = Some(what);
                ui.close();
            }
        };
        row(ui, t().open_card, CardCommand::Open);
        {
            let text = if self.card.due_done {
                t().mark_undone
            } else {
                t().mark_done
            };
            row(ui, text, CardCommand::ToggleDone);
        }
        ui.separator();
        if !self.labels.is_empty() {
            ui.menu_button(t().side_label, |ui| {
                ui.set_min_width(180.0);
                ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for label in self.labels {
                        let worn = self.card.labels.contains(&label.id);
                        if label_row(ui, label, Some(worn), p).clicked() {
                            row_set(&mut command, CardCommand::ToggleLabel(label.id));
                        }
                    }
                });
            });
        }
        ui.menu_button(t().side_due, |ui| {
            if let Some(day) = due_rows(ui, self.today, self.card.due.is_some()) {
                row_set(&mut command, CardCommand::Due(day));
                ui.close();
            }
        });
        ui.menu_button(t().priority, |ui| {
            if let Some(priority) =
                crate::card_links::priority_rows(ui, Some(self.card.priority), p)
            {
                row_set(&mut command, CardCommand::Priority(priority));
            }
        });
        let text = if self.board.my_day.contains(&self.card.id) {
            t().remove_from_my_day
        } else {
            t().add_to_my_day
        };
        if ui.button(text).clicked() {
            row_set(&mut command, CardCommand::ToggleMyDay);
            ui.close();
        }
        if ui.button(t().focus_start).clicked() {
            row_set(&mut command, CardCommand::Focus);
            ui.close();
        }
        ui.separator();
        if self.lists.len() > 1 {
            ui.menu_button(t().move_to, |ui| {
                ui.set_min_width(180.0);
                ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for (id, title) in self.lists {
                        let here = *id == self.list;
                        if ui.add_enabled(!here, Button::new(title)).clicked() {
                            row_set(&mut command, CardCommand::MoveTo(*id));
                            ui.close();
                        }
                    }
                });
            });
        }
        if self.board.projects.len() > 1 {
            ui.menu_button(t().move_to_project, |ui| {
                ui.set_min_width(180.0);
                ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    let others = self
                        .board
                        .project_order
                        .iter()
                        .filter(|id| **id != self.project);
                    for project in others.filter_map(|id| self.board.projects.get(id)) {
                        if ui
                            .add_enabled(!project.columns.is_empty(), Button::new(&project.name))
                            .clicked()
                        {
                            row_set(&mut command, CardCommand::MoveToProject(project.id));
                            ui.close();
                        }
                    }
                });
            });
        }
        let mut row = |ui: &mut egui::Ui, text: &str, what: CardCommand| {
            if ui.button(text).clicked() {
                command = Some(what);
                ui.close();
            }
        };
        row(ui, t().duplicate, CardCommand::Duplicate);
        if self.can_select {
            row(ui, t().select_card, CardCommand::Select);
            if !self.card.checklist.is_empty() {
                let text = if self.card.checklist_open {
                    t().hide_checklist
                } else {
                    t().show_checklist
                };
                row(ui, text, CardCommand::ToggleChecklist);
            }
        }
        row(ui, t().archive_card, CardCommand::Archive);
        command
    }
}

/// The menu for a card shown outside the board.
pub(crate) fn card_menu(
    ui: &mut egui::Ui,
    board: &Board,
    card_id: u64,
    today: NaiveDate,
    p: Palette,
) -> Option<CardCommand> {
    let project = &board.projects[&board.find_card(card_id)?.0];
    let card = project.cards.get(&card_id)?;
    let list = project.column_of(card_id)?;
    let lists: Vec<(u64, String)> = project
        .column_order
        .iter()
        .filter_map(|id| project.columns.get(id))
        .map(|column| (column.id, column.title.clone()))
        .collect();
    let menu = CardMenu {
        card,
        board,
        project: project.id,
        labels: &project.labels,
        lists: &lists,
        list,
        today,
        can_select: false,
    };
    menu.show(ui, p)
}

fn row_set(command: &mut Option<CardCommand>, what: CardCommand) {
    *command = Some(what);
}

/// The usual due dates as menu rows. The inner `None` takes the date away.
pub(crate) fn due_rows(
    ui: &mut egui::Ui,
    today: NaiveDate,
    has_date: bool,
) -> Option<Option<NaiveDate>> {
    let mut chosen = None;
    ui.set_min_width(170.0);
    let next_monday = 7 - i64::from(today.weekday().num_days_from_monday());
    for (text, days) in [
        (t().today, 0),
        (t().tomorrow, 1),
        (t().next_week, next_monday),
    ] {
        let day = today + chrono::Duration::days(days);
        let button =
            Button::new(text).right_text(RichText::new(format_day(day, today)).size(12.0).weak());
        if ui.add(button).clicked() {
            chosen = Some(Some(day));
        }
    }
    if has_date {
        ui.separator();
        if ui.button(t().remove_date).clicked() {
            chosen = Some(None);
        }
    }
    chosen
}

/// A label as a menu row: its dot and name, and a check when it is worn.
pub(crate) fn label_row(
    ui: &mut egui::Ui,
    label: &Label,
    worn: Option<bool>,
    p: Palette,
) -> egui::Response {
    let width = ui.available_width().max(180.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 6, p.hover);
    }
    let painter = ui.painter();
    let y = rect.center().y;
    painter.circle_filled(pos2(rect.left() + 14.0, y), 4.5, label_color(label.color));
    let font = egui::FontId::proportional(13.0);
    let name = crate::widgets::one_line(painter, &label.name, font, p.ink, width - 60.0);
    painter.galley(
        pos2(rect.left() + 28.0, y - name.size().y / 2.0),
        name,
        p.ink,
    );
    let mark = match worn {
        Some(true) => icons::CHECK,
        Some(false) => "",
        // Some of several cards wear it.
        None => "–",
    };
    if !mark.is_empty() {
        let font = if worn.is_some() {
            icons::font(14.0)
        } else {
            egui::FontId::proportional(14.0)
        };
        painter.text(
            pos2(rect.right() - 16.0, y),
            egui::Align2::CENTER_CENTER,
            mark,
            font,
            p.ink,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

impl LevhaApp {
    /// Runs a menu choice on one card, or on all picked cards when the card
    /// is one of them.
    pub(crate) fn run_card_command(
        &mut self,
        ctx: &egui::Context,
        project_id: u64,
        card_id: u64,
        command: CardCommand,
    ) {
        let ids: Vec<u64> = if self.picked.contains(&card_id) {
            self.picked.iter().copied().collect()
        } else {
            vec![card_id]
        };
        let mut changed = false;
        match command {
            CardCommand::Open => {
                self.picked.clear();
                self.open_card_in(project_id, card_id);
                return;
            }
            CardCommand::ToggleDone => {
                let done = self
                    .board
                    .card(project_id, card_id)
                    .is_some_and(|card| card.due_done);
                for id in &ids {
                    let Some(mut card) = self.board.card(project_id, *id).cloned() else {
                        continue;
                    };
                    if card.due_done == done {
                        card.due_done = !done;
                        changed |= self.board.save_card(project_id, &card);
                    }
                }
                if changed && !done {
                    self.note_undo(ctx, t().card_done);
                }
            }
            CardCommand::ToggleLabel(label) => {
                changed = self.board.toggle_label_on(project_id, &ids, label);
            }
            CardCommand::Due(due) => {
                for id in &ids {
                    changed |= self.board.set_due(project_id, *id, due);
                }
            }
            CardCommand::MoveTo(column) => {
                let moved = self
                    .board
                    .move_cards(project_id, &ids, ids[0], column, usize::MAX);
                changed = moved > 0;
                if changed {
                    self.note_undo(ctx, fill(t().cards_moved, &[&moved]));
                }
            }
            CardCommand::MoveToProject(target) => {
                let from = self.board.projects.get(&project_id);
                let from = from.and_then(|project| {
                    let column = project.column_of(card_id)?;
                    Some(project.columns[&column].title.clone())
                });
                let Some(to) = self.board.projects.get(&target) else {
                    return;
                };
                let same = to
                    .column_order
                    .iter()
                    .find(|id| from.as_ref() == Some(&to.columns[*id].title));
                let Some(column) = same.or(to.column_order.first()).copied() else {
                    return;
                };
                let name = to.name.clone();
                for id in &ids {
                    changed |= self.board.move_to_project(project_id, *id, target, column);
                }
                self.picked.clear();
                if changed {
                    self.note_undo(ctx, fill(t().card_moved_to, &[&name]));
                }
            }
            CardCommand::Priority(priority) => {
                for id in &ids {
                    changed |= self.board.set_priority(project_id, *id, priority);
                }
            }
            CardCommand::ToggleMyDay => {
                let was = self.board.my_day.contains(&card_id);
                for id in &ids {
                    if self.board.my_day.contains(id) == was {
                        changed |= self.board.toggle_my_day(*id);
                    }
                }
            }
            CardCommand::Focus => self.start_focus(project_id, card_id),
            CardCommand::Duplicate => {
                for id in &ids {
                    changed |= self
                        .board
                        .duplicate_card(project_id, *id, now_unix())
                        .is_some();
                }
            }
            CardCommand::ToggleChecklist => {
                for id in &ids {
                    changed |= self.board.toggle_checklist_open(project_id, *id);
                }
            }
            // Only this card's, whatever else is picked.
            CardCommand::TickItem(index) => {
                changed = self.board.tick_check_item(project_id, card_id, index);
            }
            CardCommand::Select => {
                self.picked.insert(card_id);
                self.selected = Some(card_id);
            }
            CardCommand::Archive => {
                let count = ids
                    .iter()
                    .filter(|id| self.board.archive_card(project_id, **id))
                    .count();
                self.picked.clear();
                changed = count > 0;
                if count == 1 {
                    self.note_undo(ctx, t().card_archived);
                } else if changed {
                    self.note_undo(ctx, fill(t().cards_archived, &[&count]));
                }
            }
        }
        if changed {
            self.touch();
        }
    }
}
