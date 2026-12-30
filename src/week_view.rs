//! One week of the calendar: the days side by side with their hours. A card
//! with a time stands at that time, as tall as its estimate; the others wait
//! in the strip above. Dropping a card on an hour gives it that time.

use chrono::{Datelike, Duration, NaiveDate, Timelike};
use eframe::egui::{
    self, Align2, CursorIcon, FontId, Id, Rect, ScrollArea, Sense, Stroke, StrokeKind, UiBuilder,
    pos2, vec2,
};

use crate::app::{CardCommand, CardDrag, LevhaApp, card_menu};
use crate::calendar_view::{CHIP_HEIGHT, CalendarAction, Entry, chip};
use crate::i18n::{self, fill, t};
use crate::model::{DueState, TimeOfDay, format_long};
use crate::widgets::semibold;

const HOUR: f32 = 48.0;
/// The hours at the left, and room for the scroll bar at the right.
const GUTTER: f32 = 54.0;
const BAR: f32 = 12.0;
const HEAD: f32 = 44.0;
const DAY: i32 = 24 * 60;
/// Times are set in steps of this many minutes.
const STEP: i32 = 15;
/// How long a card without an estimate stands for.
const USUAL: i32 = 30;
/// Rows the strip shows before it scrolls.
const STRIP_ROWS: usize = 4;

impl LevhaApp {
    pub(crate) fn week_grid(
        &self,
        ui: &mut egui::Ui,
        grid: Rect,
        monday: NaiveDate,
        entries: &[Entry],
        actions: &mut Vec<CalendarAction>,
    ) {
        let p = self.palette;
        let width = (grid.width() - GUTTER - BAR) / 7.0;
        let line = Stroke::new(1.0, p.line);
        let painter = ui.painter_at(grid.expand(1.0));
        painter.rect_filled(grid, 10, p.card);
        painter.rect_stroke(grid, 10, line, StrokeKind::Inside);
        let left = |index: usize| grid.left() + GUTTER + width * index as f32;
        let days: Vec<NaiveDate> = (0..7).map(|n| monday + Duration::days(n)).collect();

        for (index, day) in days.iter().enumerate() {
            let y = grid.top() + HEAD / 2.0;
            painter.text(
                pos2(left(index) + 10.0, y),
                Align2::LEFT_CENTER,
                i18n::upper(t().weekdays[index]),
                semibold(11.0),
                p.text_tertiary,
            );
            let at = pos2(left(index) + width - 20.0, y);
            let now = *day == self.today;
            if now {
                painter.circle_filled(at, 12.0, p.accent);
            }
            painter.text(
                at,
                Align2::CENTER_CENTER,
                day.day().to_string(),
                semibold(13.0),
                if now { p.on_accent } else { p.text_secondary },
            );
        }

        // Cards without a time, and the days before a longer card is due.
        let loose: Vec<Vec<&Entry>> = days
            .iter()
            .map(|day| {
                let on = entries.iter().filter(|entry| entry.spans(*day));
                on.filter(|entry| entry.at.is_none() || entry.due != Some(*day))
                    .collect()
            })
            .collect();
        let most = loose.iter().map(Vec::len).max().unwrap_or(0);
        let height = |rows: usize| rows.max(1) as f32 * (CHIP_HEIGHT + 3.0) + 9.0;
        let strip = Rect::from_min_size(
            pos2(grid.left(), grid.top() + HEAD),
            vec2(grid.width(), height(most.min(STRIP_ROWS))),
        );
        painter.hline(grid.x_range(), strip.top(), line);
        let words = crate::widgets::one_line(
            &painter,
            t().all_day,
            FontId::proportional(10.5),
            p.text_tertiary,
            GUTTER - 10.0,
        );
        painter.galley(
            pos2(grid.left() + 8.0, strip.top() + 9.0),
            words,
            p.text_tertiary,
        );
        let mut top = ui.new_child(UiBuilder::new().max_rect(strip));
        top.set_clip_rect(strip.intersect(ui.clip_rect()));
        ScrollArea::vertical()
            .id_salt("week-strip")
            .auto_shrink([false, false])
            .show(&mut top, |ui| {
                let size = vec2(ui.available_width(), height(most));
                let (area, _) = ui.allocate_exact_size(size, Sense::hover());
                for (index, day) in days.iter().enumerate() {
                    let cell = Rect::from_min_size(
                        pos2(left(index), area.top()),
                        vec2(width, area.height()),
                    );
                    self.strip_day(ui, cell, *day, &loose[index], entries, actions);
                }
            });

        let hours = Rect::from_min_max(pos2(grid.left(), strip.bottom()), grid.max);
        painter.hline(grid.x_range(), hours.top(), line);
        let mut below = ui.new_child(UiBuilder::new().max_rect(hours.shrink2(vec2(0.0, 1.0))));
        let mut scroll = ScrollArea::vertical()
            .id_salt("week-hours")
            .auto_shrink([false, false]);
        // Opens on the morning the first time; later it stays where it was.
        let opened = Id::unique("week-opened");
        if !ui.data(|data| data.get_temp(opened).unwrap_or(false)) {
            ui.data_mut(|data| data.insert_temp(opened, true));
            scroll = scroll.vertical_scroll_offset(7.5 * HOUR);
        }
        scroll.show(&mut below, |ui| {
            let size = vec2(ui.available_width(), 24.0 * HOUR);
            let (area, _) = ui.allocate_exact_size(size, Sense::hover());
            for hour in 0..24 {
                let y = area.top() + hour as f32 * HOUR;
                if hour > 0 {
                    ui.painter()
                        .hline(grid.left() + GUTTER..=grid.right(), y, line);
                    ui.painter().text(
                        pos2(grid.left() + GUTTER - 8.0, y),
                        Align2::RIGHT_CENTER,
                        format!("{hour:02}:00"),
                        FontId::proportional(11.0),
                        p.text_tertiary,
                    );
                }
            }
            for (index, day) in days.iter().enumerate() {
                let cell =
                    Rect::from_min_size(pos2(left(index), area.top()), vec2(width, area.height()));
                self.day_hours(ui, cell, *day, entries, actions);
            }
        });
        for index in 0..7 {
            painter.vline(left(index), strip.top()..=grid.bottom(), line);
        }
    }

    fn strip_day(
        &self,
        ui: &mut egui::Ui,
        cell: Rect,
        day: NaiveDate,
        cards: &[&Entry],
        entries: &[Entry],
        actions: &mut Vec<CalendarAction>,
    ) {
        let p = self.palette;
        let drop = ui.interact(cell, Id::unique(("week-strip-day", day)), Sense::click());
        if drop.dnd_hover_payload::<CardDrag>().is_some() {
            ui.painter().rect_stroke(
                cell.shrink(2.0),
                6,
                Stroke::new(1.5, p.focus),
                StrokeKind::Inside,
            );
        }
        if let Some(drag) = drop.dnd_release_payload::<CardDrag>() {
            actions.push(if drag.held.is_some() {
                // Taken out of the hours.
                CalendarAction::SetDueAt(drag.card_id, day, None)
            } else {
                // Held by an earlier day of its span, it moves by as much.
                let card = entries.iter().find(|entry| entry.id == drag.card_id);
                let due = card.and_then(|entry| entry.due).zip(drag.day);
                let due = due.map_or(day, |(due, held)| due + (day - held));
                CalendarAction::SetDue(drag.card_id, Some(due))
            });
        }
        if drop.clicked() {
            actions.push(CalendarAction::Add(day, None));
        }
        let list = cell.shrink2(vec2(4.0, 5.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(list));
        child.spacing_mut().item_spacing.y = 3.0;
        for entry in cards {
            let chip = chip(
                &mut child,
                "week",
                &self.board,
                entry,
                Some(day),
                self.today,
                p,
                list.width(),
            );
            actions.extend(chip);
        }
    }

    fn day_hours(
        &self,
        ui: &mut egui::Ui,
        cell: Rect,
        day: NaiveDate,
        entries: &[Entry],
        actions: &mut Vec<CalendarAction>,
    ) {
        let p = self.palette;
        let y_of = |minute: i32| cell.top() + minute as f32 / 60.0 * HOUR;
        let minute_at = |y: f32| ((y - cell.top()) / HOUR * 60.0) as i32;
        let drop = ui.interact(cell, Id::unique(("week-day", day)), Sense::click());
        let pointer = ui.ctx().pointer_interact_pos();
        let lands = |held: Option<i32>| {
            pointer.map(|at| snap(minute_at(at.y) - held.unwrap_or(0), STEP, STEP / 2))
        };

        let mut cards: Vec<(&Entry, i32, i32)> = entries
            .iter()
            .filter(|entry| entry.due == Some(day))
            .filter_map(|entry| {
                let at = entry.at?;
                let from = i32::from(at.hour) * 60 + i32::from(at.minute);
                let long = entry.minutes.map_or(USUAL, |minutes| minutes as i32);
                // Never thinner than a line of text.
                Some((entry, from, (from + long.max(USUAL)).min(DAY)))
            })
            .collect();
        cards.sort_by_key(|(entry, from, to)| (*from, -to, entry.id));
        let spans: Vec<(i32, i32)> = cards.iter().map(|(_, from, to)| (*from, *to)).collect();
        for ((entry, from, to), (column, of)) in cards.into_iter().zip(side_by_side(&spans)) {
            let room = cell.width() - 6.0;
            let wide = room / of as f32;
            let rect = Rect::from_min_max(
                pos2(cell.left() + 3.0 + wide * column as f32, y_of(from) + 1.0),
                pos2(
                    cell.left() + 1.0 + wide * (column + 1) as f32,
                    y_of(to) - 1.0,
                ),
            );
            actions.extend(self.block(ui, rect, entry, day, to - from));
        }

        if let Some(drag) = drop.dnd_hover_payload::<CardDrag>()
            && let Some(minute) = lands(drag.held)
        {
            let y = y_of(minute);
            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                Id::unique("week-drop"),
            ));
            let painter = painter.with_clip_rect(ui.clip_rect());
            painter.hline(cell.x_range(), y, Stroke::new(2.0, p.focus));
            let words = painter.layout_no_wrap(time(minute).label(), semibold(11.0), p.on_accent);
            let tag = Rect::from_min_size(
                pos2(cell.left() + 2.0, y - words.size().y - 5.0),
                words.size() + vec2(10.0, 4.0),
            );
            painter.rect_filled(tag, 4, p.accent);
            painter.galley(tag.min + vec2(5.0, 2.0), words, p.on_accent);
        }
        if let Some(drag) = drop.dnd_release_payload::<CardDrag>()
            && let Some(minute) = lands(drag.held)
        {
            actions.push(CalendarAction::SetDueAt(
                drag.card_id,
                day,
                Some(time(minute)),
            ));
        }
        if let Some(at) = pointer.filter(|_| drop.hovered()) {
            let at = time(snap(minute_at(at.y), 30, 0));
            if drop.clicked() {
                actions.push(CalendarAction::Add(day, Some(at)));
            } else if !egui::DragAndDrop::has_any_payload(ui.ctx()) {
                let when = format!("{} {}", format_long(day), at.label());
                drop.on_hover_text_at_pointer(fill(t().add_on_day, &[&when]));
            }
        }

        if day == self.today {
            let now = chrono::Local::now();
            let y = y_of((now.hour() * 60 + now.minute()) as i32);
            ui.painter()
                .hline(cell.x_range(), y, Stroke::new(1.5, p.danger));
            ui.painter()
                .circle_filled(pos2(cell.left(), y), 3.5, p.danger);
        }
    }

    /// A card at its time of day.
    fn block(
        &self,
        ui: &mut egui::Ui,
        rect: Rect,
        entry: &Entry,
        day: NaiveDate,
        minutes: i32,
    ) -> Option<CalendarAction> {
        let p = self.palette;
        let id = Id::unique(("week-card", entry.id));
        // Where it was grabbed, kept from the press on: the hours may scroll
        // under it while it is carried.
        let ctx = ui.ctx().clone();
        let held = if ctx.is_being_dragged(id) {
            ctx.data(|data| data.get_temp(id)).unwrap_or(0)
        } else {
            let press = ctx.input(|input| input.pointer.press_origin());
            let held = press.filter(|at| rect.contains(*at)).map_or(0, |at| {
                (((at.y - rect.top()) / HOUR * 60.0) as i32).clamp(0, minutes)
            });
            ctx.data_mut(|data| data.insert_temp(id, held));
            held
        };
        let drag = CardDrag {
            card_id: entry.id,
            day: Some(day),
            held: Some(held),
        };
        let mut action = None;
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
        let response = crate::widgets::drag_source(&mut child, id, drag, |ui| {
            let (rect, response) = ui.allocate_exact_size(rect.size(), Sense::click());
            let (ground, ink) = match entry.state {
                Some(DueState::Overdue) => (p.danger_bg, p.danger),
                Some(DueState::Done) => (p.hover, p.text_tertiary),
                _ => (p.chip, p.ink),
            };
            let ground = if response.hovered() { p.hover } else { ground };
            let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
            painter.rect(
                rect,
                5,
                ground,
                Stroke::new(1.0, p.card),
                StrokeKind::Outside,
            );
            let stripe = Rect::from_min_size(rect.min, vec2(3.0, rect.height()));
            painter.rect_filled(stripe, 2, entry.color.unwrap_or(p.text_tertiary));
            let at = entry.at.map(TimeOfDay::label).unwrap_or_default();
            let mut job = egui::text::LayoutJob::single_section(
                format!("{at} {}", entry.title),
                egui::TextFormat {
                    font_id: FontId::proportional(11.5),
                    color: ink,
                    strikethrough: if entry.state == Some(DueState::Done) {
                        Stroke::new(1.0, ink)
                    } else {
                        Stroke::NONE
                    },
                    ..Default::default()
                },
            );
            job.wrap.max_width = rect.width() - 11.0;
            job.wrap.max_rows = ((rect.height() - 4.0) / 15.0).floor().max(1.0) as usize;
            let words = ui.fonts_mut(|fonts| fonts.layout_job(job));
            painter.galley(rect.min + vec2(8.0, 3.0), words, ink);
            if response.clicked() {
                action = Some(CalendarAction::Card(entry.id, CardCommand::Open));
            }
            response
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(&entry.title)
        })
        .response;
        response.context_menu(|ui| {
            if let Some(command) = card_menu(ui, &self.board, entry.id, self.today, p) {
                action = Some(CalendarAction::Card(entry.id, command));
            }
        });
        action
    }
}

fn time(minute: i32) -> TimeOfDay {
    TimeOfDay::new((minute / 60) as u8, (minute % 60) as u8)
}

/// To the step below once `lead` minutes are added, within the day.
fn snap(minute: i32, step: i32, lead: i32) -> i32 {
    ((minute + lead).div_euclid(step) * step).clamp(0, DAY - step)
}

/// Cards at the same time stand side by side. For each span, in order of
/// their start: its place and how many share the width.
fn side_by_side(spans: &[(i32, i32)]) -> Vec<(usize, usize)> {
    let mut places = vec![(0, 1); spans.len()];
    let mut group = 0;
    // The end of the last card in each place of the group.
    let mut ends: Vec<i32> = Vec::new();
    for (index, (from, to)) in spans.iter().enumerate() {
        if ends.iter().all(|end| end <= from) {
            // Nothing reaches this far, so a new group begins.
            for place in &mut places[group..index] {
                place.1 = ends.len();
            }
            group = index;
            ends.clear();
        }
        let free = ends.iter().position(|end| end <= from);
        let place = free.unwrap_or(ends.len());
        if place == ends.len() {
            ends.push(*to);
        } else {
            ends[place] = *to;
        }
        places[index].0 = place;
    }
    for place in &mut places[group..] {
        place.1 = ends.len();
    }
    places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_at_the_same_time_share_the_width() {
        let spans = [(540, 600), (550, 570), (570, 600), (600, 630), (700, 730)];
        assert_eq!(
            side_by_side(&spans),
            [(0, 2), (1, 2), (1, 2), (0, 1), (0, 1)]
        );
        assert!(side_by_side(&[]).is_empty());
    }

    #[test]
    fn times_go_in_steps_within_the_day() {
        assert_eq!(snap(67, STEP, STEP / 2), 60);
        assert_eq!(snap(68, STEP, STEP / 2), 75);
        assert_eq!(snap(-40, STEP, STEP / 2), 0);
        assert_eq!(snap(1439, STEP, STEP / 2), 1425);
        assert_eq!(time(snap(605, 30, 0)), TimeOfDay::new(10, 0));
    }
}
