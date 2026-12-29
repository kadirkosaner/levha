//! The Today view: late cards and cards due today or tomorrow, from every
//! project.

use super::*;

impl LevhaApp {
    pub(super) fn today_items(&self) -> Vec<TodayItem> {
        let mut items = Vec::new();
        for project in self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
        {
            for column in project
                .column_order
                .iter()
                .filter_map(|id| project.columns.get(id))
            {
                for card in column
                    .card_ids
                    .iter()
                    .filter_map(|id| project.cards.get(id))
                {
                    if let Some(state @ (DueState::Overdue | DueState::Soon)) =
                        card.due_state(self.today)
                    {
                        items.push(TodayItem {
                            project_id: project.id,
                            project: project.name.clone(),
                            column: column.title.clone(),
                            card: card.clone(),
                            state,
                        });
                    }
                }
            }
        }
        items.sort_by_key(|item| item.card.due_key());
        items
    }

    /// Late and close cards from every project, in date order.
    pub(super) fn today_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let items = self.today_items();
        let mut open = None;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.board).inner_margin(Margin {
                left: 24,
                right: 24,
                top: 12,
                bottom: 12,
            }))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(40.0);
                    self.sidebar_toggle(ui);
                    ui.label(RichText::new(t().today).font(semibold(18.0)).color(p.ink));
                    ui.label(
                        RichText::new(format_long(self.today))
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });
                self.notice_strip(ui);
                ui.add_space(8.0);
                if items.is_empty() {
                    ui.add_space(60.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(t().today_empty)
                                .font(semibold(15.0))
                                .color(p.ink),
                        );
                        ui.label(RichText::new(t().today_empty_hint).color(p.text_secondary));
                    });
                    return;
                }
                ScrollArea::vertical().show(ui, |ui| {
                    ui.set_max_width(680.0);
                    let tomorrow = self.today.succ_opt().unwrap_or(self.today);
                    let sections = [
                        (t().overdue_cards, DueState::Overdue, None),
                        (t().today, DueState::Soon, Some(self.today)),
                        (t().tomorrow, DueState::Soon, Some(tomorrow)),
                    ];
                    for (title, state, day) in sections {
                        let rows: Vec<&TodayItem> = items
                            .iter()
                            .filter(|item| {
                                item.state == state
                                    && day.is_none_or(|day| item.card.due == Some(day))
                            })
                            .collect();
                        if rows.is_empty() {
                            continue;
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            overline(ui, title, p);
                            count_pill(ui, &rows.len().to_string(), p.text_secondary, p.chip);
                        });
                        for item in rows {
                            if today_row(ui, item, self.today, p) {
                                open = Some((item.project_id, item.card.id));
                            }
                        }
                    }
                });
            });
        if let Some((project_id, card_id)) = open {
            self.open_project(project_id);
            self.open_card(card_id);
        }
    }
}

/// One line in the Today view. Returns true when clicked.
pub(super) fn today_row(ui: &mut egui::Ui, item: &TodayItem, today: NaiveDate, p: Palette) -> bool {
    let response = Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(due) = item.card.due {
                    let (fill, color) = due_colors(item.state, p);
                    badge(
                        ui,
                        due_icon(item.state),
                        RichText::new(format_day(due, today))
                            .size(12.0)
                            .color(color),
                        color,
                        fill,
                    );
                }
                ui.label(RichText::new(&item.card.title).size(14.0).color(p.ink));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} · {}", item.project, item.column))
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });
            });
        })
        .response
        .interact(Sense::click());
    ui.add_space(4.0);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
