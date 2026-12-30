//! The Today view: late cards and cards due in the coming week, from every
//! project.

use super::*;

impl LevhaApp {
    /// Late cards and cards due today or tomorrow: what the count in the
    /// sidebar and the status bar speak of.
    pub(super) fn today_items(&self) -> Vec<TodayItem> {
        self.dated_items(self.today + chrono::Duration::days(1))
    }

    /// Unfinished cards due by a day, the oldest date first.
    pub(crate) fn due_until(&self, until: NaiveDate) -> Vec<u64> {
        let items = self.dated_items(until);
        items.iter().map(|item| item.card.id).collect()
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

    /// The cards picked for today, in their own order.
    fn my_day_items(&self) -> Vec<TodayItem> {
        self.board
            .my_day
            .iter()
            .filter_map(|id| {
                let (project_id, card) = self.board.find_card(*id)?;
                let project = &self.board.projects[&project_id];
                let column = &project.columns[&project.column_of(*id)?];
                Some(TodayItem {
                    project_id,
                    color: chrome::project_color(project),
                    project: project.name.clone(),
                    column: column.title.clone(),
                    card: card.clone(),
                    state: card.due_state(self.today).unwrap_or(DueState::Later),
                })
            })
            .collect()
    }

    /// The cards picked for today, then late and close ones from every
    /// project in date order.
    pub(super) fn today_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let ctx = &ui.ctx().clone();
        let week = self.today + chrono::Duration::days(6);
        let mine = self.my_day_items();
        let mut items = self.dated_items(week);
        items.retain(|item| !self.board.my_day.contains(&item.card.id));
        let mut asked = None;
        let mut place = None;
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
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if outline_icon_button(ui, icons::EXTERNAL, t().small_window, p)
                            .on_hover_text(t().small_window_hint)
                            .clicked()
                        {
                            self.open_small_window(ctx, crate::mini::Page::MyDay);
                        }
                    });
                });
                ui.add_space(8.0);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(780.0_f32.min(ui.available_width()));
                        let mut carried = None;
                        let top = ui.cursor().top();
                        group_title(ui, t().my_day, mine.len(), p);
                        if mine.is_empty() {
                            hint_box(ui, t().my_day_hint, p);
                        }
                        let mut rows = Vec::with_capacity(mine.len());
                        for item in &mine {
                            let answer = today_row(ui, item, &self.board, self.today, true, p);
                            rows.push(answer.rect);
                            carried = carried.or(answer.carried.map(|end| (item.card.id, end)));
                            if let Some(command) = answer.command {
                                asked = Some((item.project_id, item.card.id, command));
                            }
                        }
                        let bottom = ui.cursor().top() + 8.0;
                        let tomorrow = self.today + chrono::Duration::days(1);
                        let day = |item: &TodayItem| item.card.due.unwrap_or(self.today);
                        for (index, title) in
                            [t().overdue_cards, t().today, t().tomorrow, t().next_days]
                                .into_iter()
                                .enumerate()
                        {
                            let group: Vec<&TodayItem> = items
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
                            if group.is_empty() {
                                continue;
                            }
                            group_title(ui, title, group.len(), p);
                            for item in group {
                                // The day is in the group's title already.
                                let dated = index == 0 || index == 3;
                                let answer = today_row(ui, item, &self.board, self.today, dated, p);
                                carried = carried.or(answer.carried.map(|end| (item.card.id, end)));
                                if let Some(command) = answer.command {
                                    asked = Some((item.project_id, item.card.id, command));
                                }
                            }
                        }
                        if items.is_empty() && mine.is_empty() {
                            ui.add_space(40.0);
                            ui.vertical_centered(|ui| {
                                let title = RichText::new(t().today_empty);
                                ui.label(title.font(semibold(15.0)).color(p.ink));
                                let hint = RichText::new(t().today_empty_hint);
                                ui.label(hint.color(p.text_secondary));
                            });
                        }

                        // A row carried over My day lands between its rows.
                        let Some((card, dropped)) = carried else {
                            return;
                        };
                        let Some(pointer) = ui.ctx().pointer_interact_pos() else {
                            return;
                        };
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        if !(top..=bottom).contains(&pointer.y) {
                            return;
                        }
                        let gap = rows
                            .iter()
                            .position(|row| pointer.y < row.center().y)
                            .unwrap_or(rows.len());
                        let y = match (rows.get(gap), rows.last()) {
                            (Some(row), _) => row.top() - 2.0,
                            (None, Some(row)) => row.bottom() + 2.0,
                            (None, None) => bottom - 12.0,
                        };
                        let line = Stroke::new(2.0, p.focus);
                        ui.painter().hline(ui.max_rect().x_range(), y, line);
                        if dropped {
                            let from = mine.iter().position(|item| item.card.id == card);
                            let to = gap - usize::from(from.is_some_and(|from| from < gap));
                            place = Some((card, to));
                        }
                    });
            });
        if let Some((card, to)) = place
            && self.board.place_in_my_day(card, to)
        {
            self.touch();
        }
        if let Some((project_id, card_id, command)) = asked {
            self.run_card_command(ctx, project_id, card_id, command);
        }
    }
}

fn group_title(ui: &mut egui::Ui, title: &str, count: usize, p: Palette) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        overline(ui, title, p);
        if count > 0 {
            count_pill(ui, &count.to_string(), p.text_secondary, p.chip);
        }
    });
    ui.add_space(2.0);
}

fn hint_box(ui: &mut egui::Ui, text: &str, p: Palette) {
    let font = egui::FontId::proportional(13.0);
    let width = ui.available_width();
    let words = ui
        .painter()
        .layout(text.to_owned(), font, p.text_secondary, width - 28.0);
    let size = vec2(width, words.size().y + 24.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let line = Stroke::new(1.0, p.line_strong);
    ui.painter()
        .rect_stroke(rect, 8, line, egui::StrokeKind::Inside);
    ui.painter()
        .galley(rect.min + vec2(14.0, 12.0), words, p.text_secondary);
}

struct RowAnswer {
    command: Option<CardCommand>,
    rect: Rect,
    /// The row is being dragged; true when it was let go in this frame.
    carried: Option<bool>,
}

/// One card in the Today view: a circle that ticks it off, its title, and
/// at the right its date and where it is.
fn today_row(
    ui: &mut egui::Ui,
    item: &TodayItem,
    board: &Board,
    today: NaiveDate,
    dated: bool,
    p: Palette,
) -> RowAnswer {
    let mut command = None;
    let size = vec2(ui.available_width(), 42.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let carried = (response.dragged() || response.drag_stopped()).then(|| response.drag_stopped());
    let picked = board.my_day.contains(&item.card.id);
    let done = item.card.due_done;
    let painter = ui.painter().clone();
    let ground = if response.contains_pointer() || carried == Some(false) {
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
        .on_hover_text(if done { t().mark_undone } else { t().mark_done });
    let color = if done || tick.hovered() {
        p.success
    } else {
        p.text_tertiary
    };
    painter.circle_stroke(ring.center(), 8.0, Stroke::new(1.5, color));
    if done || tick.hovered() {
        let (middle, mark) = (egui::Align2::CENTER_CENTER, icons::CHECK);
        painter.text(ring.center(), middle, mark, icons::font(11.0), color);
    }

    // From the right: the place, then the date, then what is left is the title's.
    let small = egui::FontId::proportional(12.0);
    let star = Rect::from_center_size(pos2(rect.right() - 20.0, y), vec2(28.0, 28.0));
    let star = ui
        .interact(
            star,
            Id::unique(("today-star", item.project_id, item.card.id)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if picked {
            t().remove_from_my_day
        } else {
            t().add_to_my_day
        });
    let color = if picked {
        p.warning
    } else if star.hovered() {
        p.ink
    } else {
        p.text_tertiary
    };
    painter.text(
        star.rect.center(),
        egui::Align2::CENTER_CENTER,
        icons::STAR,
        icons::font(15.0),
        color,
    );
    let place = format!("{} · {}", item.project, item.column);
    let room = (rect.width() * 0.38).min(280.0);
    let place = crate::widgets::one_line(&painter, &place, small.clone(), p.text_secondary, room);
    let mut right = rect.right() - 42.0 - place.size().x;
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
    let ink = if done { p.text_tertiary } else { p.ink };
    let title = crate::widgets::one_line(&painter, &item.card.title, font, ink, right - left);
    let end = left + title.size().x;
    painter.galley(pos2(left, y - title.size().y / 2.0), title, ink);
    if done {
        painter.hline(left..=end, y, Stroke::new(1.0, ink));
    }

    response.context_menu(|ui| {
        command = card_menu(ui, board, item.card.id, today, p);
    });
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if tick.clicked() {
        command = Some(CardCommand::ToggleDone);
    } else if star.clicked() {
        command = Some(CardCommand::ToggleMyDay);
    } else if response.clicked() {
        command = Some(CardCommand::Open);
    }
    ui.add_space(1.0);
    RowAnswer {
        command,
        rect,
        carried,
    }
}
