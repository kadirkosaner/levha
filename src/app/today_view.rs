//! The Today view: late cards and cards due in the coming week, from every
//! project.

use super::*;

impl LevhaApp {
    /// Late cards and cards due today or tomorrow: what the count in the
    /// sidebar and the status bar speak of.
    pub(super) fn today_items(&self) -> Vec<TodayItem> {
        self.dated_items(self.today + chrono::Duration::days(1))
    }

    /// Every unfinished card due by `until`, the oldest date first.
    fn dated_items(&self, until: NaiveDate) -> Vec<TodayItem> {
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
                    if let Some(state) = card.due_state(self.today)
                        && state != DueState::Done
                        && card.due.is_some_and(|due| due <= until)
                    {
                        items.push(TodayItem {
                            project_id: project.id,
                            color: chrome::project_color(project),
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
        let ctx = &ui.ctx().clone();
        let week = self.today + chrono::Duration::days(6);
        let items = self.dated_items(week);
        let mut asked = None;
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
                    ui.label(RichText::new(t().today).font(semibold(18.0)).color(p.ink));
                    ui.label(
                        RichText::new(format_long(self.today))
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });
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
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(780.0_f32.min(ui.available_width()));
                        let tomorrow = self.today + chrono::Duration::days(1);
                        let day = |item: &TodayItem| item.card.due.unwrap_or(self.today);
                        for (index, title) in
                            [t().overdue_cards, t().today, t().tomorrow, t().next_days]
                                .into_iter()
                                .enumerate()
                        {
                            let rows: Vec<&TodayItem> = items
                                .iter()
                                .filter(|item| {
                                    index
                                        == match day(item) {
                                            day if day < self.today => 0,
                                            day if day == self.today => 1,
                                            day if day == tomorrow => 2,
                                            _ => 3,
                                        }
                                })
                                .collect();
                            if rows.is_empty() {
                                continue;
                            }
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                overline(ui, title, p);
                                count_pill(ui, &rows.len().to_string(), p.text_secondary, p.chip);
                            });
                            ui.add_space(2.0);
                            for item in rows {
                                let project = &self.board.projects[&item.project_id];
                                // The day is in the group's title already.
                                let dated = index == 0 || index == 3;
                                let command = today_row(ui, item, project, self.today, dated, p);
                                if let Some(command) = command {
                                    asked = Some((item.project_id, item.card.id, command));
                                }
                            }
                        }
                    });
            });
        if let Some((project_id, card_id, command)) = asked {
            self.run_card_command(ctx, project_id, card_id, command);
        }
    }
}

/// One card in the Today view: a circle that ticks it off, its title, and
/// at the right its date and where it is.
fn today_row(
    ui: &mut egui::Ui,
    item: &TodayItem,
    project: &crate::model::Project,
    today: NaiveDate,
    dated: bool,
    p: Palette,
) -> Option<CardCommand> {
    let mut command = None;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let painter = ui.painter().clone();
    let ground = if response.contains_pointer() {
        p.hover
    } else {
        p.card
    };
    painter.rect(
        rect,
        8,
        ground,
        Stroke::new(1.0, p.line),
        egui::StrokeKind::Inside,
    );
    let y = rect.center().y;

    let ring = Rect::from_center_size(pos2(rect.left() + 21.0, y), vec2(30.0, 30.0));
    let tick = ui
        .interact(
            ring,
            Id::unique(("today-tick", item.project_id, item.card.id)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(t().mark_done);
    let color = if tick.hovered() {
        p.success
    } else {
        p.text_tertiary
    };
    painter.circle_stroke(ring.center(), 8.0, Stroke::new(1.5, color));
    if tick.hovered() {
        let (middle, mark) = (egui::Align2::CENTER_CENTER, icons::CHECK);
        painter.text(ring.center(), middle, mark, icons::font(11.0), color);
    }

    // From the right: the place, then the date, then what is left is the title's.
    let small = egui::FontId::proportional(12.0);
    let place = format!("{} · {}", item.project, item.column);
    let room = (rect.width() * 0.38).min(280.0);
    let place = crate::widgets::one_line(&painter, &place, small.clone(), p.text_secondary, room);
    let mut right = rect.right() - 14.0 - place.size().x;
    painter.galley(
        pos2(right, y - place.size().y / 2.0),
        place,
        p.text_secondary,
    );
    right -= 11.0;
    painter.rect_filled(
        Rect::from_center_size(pos2(right, y), vec2(8.0, 8.0)),
        2,
        item.color,
    );
    right -= 16.0;
    let time = item.card.due_time.map(|time| time.label());
    let when = match (item.card.due.filter(|_| dated), time) {
        (Some(day), Some(time)) => format!("{} {time}", format_day(day, today)),
        (Some(day), None) => format_day(day, today),
        (None, time) => time.unwrap_or_default(),
    };
    if !when.is_empty() {
        let (ground, color) = due_colors(item.state, p);
        let words = painter.layout_no_wrap(when, small, color);
        let size = vec2(words.size().x + 12.0, 20.0);
        let chip = Rect::from_min_size(pos2(right - size.x, y - 10.0), size);
        painter.rect_filled(chip, 4, ground);
        painter.galley(
            pos2(chip.left() + 6.0, y - words.size().y / 2.0),
            words,
            color,
        );
        right = chip.left() - 10.0;
    }
    let left = ring.right() + 6.0;
    let font = egui::FontId::proportional(14.0);
    let title = crate::widgets::one_line(&painter, &item.card.title, font, p.ink, right - left);
    painter.galley(pos2(left, y - title.size().y / 2.0), title, p.ink);

    response.context_menu(|ui| {
        command = card_menu(ui, project, item.card.id, today, p);
    });
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if tick.clicked() {
        command = Some(CardCommand::ToggleDone);
    } else if response.clicked() {
        command = Some(CardCommand::Open);
    }
    ui.add_space(1.0);
    command
}
