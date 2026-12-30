//! The timeline: cards as bars over the days they take, list by list. A bar
//! moves by dragging it and changes length by either end; arrows run from a
//! card to the ones that wait for it.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Id, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
    UiBuilder, pos2, vec2,
};

use crate::app::{CardCommand, LevhaApp, card_menu};
use crate::i18n::{self, t};
use crate::icons;
use crate::model::{Card, DueState, format_day};
use crate::theme::{Palette, label_color, mix};
use crate::widgets::{one_line, quiet_icon, segmented, semibold};

const NAMES: f32 = 230.0;
const HEAD: f32 = 44.0;
const ROW: f32 = 32.0;
const GROUP: f32 = 34.0;
/// How wide a day is at each zoom step.
const DAY_WIDTHS: [f32; 3] = [40.0, 16.0, 5.0];
/// Grabbing this close to a bar's end changes its length.
const GRIP: f32 = 7.0;

#[derive(Clone, Copy)]
pub(crate) struct Timeline {
    /// The day at the left edge, in days from the common era, with a
    /// fraction so scrolling is smooth. `None` until it is first shown.
    left: Option<f64>,
    zoom: u8,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            left: None,
            zoom: 1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Whole,
    Start,
    End,
}

/// What a drag of `days` does to a bar from `start` to `due`.
fn dragged(start: NaiveDate, due: NaiveDate, part: Part, days: i64) -> (NaiveDate, NaiveDate) {
    let by = |day: NaiveDate| {
        day.checked_add_signed(Duration::days(days))
            .filter(|day| (1..=9999).contains(&day.year()))
            .unwrap_or(day)
    };
    match part {
        Part::Whole => (by(start), by(due)),
        Part::Start => (by(start).min(due), due),
        Part::End => (start, by(due).max(start)),
    }
}

struct Row<'a> {
    card: &'a Card,
    color: Color32,
    waiting: bool,
}

enum Ask {
    Dates(u64, NaiveDate, NaiveDate),
    Card(u64, CardCommand),
}

impl LevhaApp {
    pub(crate) fn timeline(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let today = self.today;
        let Some(project) = self.board.projects.get(&project_id) else {
            return;
        };
        let mut view = self.timeline;
        let mut asks = Vec::new();
        let number = |day: NaiveDate| f64::from(day.num_days_from_ce());

        let mut to_today = false;
        ui.horizontal(|ui| {
            ui.set_height(34.0);
            let button = egui::Button::new(RichText::new(t().today).color(p.ink))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, p.line))
                .corner_radius(6)
                .min_size(vec2(32.0, 28.0));
            to_today = ui.add(button).clicked();
            ui.spacing_mut().item_spacing.x = 2.0;
            let step = f64::from(300.0 / DAY_WIDTHS[usize::from(view.zoom)]).round();
            if quiet_icon(ui, icons::CHEVRON_LEFT, p)
                .on_hover_text(t().timeline_earlier)
                .clicked()
            {
                view.left = view.left.map(|left| left - step);
            }
            if quiet_icon(ui, icons::CHEVRON_RIGHT, p)
                .on_hover_text(t().timeline_later)
                .clicked()
            {
                view.left = view.left.map(|left| left + step);
            }
            ui.add_space(12.0);
            ui.allocate_ui(vec2(240.0, 30.0), |ui| {
                let was = DAY_WIDTHS[usize::from(view.zoom)];
                if segmented(ui, &t().timeline_zoom, &mut view.zoom, p) {
                    // What was in the first third stays about there.
                    let now = DAY_WIDTHS[usize::from(view.zoom)];
                    let at = 250.0;
                    view.left = view
                        .left
                        .map(|left| left + f64::from(at / was) - f64::from(at / now));
                }
            });
        });
        ui.add_space(6.0);

        let full = ui.available_rect_before_wrap();
        let area = Rect::from_min_max(full.min, full.max - vec2(24.0, 4.0));
        ui.allocate_rect(full, Sense::hover());
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 10, p.card);

        let mut groups: Vec<(&str, Vec<Row>)> = Vec::new();
        for column in project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
        {
            let context = crate::filter::Context {
                labels: &project.labels,
                list: &column.title,
            };
            let mut rows: Vec<Row> = column
                .card_ids
                .iter()
                .filter_map(|id| project.cards.get(id))
                .filter(|card| self.filter.matches(card, today, context))
                .map(|card| Row {
                    card,
                    color: card
                        .labels
                        .first()
                        .and_then(|id| project.labels.iter().find(|label| label.id == *id))
                        .map_or(p.focus, |label| label_color(label.color)),
                    waiting: !self.board.waiting_for(card).is_empty(),
                })
                .collect();
            // Dated ones first, in order; the rest keeps the list's order.
            rows.sort_by_key(|row| {
                let start = row.card.start.or(row.card.due);
                (start.is_none(), start, row.card.due)
            });
            if !rows.is_empty() {
                groups.push((&column.title, rows));
            }
        }
        if groups.is_empty() {
            let middle = area.center();
            for (dy, text, font, color) in [
                (-10.0, t().timeline_empty, semibold(15.0), p.ink),
                (
                    12.0,
                    t().timeline_empty_hint,
                    FontId::proportional(13.0),
                    p.text_secondary,
                ),
            ] {
                painter.text(
                    middle + vec2(0.0, dy),
                    Align2::CENTER_CENTER,
                    text,
                    font,
                    color,
                );
            }
            return;
        }

        let wide = DAY_WIDTHS[usize::from(view.zoom)];
        let names = NAMES.min(area.width() * 0.32);
        let days = Rect::from_min_max(pos2(area.left() + names, area.top()), area.max);
        if view.left.is_none() || to_today {
            view.left = Some(number(today) - f64::from(days.width() / wide * 0.25).round());
        }
        // The wheel goes down the rows; sideways or with Shift, through time.
        if ui.rect_contains_pointer(area) {
            let sideways = ui.input(|input| input.smooth_scroll_delta().x);
            view.left = view.left.map(|left| left - f64::from(sideways / wide));
        }
        let left = view.left.unwrap_or_default();
        let x_of = |day: NaiveDate| days.left() + ((number(day) - left) as f32) * wide;
        let day_at = |x: f32| {
            let n = (left + f64::from((x - days.left()) / wide)).floor();
            NaiveDate::from_num_days_from_ce_opt(n as i32)
        };

        day_grid(&painter, area, days, view.zoom, left, today, p);

        let body = Rect::from_min_max(pos2(area.left(), area.top() + HEAD), area.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(body));
        child.set_clip_rect(body.intersect(ui.clip_rect()));
        egui::ScrollArea::vertical()
            .id_salt(("timeline-rows", project_id))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let mut bars: BTreeMap<u64, Rect> = BTreeMap::new();
                for (title, rows) in &groups {
                    let (head, _) =
                        ui.allocate_exact_size(vec2(body.width(), GROUP), Sense::hover());
                    let words = one_line(ui.painter(), title, semibold(12.0), p.ink, names - 24.0);
                    ui.painter().galley(
                        pos2(head.left() + 14.0, head.bottom() - words.size().y - 7.0),
                        words,
                        p.ink,
                    );
                    for row in rows {
                        let (rect, line) =
                            ui.allocate_exact_size(vec2(body.width(), ROW), Sense::click());
                        let id = row.card.id;
                        // Out of sight, only its place counts, for the arrows.
                        let held = ui.ctx().is_being_dragged(Id::unique(("timeline-bar", id)));
                        if !ui.is_rect_visible(rect) && !held {
                            if let Some(due) = row.card.due {
                                let start = row.card.start.unwrap_or(due);
                                let lane =
                                    Rect::from_min_max(pos2(days.left(), rect.top()), rect.max);
                                bars.insert(id, bar_place(&x_of, (start, due), lane, wide));
                            }
                            continue;
                        }
                        // The line under everything the row shows.
                        ui.painter()
                            .hline(rect.x_range(), rect.top(), Stroke::new(1.0, p.line));
                        if ui.rect_contains_pointer(rect) {
                            ui.painter()
                                .rect_filled(rect, 0, p.hover.gamma_multiply(0.5));
                        }
                        let name_width = names - 28.0 - if row.waiting { 18.0 } else { 0.0 };
                        let done = row.card.due_done;
                        let ink = if done { p.text_tertiary } else { p.ink };
                        let font = FontId::proportional(13.0);
                        let words = one_line(ui.painter(), &row.card.title, font, ink, name_width);
                        ui.painter().galley(
                            pos2(rect.left() + 14.0, rect.center().y - words.size().y / 2.0),
                            words,
                            ink,
                        );
                        if row.waiting {
                            ui.painter().text(
                                pos2(days.left() - 14.0, rect.center().y),
                                Align2::CENTER_CENTER,
                                icons::LOCK,
                                icons::font(12.0),
                                p.warning,
                            );
                        }
                        line.context_menu(|ui| {
                            if let Some(command) = card_menu(ui, &self.board, id, today, p) {
                                asks.push(Ask::Card(id, command));
                            }
                        });
                        let over_days = line
                            .hover_pos()
                            .filter(|pos| pos.x >= days.left())
                            .and_then(|pos| day_at(pos.x));
                        let lane = Rect::from_min_max(pos2(days.left(), rect.top()), rect.max);
                        let Some(due) = row.card.due else {
                            // A day without a bar yet: a click puts one there.
                            if let Some(day) = over_days {
                                let ghost = Rect::from_min_size(
                                    pos2(x_of(day), rect.top() + 6.0),
                                    vec2(wide.max(8.0), ROW - 12.0),
                                );
                                ui.painter()
                                    .with_clip_rect(lane.intersect(ui.clip_rect()))
                                    .rect(
                                        ghost,
                                        4,
                                        p.chip,
                                        Stroke::new(1.0, p.line_strong),
                                        StrokeKind::Inside,
                                    );
                                if line.clicked() {
                                    asks.push(Ask::Dates(id, day, day));
                                }
                                line.on_hover_text(format!(
                                    "{}\n{}",
                                    format_day(day, today),
                                    t().timeline_set
                                ));
                            } else if line.clicked() {
                                asks.push(Ask::Card(id, CardCommand::Open));
                            }
                            continue;
                        };
                        if line.clicked() {
                            asks.push(Ask::Card(id, CardCommand::Open));
                        }
                        let start = row.card.start.unwrap_or(due);
                        let (rect, ask) = bar(ui, row, (start, due), lane, wide, &x_of, today, p);
                        bars.insert(id, rect);
                        asks.extend(ask);
                    }
                }
                ui.add_space(24.0);
                let lanes = Rect::from_min_max(pos2(days.left(), body.top()), body.max);
                let painter = ui.painter().with_clip_rect(lanes.intersect(ui.clip_rect()));
                for row in groups.iter().flat_map(|(_, rows)| rows) {
                    let Some(to) = bars.get(&row.card.id) else {
                        continue;
                    };
                    for from in row.card.blocked_by.iter().filter_map(|id| bars.get(id)) {
                        let late = from.right() > to.left() + 1.0 && row.waiting;
                        let color = if late { p.danger } else { p.text_tertiary };
                        arrow(&painter, from.right_center(), to.left_center(), color);
                    }
                }
            });
        painter.vline(days.left(), area.y_range(), Stroke::new(1.0, p.line));
        painter.rect_stroke(area, 10, Stroke::new(1.0, p.line), StrokeKind::Inside);

        self.timeline = view;
        let ctx = ui.ctx().clone();
        for ask in asks {
            match ask {
                Ask::Dates(card, start, due) => {
                    if self.board.set_dates(project_id, card, start, due) {
                        self.touch();
                    }
                }
                Ask::Card(card, command) => self.run_card_command(&ctx, project_id, card, command),
            }
        }
    }
}

fn bar_place(
    x_of: &dyn Fn(NaiveDate) -> f32,
    (start, due): (NaiveDate, NaiveDate),
    lane: Rect,
    wide: f32,
) -> Rect {
    let (from, to) = (x_of(start), x_of(due) + wide);
    Rect::from_min_max(
        pos2(from + 1.0, lane.top() + 5.0),
        pos2((to - 1.0).max(from + 7.0), lane.bottom() - 5.0),
    )
}

/// One card's bar. While it is dragged it is drawn where it would land, and
/// the card changes once it is let go.
#[allow(clippy::too_many_arguments)]
fn bar(
    ui: &mut egui::Ui,
    row: &Row,
    (start, due): (NaiveDate, NaiveDate),
    lane: Rect,
    wide: f32,
    x_of: &dyn Fn(NaiveDate) -> f32,
    today: NaiveDate,
    p: Palette,
) -> (Rect, Option<Ask>) {
    let card = row.card;
    let place = |start, due| bar_place(x_of, (start, due), lane, wide);
    let still = place(start, due);
    let id = Id::unique(("timeline-bar", card.id));
    let seen = still.expand2(vec2(3.0, 0.0)).intersect(lane);
    let response = ui.interact(seen, id, Sense::click_and_drag());
    // Which part was grabbed is decided once, where the press began.
    let part_at = |x: f32| {
        let grip = GRIP.min(still.width() / 3.0);
        if x > still.right() - grip {
            Part::End
        } else if x < still.left() + grip {
            Part::Start
        } else {
            Part::Whole
        }
    };
    // On the frame of the release the pointer no longer knows where it was
    // pressed, so the drag is kept from the frame before.
    if response.dragged()
        && let Some(from) = ui.input(|input| input.pointer.press_origin())
        && let Some(to) = ui.ctx().pointer_interact_pos()
    {
        ui.data_mut(|data| data.insert_temp(id, (from.x, to.x - from.x)));
    }
    let drag: Option<(f32, f32)> = (response.dragged() || response.drag_stopped())
        .then(|| ui.data(|data| data.get_temp(id)))
        .flatten();
    if response.drag_stopped() {
        ui.data_mut(|data| data.remove::<(f32, f32)>(id));
    }
    let part = match drag {
        Some((from, _)) => part_at(from),
        None => response
            .hover_pos()
            .map_or(Part::Whole, |pos| part_at(pos.x)),
    };
    let moved = drag.map_or(0.0, |(_, moved)| moved);
    let days = (moved / wide).round() as i64;
    let mut ask = None;
    let (mut from, mut to) = (start, due);
    if response.dragged() || response.drag_stopped() {
        (from, to) = dragged(start, due, part, days);
        if response.drag_stopped() && (from, to) != (start, due) {
            ask = Some(Ask::Dates(card.id, from, to));
        }
    }
    let rect = place(from, to);
    let done = card.due_done;
    let ground = if done {
        mix(p.card, p.success, 0.25)
    } else {
        mix(p.card, row.color, if p.dark { 0.45 } else { 0.32 })
    };
    let painter = ui.painter().with_clip_rect(lane.intersect(ui.clip_rect()));
    let edge = if card.due_state(today) == Some(DueState::Overdue) {
        Stroke::new(1.5, p.danger)
    } else if response.hovered() || response.dragged() {
        Stroke::new(1.0, p.line_strong)
    } else {
        Stroke::NONE
    };
    painter.rect(rect, 5, ground, edge, StrokeKind::Inside);
    if let Some((done, total)) = card.progress().filter(|_| rect.width() > 24.0) {
        // How much of the checklist is done, along the bottom.
        let line = Rect::from_min_size(
            pos2(rect.left() + 5.0, rect.bottom() - 4.0),
            vec2((rect.width() - 10.0) * done as f32 / total as f32, 2.0),
        );
        painter.rect_filled(line, 1, p.success);
    }
    if response.dragged() {
        let text = if from == to {
            format_day(to, today)
        } else {
            format!("{} – {}", format_day(from, today), format_day(to, today))
        };
        let words = painter.layout_no_wrap(text, semibold(12.0), p.ink);
        let at = pos2(rect.right() + 8.0, rect.center().y - words.size().y / 2.0);
        let back = Rect::from_min_size(at, words.size()).expand2(vec2(5.0, 2.0));
        painter.rect_filled(back, 4, p.raised);
        painter.galley(at, words, p.ink);
    }
    let cursor = match part {
        Part::Whole if response.dragged() => CursorIcon::Grabbing,
        Part::Whole => CursorIcon::Grab,
        _ => CursorIcon::ResizeHorizontal,
    };
    if response.clicked() {
        ask = Some(Ask::Card(card.id, CardCommand::Open));
    }
    let still = !response.dragged();
    let response = response.on_hover_cursor(cursor);
    if still {
        response.on_hover_text(format!(
            "{}\n{}\n{}",
            card.title,
            crate::model::schedule_text(card, today, false),
            t().timeline_drag
        ));
    }
    (rect, ask)
}

/// Months above, days or weeks below, weekends shaded and today marked.
fn day_grid(
    painter: &egui::Painter,
    area: Rect,
    days: Rect,
    zoom: u8,
    left: f64,
    today: NaiveDate,
    p: Palette,
) {
    let wide = DAY_WIDTHS[usize::from(zoom)];
    let painter = painter.with_clip_rect(days);
    let first = left.floor() as i32;
    let count = (days.width() / wide).ceil() as i32 + 2;
    let line = Stroke::new(1.0, p.line);
    let below = days.top() + HEAD;
    let mut month: Option<(NaiveDate, f32)> = None;
    let mut months: Vec<(NaiveDate, f32, f32)> = Vec::new();
    for n in first..first + count {
        let Some(day) = NaiveDate::from_num_days_from_ce_opt(n) else {
            continue;
        };
        let x = days.left() + ((f64::from(n) - left) as f32) * wide;
        let weekend = matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
        if weekend && zoom < 2 {
            let shade = Rect::from_min_max(pos2(x, below), pos2(x + wide, days.bottom()));
            painter.rect_filled(shade, 0, p.board);
        }
        let new_month = day.day() == 1;
        if new_month {
            painter.vline(x, days.y_range(), Stroke::new(1.0, p.line_strong));
        } else if zoom == 0 || (zoom == 1 && day.weekday() == Weekday::Mon) {
            painter.vline(x, below..=days.bottom(), line);
        }
        if new_month || month.is_none() {
            if let Some((start, from)) = month.take() {
                months.push((start, from, x));
            }
            month = Some((day, x.max(days.left())));
        }
        let shown = match zoom {
            0 => true,
            1 => day.weekday() == Weekday::Mon,
            _ => false,
        };
        if day == today {
            let center = pos2(x + wide / 2.0, below - 11.0);
            if zoom < 2 {
                painter.circle_filled(center, 10.0, p.accent);
                let font = semibold(11.0);
                let text = day.day().to_string();
                painter.text(center, Align2::CENTER_CENTER, text, font, p.on_accent);
            }
            let mark = Stroke::new(1.5, p.accent);
            painter.vline(x + wide / 2.0, below..=days.bottom(), mark);
        } else if shown && (day - today).num_days().abs() * wide as i64 > 20 {
            painter.text(
                pos2(x + wide / 2.0, below - 11.0),
                Align2::CENTER_CENTER,
                day.day().to_string(),
                FontId::proportional(11.0),
                if weekend {
                    p.text_tertiary
                } else {
                    p.text_secondary
                },
            );
        }
    }
    if let Some((start, from)) = month {
        months.push((start, from, days.right()));
    }
    for (month, from, to) in months {
        let name = i18n::format_month_in(i18n::current(), month);
        let words = painter.layout_no_wrap(name, semibold(12.0), p.ink);
        // Without the year where the month is narrow.
        let words = if words.size().x + 14.0 > to - from {
            let short = t().months_short[month.month0() as usize].to_owned();
            painter.layout_no_wrap(short, semibold(11.0), p.ink)
        } else {
            words
        };
        if words.size().x + 6.0 <= to - from {
            painter.galley(pos2(from + 7.0, days.top() + 5.0), words, p.ink);
        }
    }
    painter
        .with_clip_rect(area)
        .hline(area.x_range(), below, line);
}

/// From the end of one bar to the start of the next, with square turns.
fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2, color: Color32) {
    let line = Stroke::new(1.5, color);
    let tip = pos2(to.x - 1.0, to.y);
    let points = if from.x + 14.0 <= to.x {
        let turn = from.x + 7.0;
        vec![from, pos2(turn, from.y), pos2(turn, to.y), tip]
    } else {
        // Back around: down between the rows, then in from the left.
        let middle = if to.y > from.y {
            from.y + ROW / 2.0
        } else {
            from.y - ROW / 2.0
        };
        let (out, back) = (from.x + 7.0, to.x - 10.0);
        vec![
            from,
            pos2(out, from.y),
            pos2(out, middle),
            pos2(back, middle),
            pos2(back, to.y),
            tip,
        ]
    };
    painter.add(egui::Shape::line(points, line));
    painter.add(egui::Shape::convex_polygon(
        vec![tip, tip + vec2(-6.0, -4.0), tip + vec2(-6.0, 4.0)],
        color,
        Stroke::NONE,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_never_turns_inside_out() {
        let day = |d| NaiveDate::from_ymd_opt(2027, 1, d).unwrap();
        let bar = |part, days| dragged(day(5), day(10), part, days);
        assert_eq!(bar(Part::Whole, 3), (day(8), day(13)));
        assert_eq!(bar(Part::Start, 9), (day(10), day(10)));
        assert_eq!(bar(Part::Start, -2), (day(3), day(10)));
        assert_eq!(bar(Part::End, -9), (day(5), day(5)));
        assert_eq!(bar(Part::End, 4), (day(5), day(14)));
    }
}
