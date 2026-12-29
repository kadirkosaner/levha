//! The calendar view of a project: a month grid with each card on its due
//! date. Dragging a card to another day changes its due date; cards without
//! one wait in a column on the right and get a date when dropped on a day.

use chrono::{Datelike, Duration, Months, NaiveDate};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Frame, Id, Margin, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, UiBuilder, pos2, vec2,
};

use crate::app::{CardCommand, CardDrag, LevhaApp, card_menu};
use crate::i18n::{self, fill, t};
use crate::icons;
use crate::model::{Card, DueState, Project};
use crate::theme::{Palette, label_color};
use crate::widgets::{quiet_icon, semibold};

const UNDATED_WIDTH: f32 = 230.0;
const CHIP_HEIGHT: f32 = 22.0;

enum CalendarAction {
    SetDue(u64, Option<NaiveDate>),
    Month(NaiveDate),
    Card(u64, CardCommand),
    /// Add a card due on this day.
    Add(NaiveDate),
}

/// One card as the calendar needs it.
struct Entry {
    id: u64,
    title: String,
    due: Option<NaiveDate>,
    start: Option<NaiveDate>,
    /// "14:00" when the card has a time.
    time: Option<String>,
    state: Option<DueState>,
    color: Option<Color32>,
}

impl Entry {
    fn spans(&self, day: NaiveDate) -> bool {
        match (self.start, self.due) {
            (Some(start), Some(due)) => start <= day && day <= due,
            (None, Some(due)) => day == due,
            _ => false,
        }
    }
}

impl LevhaApp {
    pub(crate) fn calendar(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let ctx = ui.ctx().clone();
        let today = self.today;
        let Some(project) = self.board.projects.get(&project_id) else {
            return;
        };
        let entries: Vec<Entry> = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .flat_map(|column| {
                column
                    .card_ids
                    .iter()
                    .filter_map(|id| project.cards.get(id))
                    .map(move |card| (column.title.as_str(), card))
            })
            // Cards the search leaves out aren't shown, as on the board.
            .filter(|(list, card): &(&str, &Card)| {
                let context = crate::filter::Context {
                    labels: &project.labels,
                    list,
                };
                self.filter.matches(card, today, context)
            })
            .map(|(_, card)| Entry {
                id: card.id,
                title: card.title.clone(),
                due: card.due,
                start: card.start,
                time: card.due_time.map(|time| time.label()),
                state: card.due_state(today),
                color: card
                    .labels
                    .first()
                    .and_then(|id| project.labels.iter().find(|label| label.id == *id))
                    .map(|label| label_color(label.color)),
            })
            .collect();

        let month = self.calendar_month;
        let mut actions = Vec::new();

        // Month title and navigation.
        ui.horizontal(|ui| {
            ui.set_height(34.0);
            // The month's name comes last: its width changes, and the buttons
            // should stay under the pointer.
            let now = today.with_day(1).unwrap_or(today);
            let button = egui::Button::new(RichText::new(t().today).color(p.ink))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, p.line))
                .corner_radius(6)
                .min_size(vec2(32.0, 28.0));
            if ui.add(button).clicked() {
                actions.push(CalendarAction::Month(now));
            }
            ui.spacing_mut().item_spacing.x = 2.0;
            if quiet_icon(ui, icons::CHEVRON_LEFT, p)
                .on_hover_text(t().prev_month)
                .clicked()
            {
                actions.push(CalendarAction::Month(month - Months::new(1)));
            }
            if quiet_icon(ui, icons::CHEVRON_RIGHT, p)
                .on_hover_text(t().next_month)
                .clicked()
            {
                actions.push(CalendarAction::Month(month + Months::new(1)));
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(i18n::format_month_in(i18n::current(), month))
                    .font(semibold(16.0))
                    .color(p.ink),
            );
        });
        ui.add_space(6.0);

        let full = ui.available_rect_before_wrap();
        // Narrower where the days would get too thin.
        let side = UNDATED_WIDTH.min(full.width() * 0.24);
        let grid = Rect::from_min_max(
            full.min,
            pos2(full.right() - side - 40.0, full.bottom() - 4.0),
        );
        let undated = Rect::from_min_max(
            pos2(grid.right() + 16.0, full.top()),
            pos2(full.right() - 24.0, full.bottom() - 4.0),
        );
        ui.allocate_rect(full, Sense::hover());

        self.month_grid(ui, grid, month, project, &entries, &mut actions);
        undated_column(ui, undated, project, &entries, today, p, &mut actions);

        for action in actions {
            match action {
                CalendarAction::Card(id, command) => {
                    self.run_card_command(&ctx, project_id, id, command);
                }
                CalendarAction::Add(day) => self.open_quick_add_on(day),
                CalendarAction::SetDue(id, due) => {
                    if self.board.set_due(project_id, id, due) {
                        self.touch();
                    }
                }
                CalendarAction::Month(first) => self.calendar_month = first,
            }
        }
    }

    fn month_grid(
        &self,
        ui: &mut egui::Ui,
        grid: Rect,
        month: NaiveDate,
        project: &Project,
        entries: &[Entry],
        actions: &mut Vec<CalendarAction>,
    ) {
        let p = self.palette;
        let today = self.today;
        let header = 26.0;
        let cell_w = grid.width() / 7.0;
        // Monday on or before the 1st, and as many weeks as the month takes.
        let before = i64::from(month.weekday().num_days_from_monday());
        let first = month - Duration::days(before);
        let next = month + Months::new(1);
        let weeks = ((next - first).num_days() + 6) / 7;
        let cell_h = (grid.height() - header) / weeks as f32;
        let painter = ui.painter_at(grid.expand(1.0));
        painter.rect_filled(grid, 10, p.card);
        painter.rect_stroke(grid, 10, Stroke::new(1.0, p.line), StrokeKind::Inside);

        for (index, name) in t().weekdays.iter().enumerate() {
            painter.text(
                pos2(
                    grid.left() + cell_w * index as f32 + 10.0,
                    grid.top() + header / 2.0,
                ),
                Align2::LEFT_CENTER,
                i18n::upper(name),
                semibold(11.0),
                p.text_tertiary,
            );
        }

        for index in 0..weeks * 7 {
            let day = first + Duration::days(index);
            let (row, col) = (index / 7, index % 7);
            let cell = Rect::from_min_size(
                pos2(
                    grid.left() + cell_w * col as f32,
                    grid.top() + header + cell_h * row as f32,
                ),
                vec2(cell_w, cell_h),
            );
            let in_month = day.month() == month.month();
            if !in_month {
                // The grid's own corners stay round.
                let mut corners = egui::CornerRadius::ZERO;
                if row == weeks - 1 && col == 6 {
                    corners.se = 10;
                }
                if row == weeks - 1 && col == 0 {
                    corners.sw = 10;
                }
                painter.rect_filled(cell.shrink(0.5), corners, p.board);
            }
            painter.hline(cell.x_range(), cell.top(), Stroke::new(1.0, p.line));
            if col > 0 {
                painter.vline(cell.left(), cell.y_range(), Stroke::new(1.0, p.line));
            }

            let drop = ui.interact(cell, Id::unique(("calendar-day", day)), Sense::click());
            if drop.dnd_hover_payload::<CardDrag>().is_some() {
                painter.rect_stroke(
                    cell.shrink(2.0),
                    6,
                    Stroke::new(1.5, p.focus),
                    StrokeKind::Inside,
                );
            }
            if let Some(payload) = drop.dnd_release_payload::<CardDrag>() {
                // A card over several days moves by as much as the day it was
                // held by.
                let due = entries
                    .iter()
                    .find(|entry| entry.id == payload.card_id)
                    .and_then(|entry| entry.due)
                    .zip(payload.day)
                    .map_or(day, |(due, held)| due + (day - held));
                actions.push(CalendarAction::SetDue(payload.card_id, Some(due)));
            }
            if drop.clicked() {
                actions.push(CalendarAction::Add(day));
            }

            // Day number, with today in a filled circle.
            let number_pos = pos2(cell.left() + 16.0, cell.top() + 14.0);
            if day == today {
                painter.circle_filled(number_pos, 11.0, p.accent);
            }
            painter.text(
                number_pos,
                Align2::CENTER_CENTER,
                day.day().to_string(),
                if day == today {
                    semibold(12.0)
                } else {
                    FontId::proportional(12.0)
                },
                if day == today {
                    p.on_accent
                } else if in_month {
                    p.text_secondary
                } else {
                    p.text_tertiary
                },
            );

            // Every day from the start to the due date; on the due day the
            // timed cards come first, in order.
            let mut cards: Vec<&Entry> = entries.iter().filter(|e| e.spans(day)).collect();
            cards.sort_by_key(|e| (e.due != Some(day), e.time.is_none(), e.time.clone()));
            let corner = Rect::from_min_size(
                pos2(cell.right() - 34.0, cell.top() + 3.0),
                vec2(30.0, 22.0),
            );
            if cards.is_empty() {
                if drop.hovered() && !egui::DragAndDrop::has_any_payload(ui.ctx()) {
                    painter.text(
                        corner.center() + vec2(4.0, 0.0),
                        Align2::CENTER_CENTER,
                        icons::PLUS,
                        icons::font(13.0),
                        p.text_secondary,
                    );
                    let day = crate::model::format_long(day);
                    drop.on_hover_text(fill(t().add_on_day, &[&day]));
                }
                continue;
            }
            let room = cell.shrink2(vec2(5.0, 4.0));
            let list = Rect::from_min_max(pos2(room.left(), room.top() + 24.0), room.max);
            let fits = ((list.height() + 3.0) / (CHIP_HEIGHT + 3.0))
                .floor()
                .max(1.0) as usize;
            let shown = cards.len().min(fits);
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(list)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_clip_rect(list.intersect(grid));
            child.spacing_mut().item_spacing.y = 3.0;
            for entry in &cards[..shown] {
                if let Some(action) = chip(
                    &mut child,
                    "day",
                    project,
                    entry,
                    Some(day),
                    today,
                    p,
                    list.width(),
                ) {
                    actions.push(action);
                }
            }
            if shown < cards.len() {
                // At the top of the day, so it takes no card's place.
                let count = cards.len() - shown;
                let more = ui
                    .interact(corner, Id::unique(("calendar-more", day)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(fill(t().cards_hidden, &[&count]));
                let ground = if more.hovered() { p.hover } else { p.chip };
                painter.rect_filled(corner.shrink2(vec2(0.0, 2.0)), 9, ground);
                painter.text(
                    corner.center(),
                    Align2::CENTER_CENTER,
                    format!("+{count}"),
                    semibold(11.0),
                    p.text_secondary,
                );
                egui::Popup::from_toggle_button_response(&more).show(|ui| {
                    ui.set_min_width(220.0);
                    ui.label(
                        RichText::new(crate::model::format_long(day))
                            .font(semibold(13.0))
                            .color(p.ink),
                    );
                    for entry in &cards {
                        if let Some(action) =
                            chip(ui, "more", project, entry, Some(day), today, p, 220.0)
                        {
                            actions.push(action);
                        }
                    }
                });
            }
        }
    }
}

/// A card on the calendar: a colored dot, its title, and the due state as
/// a tint. Drag it to another day, or click to open it.
/// `on` is the day the chip is drawn on: on the days before its due date a
/// card that spans several days is drawn lighter.
/// `place` tells apart the same card in a day and in the list of all its cards.
#[allow(clippy::too_many_arguments)]
fn chip(
    ui: &mut egui::Ui,
    place: &str,
    project: &Project,
    entry: &Entry,
    on: Option<NaiveDate>,
    today: NaiveDate,
    p: Palette,
    width: f32,
) -> Option<CalendarAction> {
    let mut action = None;
    let id = Id::unique(("calendar-card", place, entry.id, on));
    let response = crate::widgets::drag_source(
        ui,
        id,
        CardDrag {
            card_id: entry.id,
            day: on,
        },
        |ui| {
            let (rect, response) = ui.allocate_exact_size(vec2(width, CHIP_HEIGHT), Sense::click());
            let (fill, text) = match entry.state {
                Some(DueState::Overdue) => (p.danger_bg, p.danger),
                Some(DueState::Done) => (p.hover, p.text_tertiary),
                _ => (p.chip, p.ink),
            };
            let before_due = on.is_some() && on != entry.due;
            let fill = if response.hovered() {
                p.hover
            } else if before_due {
                fill.gamma_multiply(0.5)
            } else {
                fill
            };
            let painter = ui.painter();
            painter.rect_filled(rect, 5, fill);
            let mut x = rect.left() + 8.0;
            if let Some(color) = entry.color {
                painter.circle_filled(pos2(x + 3.0, rect.center().y), 3.0, color);
                x += 11.0;
            }
            let title = match (&entry.time, before_due) {
                (Some(time), false) => format!("{time} {}", entry.title),
                _ => entry.title.clone(),
            };
            let mut job = egui::text::LayoutJob::single_section(
                title,
                egui::TextFormat {
                    font_id: FontId::proportional(12.0),
                    color: text,
                    strikethrough: if entry.state == Some(DueState::Done) {
                        Stroke::new(1.0, text)
                    } else {
                        Stroke::NONE
                    },
                    ..Default::default()
                },
            );
            job.wrap.max_width = rect.right() - x - 6.0;
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
            ui.painter().galley(
                pos2(x, rect.center().y - galley.size().y / 2.0),
                galley,
                text,
            );
            if response.clicked() {
                action = Some(CalendarAction::Card(entry.id, CardCommand::Open));
            }
            response.on_hover_text(&entry.title)
        },
    )
    .response;
    response.context_menu(|ui| {
        if let Some(command) = card_menu(ui, project, entry.id, today, p) {
            action = Some(CalendarAction::Card(entry.id, command));
        }
    });
    action
}

fn undated_column(
    ui: &mut egui::Ui,
    rect: Rect,
    project: &Project,
    entries: &[Entry],
    today: NaiveDate,
    p: Palette,
    actions: &mut Vec<CalendarAction>,
) {
    let painter = ui.painter_at(rect.expand(1.0));
    painter.rect_filled(rect, 10, p.column);
    let drop = ui.interact(rect, Id::unique("calendar-undated"), Sense::hover());
    if drop.dnd_hover_payload::<CardDrag>().is_some() {
        painter.rect_stroke(
            rect.shrink(1.0),
            10,
            Stroke::new(1.5, p.focus),
            StrokeKind::Inside,
        );
    }
    if let Some(payload) = drop.dnd_release_payload::<CardDrag>() {
        actions.push(CalendarAction::SetDue(payload.card_id, None));
    }
    let undated: Vec<&Entry> = entries.iter().filter(|e| e.due.is_none()).collect();
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(vec2(10.0, 10.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.horizontal(|ui| {
        ui.label(
            RichText::new(t().no_due_date)
                .font(semibold(13.0))
                .color(p.ink),
        );
        crate::widgets::count_pill(ui, &undated.len().to_string(), p.text_secondary, p.hover);
    });
    child.label(
        RichText::new(t().no_due_date_hint)
            .size(11.5)
            .color(p.text_secondary),
    );
    child.add_space(4.0);
    let width = child.available_width();
    ScrollArea::vertical()
        .id_salt("calendar-undated-scroll")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for entry in undated {
                Frame::new().inner_margin(Margin::ZERO).show(ui, |ui| {
                    if let Some(action) = chip(ui, "undated", project, entry, None, today, p, width)
                    {
                        actions.push(action);
                    }
                });
            }
        });
}
