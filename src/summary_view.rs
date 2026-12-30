//! The summary of a project: a few numbers, cards finished per week, cards
//! per list and the cards that are the furthest past their date. The numbers
//! come from `stats`, which is plain data so it can be tested.

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use eframe::egui::{self, Align2, CursorIcon, Frame, Margin, RichText, Sense, Stroke, vec2};

use crate::app::LevhaApp;
use crate::i18n::t;
use crate::model::{Activity, Board, Card, Column, DueState, Project, format_day};
use crate::theme::Palette;
use crate::timelog::clock;
use crate::widgets::{badge, due_colors, due_icon, medium, semibold};

const WEEKS: usize = 8;
const MOST_OVERDUE: usize = 5;

pub(crate) struct Stats {
    pub done_this_week: usize,
    pub overdue: usize,
    pub open: usize,
    pub due_this_week: usize,
    /// Monday of each of the last eight weeks, the current one last, and the
    /// cards finished in it.
    pub weekly: [(NaiveDate, usize); WEEKS],
    pub per_list: Vec<(String, usize)>,
    /// Card id, title and due date, oldest due date first.
    pub most_overdue: Vec<(u64, String, NaiveDate)>,
}

fn local_date(unix: i64) -> Option<NaiveDate> {
    Local
        .timestamp_opt(unix, 0)
        .single()
        .map(|time| time.date_naive())
}

/// The days a card was finished on: moved into the last list, or completed
/// (a repeating card restarts instead of moving).
fn completion_days(card: &Card, done_list: Option<&Column>) -> Vec<NaiveDate> {
    card.activity
        .iter()
        .filter_map(|activity| match activity {
            Activity::Completed { at } => local_date(*at),
            Activity::Moved { at, to, to_id, .. }
                if done_list.is_some_and(|list| match to_id {
                    Some(id) => *id == list.id,
                    None => *to == list.title,
                }) =>
            {
                local_date(*at)
            }
            _ => None,
        })
        .collect()
}

pub(crate) fn stats(project: &Project, today: NaiveDate) -> Stats {
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let mut weekly = [(monday, 0); WEEKS];
    for (index, slot) in weekly.iter_mut().enumerate() {
        slot.0 = monday - Duration::days(7 * (WEEKS - 1 - index) as i64);
    }
    let done_list = project
        .column_order
        .last()
        .and_then(|id| project.columns.get(id));

    let mut stats = Stats {
        done_this_week: 0,
        overdue: 0,
        open: 0,
        due_this_week: 0,
        weekly,
        per_list: Vec::new(),
        most_overdue: Vec::new(),
    };

    // Finished cards, archived ones included.
    let week_start = today - Duration::days(6);
    for card in project.cards.values() {
        let days = completion_days(card, done_list);
        if days.iter().any(|day| (week_start..=today).contains(day)) {
            stats.done_this_week += 1;
        }
        for (start, count) in &mut stats.weekly {
            let end = *start + Duration::days(6);
            if days.iter().any(|day| (*start..=end).contains(day)) {
                *count += 1;
            }
        }
    }

    // Cards in lists. The last list holds the finished ones, so its cards
    // aren't open, unless it is the only list. Overdue and due dates are
    // counted in every list, the same way as the status bar and the table.
    let last = match project.column_order.len() {
        0 | 1 => usize::MAX,
        count => count - 1,
    };
    let week_end = today + Duration::days(6);
    let mut overdue = Vec::new();
    for (index, column) in project
        .column_order
        .iter()
        .filter_map(|id| project.columns.get(id))
        .enumerate()
    {
        let cards = column
            .card_ids
            .iter()
            .filter_map(|id| project.cards.get(id));
        stats
            .per_list
            .push((column.title.clone(), cards.clone().count()));
        for card in cards {
            if index != last && !card.due_done {
                stats.open += 1;
            }
            let Some(due) = card.due.filter(|_| !card.due_done) else {
                continue;
            };
            if due < today {
                overdue.push((card.id, card.title.clone(), due));
            } else if due <= week_end {
                stats.due_this_week += 1;
            }
        }
    }
    stats.overdue = overdue.len();
    overdue.sort_by_key(|(id, _, due)| (*due, *id));
    overdue.truncate(MOST_OVERDUE);
    stats.most_overdue = overdue;
    stats
}

/// How many cards the time section names.
const MOST_WORKED: usize = 8;

/// Time worked, in seconds. The weeks begin on Monday.
struct TimeStats {
    this_week: i64,
    last_week: i64,
    all: i64,
    /// This project's cards worked on this week, the most first.
    cards: Vec<(String, usize)>,
    /// Every project worked on this week.
    projects: Vec<(String, usize)>,
}

fn time_stats(board: &Board, project_id: u64, today: NaiveDate, now: i64) -> TimeStats {
    let monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
    let before = monday - Duration::days(7);
    let mut stats = TimeStats {
        this_week: 0,
        last_week: 0,
        all: 0,
        cards: Vec::new(),
        projects: Vec::new(),
    };
    for project in board.projects.values() {
        let own = project.id == project_id;
        let mut in_project = 0;
        for card in project.cards.values() {
            let mut in_week = card.timer_since.map_or(0, |since| (now - since).max(0));
            if own {
                stats.all += card.worked(now);
            }
            for entry in &card.time_log {
                let Some(day) = local_date(entry.at) else {
                    continue;
                };
                let seconds = i64::from(entry.seconds);
                if day >= monday {
                    in_week += seconds;
                } else if own && day >= before {
                    stats.last_week += seconds;
                }
            }
            in_project += in_week;
            if own && in_week >= 60 {
                stats.cards.push((card.title.clone(), in_week as usize));
            }
        }
        if own {
            stats.this_week = in_project;
        }
        if in_project >= 60 {
            stats
                .projects
                .push((project.name.clone(), in_project as usize));
        }
    }
    for rows in [&mut stats.cards, &mut stats.projects] {
        rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    }
    stats.cards.truncate(MOST_WORKED);
    stats
}

/// The top of the chart: the largest count rounded up to 4, 8, 12, 20, 40…
/// so that half of it is a whole number too.
fn chart_max(largest: usize) -> usize {
    let largest = largest.max(4);
    let step = match largest {
        0..=4 => 4,
        5..=8 => 8,
        9..=12 => 12,
        13..=20 => 20,
        _ => {
            let magnitude = 10usize.pow(largest.ilog10());
            largest.div_ceil(magnitude) * magnitude
        }
    };
    step.next_multiple_of(2)
}

impl LevhaApp {
    pub(crate) fn summary(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let today = self.today;
        let Some(project) = self.board.projects.get(&project_id) else {
            return;
        };
        let stats = stats(project, today);
        let time = time_stats(&self.board, project_id, today, crate::store::now_unix());
        let mut open = None;
        let mut filter_by = None;

        egui::ScrollArea::vertical()
            .id_salt(("summary", project_id))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(4.0);
                // Leave the same right margin as the other views.
                let width = (ui.available_width() - 24.0).max(200.0);
                ui.set_max_width(width);
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);

                // Number tiles.
                let tiles = [
                    (t().done_this_week, stats.done_this_week, p.success),
                    (
                        t().overdue_count_title,
                        stats.overdue,
                        if stats.overdue > 0 { p.danger } else { p.ink },
                    ),
                    (t().open_cards, stats.open, p.ink),
                    (t().due_this_week, stats.due_this_week, p.ink),
                ];
                let mut show = None;
                let gap = 12.0;
                // Two by two where four in a row would cut the words short.
                let in_row = if width < 860.0 { 2 } else { 4 };
                let tile_width = (width + gap) / in_row as f32 - gap;
                for row in 0..tiles.len() / in_row {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (index, (label, value, color)) in tiles
                            .into_iter()
                            .enumerate()
                            .skip(row * in_row)
                            .take(in_row)
                        {
                            let tile = ui.allocate_ui_with_layout(
                                vec2(tile_width, 78.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    card_frame(p).show(ui, |ui| {
                                        ui.set_min_size(vec2(tile_width - 34.0, 46.0));
                                        ui.set_max_width(tile_width - 34.0);
                                        ui.label(
                                            RichText::new(value.to_string())
                                                .font(semibold(26.0))
                                                .color(color),
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(label)
                                                    .size(12.0)
                                                    .color(p.text_secondary),
                                            )
                                            .truncate(),
                                        );
                                    });
                                },
                            );
                            // Late and coming cards open as a list of them.
                            let query = match index {
                                1 => "date:overdue",
                                3 => "date:week",
                                _ => continue,
                            };
                            if value == 0 {
                                continue;
                            }
                            let tile = tile
                                .response
                                .interact(Sense::click())
                                .on_hover_cursor(CursorIcon::PointingHand);
                            if tile.hovered() {
                                ui.painter().rect_stroke(
                                    tile.rect,
                                    10,
                                    Stroke::new(1.0, p.line_strong),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            if tile.clicked() {
                                show = Some(query);
                            }
                        }
                    });
                }
                if let Some(query) = show {
                    filter_by = Some(query);
                }

                // Done per week.
                section(ui, p, width, t().done_per_week, |ui| {
                    if stats.weekly.iter().all(|(_, count)| *count == 0) {
                        empty_line(ui, p);
                    } else {
                        weekly_chart(ui, p, &stats.weekly, today);
                    }
                });

                // Cards per list.
                section(ui, p, width, t().cards_per_list, |ui| {
                    if stats.per_list.is_empty() {
                        empty_line(ui, p);
                    } else {
                        list_bars(ui, p, &stats.per_list);
                    }
                });

                // Time worked.
                section(ui, p, width, t().time_worked, |ui| {
                    let time = &time;
                    if time.all == 0 {
                        ui.label(
                            RichText::new(t().no_time_yet)
                                .size(12.5)
                                .color(p.text_secondary),
                        );
                        return;
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 28.0;
                        for (label, seconds) in [
                            (t().time_this_week, time.this_week),
                            (t().time_last_week, time.last_week),
                            (t().time_all, time.all),
                        ] {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                let text = RichText::new(clock(seconds));
                                ui.label(text.font(semibold(20.0)).color(p.ink));
                                let text = RichText::new(label);
                                ui.label(text.size(12.0).color(p.text_secondary));
                            });
                        }
                    });
                    for (title, rows) in [
                        (t().time_by_card, &time.cards),
                        (t().time_by_project, &time.projects),
                    ] {
                        if !rows.is_empty() {
                            crate::widgets::overline(ui, title, p);
                            bars(ui, p, rows, |seconds| clock(seconds as i64));
                        }
                    }
                });

                // Most overdue.
                section(ui, p, width, t().most_overdue, |ui| {
                    if stats.most_overdue.is_empty() {
                        ui.label(
                            RichText::new(t().nothing_overdue)
                                .size(12.5)
                                .color(p.text_secondary),
                        );
                    }
                    for (id, title, due) in &stats.most_overdue {
                        if overdue_row(ui, p, title, *due, today) {
                            open = Some(*id);
                        }
                    }
                });
                ui.add_space(16.0);
            });
        if let Some(query) = filter_by {
            self.filter.clear();
            self.filter.text = query.to_owned();
            self.board_mode = crate::app::BoardMode::Table;
        }
        if let Some(id) = open {
            self.open_card(id);
        }
    }
}

fn left_aligned(rect: egui::Rect) -> egui::UiBuilder {
    egui::UiBuilder::new()
        .max_rect(rect)
        .layout(egui::Layout::left_to_right(egui::Align::Center))
}

fn card_frame(p: Palette) -> Frame {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(16, 12))
}

fn section(
    ui: &mut egui::Ui,
    p: Palette,
    width: f32,
    title: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    card_frame(p).show(ui, |ui| {
        ui.set_width(width - 34.0);
        ui.label(RichText::new(title).font(semibold(14.0)).color(p.ink));
        ui.add_space(6.0);
        body(ui);
    });
}

fn empty_line(ui: &mut egui::Ui, p: Palette) {
    ui.label(
        RichText::new(t().summary_empty)
            .size(12.5)
            .color(p.text_secondary),
    );
}

fn weekly_chart(ui: &mut egui::Ui, p: Palette, weekly: &[(NaiveDate, usize)], today: NaiveDate) {
    let top = chart_max(weekly.iter().map(|(_, count)| *count).max().unwrap_or(0));
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 190.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let left = 28.0;
    let bottom = 22.0;
    let plot = egui::Rect::from_min_max(
        egui::pos2(rect.left() + left, rect.top() + 14.0),
        egui::pos2(rect.right(), rect.bottom() - bottom),
    );
    let y_of = |value: f32| plot.bottom() - plot.height() * value / top as f32;

    for value in [0, top / 2, top] {
        let y = y_of(value as f32);
        painter.line_segment(
            [egui::pos2(plot.left(), y), egui::pos2(plot.right(), y)],
            Stroke::new(1.0, p.line),
        );
        painter.text(
            egui::pos2(plot.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            value.to_string(),
            egui::FontId::proportional(11.0),
            p.text_tertiary,
        );
    }

    let slot = plot.width() / weekly.len() as f32;
    let bar_width = (slot * 0.55).min(48.0);
    for (index, (monday, count)) in weekly.iter().enumerate() {
        let center = plot.left() + slot * (index as f32 + 0.5);
        let current = index + 1 == weekly.len();
        let color = if current { p.ink } else { p.line_strong };
        let top_y = y_of(*count as f32);
        if *count > 0 {
            let bar = egui::Rect::from_min_max(
                egui::pos2(center - bar_width / 2.0, top_y),
                egui::pos2(center + bar_width / 2.0, plot.bottom()),
            );
            painter.rect_filled(bar, 3, color);
        }
        painter.text(
            egui::pos2(center, top_y - 3.0),
            Align2::CENTER_BOTTOM,
            count.to_string(),
            medium(11.5),
            if current { p.ink } else { p.text_secondary },
        );
        painter.text(
            egui::pos2(center, plot.bottom() + 5.0),
            Align2::CENTER_TOP,
            format_day(*monday, today),
            egui::FontId::proportional(11.0),
            if current { p.ink } else { p.text_tertiary },
        );
    }
}

fn list_bars(ui: &mut egui::Ui, p: Palette, lists: &[(String, usize)]) {
    bars(ui, p, lists, |count| count.to_string());
}

fn bars(ui: &mut egui::Ui, p: Palette, lists: &[(String, usize)], shown: impl Fn(usize) -> String) {
    let largest = lists
        .iter()
        .map(|(_, count)| *count)
        .max()
        .unwrap_or(0)
        .max(1);
    let name_width = (ui.available_width() * 0.25).clamp(90.0, 200.0);
    for (name, count) in lists {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        let painter = ui.painter_at(rect);
        let name_rect = egui::Rect::from_min_size(rect.min, vec2(name_width - 8.0, rect.height()));
        ui.scope_builder(left_aligned(name_rect), |ui| {
            ui.add(
                egui::Label::new(RichText::new(name).size(12.5).color(p.text_secondary)).truncate(),
            );
        });
        let track = egui::Rect::from_min_max(
            egui::pos2(rect.left() + name_width, rect.center().y - 5.0),
            egui::pos2(rect.right() - 48.0, rect.center().y + 5.0),
        );
        painter.rect_filled(track, 5, p.hover);
        if *count > 0 {
            let fill = egui::Rect::from_min_size(
                track.min,
                vec2(
                    (track.width() * *count as f32 / largest as f32).max(10.0),
                    track.height(),
                ),
            );
            painter.rect_filled(fill, 5, p.line_strong);
        }
        painter.text(
            egui::pos2(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
            shown(*count),
            medium(12.5),
            p.ink,
        );
    }
}

/// One overdue card; true when it was clicked.
fn overdue_row(
    ui: &mut egui::Ui,
    p: Palette,
    title: &str,
    due: NaiveDate,
    today: NaiveDate,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
        ui.painter().rect_filled(rect, 6, p.hover);
    }
    let (fill, color) = due_colors(DueState::Overdue, p);
    let mut right = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(vec2(6.0, 0.0)))
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    let text = RichText::new(format_day(due, today))
        .size(12.0)
        .color(color);
    let chip = badge(&mut right, due_icon(DueState::Overdue), text, color, fill).rect;
    let title_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 8.0, rect.top()),
        egui::pos2(chip.left() - 8.0, rect.bottom()),
    );
    ui.scope_builder(left_aligned(title_rect), |ui| {
        ui.add(
            egui::Label::new(RichText::new(title).size(13.0).color(p.ink))
                .truncate()
                .selectable(false),
        );
    });
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Board;

    fn at(date: NaiveDate) -> i64 {
        Local
            .from_local_datetime(&date.and_hms_opt(12, 0, 0).unwrap())
            .unwrap()
            .timestamp()
    }

    fn day(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    // 2026-11-25 is a Wednesday.
    fn today() -> NaiveDate {
        day(11, 25)
    }

    #[test]
    fn counts_numbers_and_ranks_the_overdue() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let [todo, doing, done] = [0, 1, 2].map(|i| board.projects[&id].column_order[i]);
        let mut cards = Vec::new();
        for (column, title, due) in [
            (todo, "late", Some(day(11, 10))),
            (todo, "later", Some(day(11, 20))),
            (doing, "today", Some(today())),
            (doing, "edge", Some(day(12, 1))),
            (doing, "far", Some(day(12, 2))),
            (done, "finished", Some(day(11, 1))),
        ] {
            let card = board.add_card(id, column, title, "", 0).unwrap();
            board
                .projects
                .get_mut(&id)
                .unwrap()
                .cards
                .get_mut(&card)
                .unwrap()
                .due = due;
            cards.push(card);
        }
        // A finished-by-tick card does not count as overdue.
        let ticked = board.add_card(id, todo, "ticked", "", 0).unwrap();
        {
            let card = board
                .projects
                .get_mut(&id)
                .unwrap()
                .cards
                .get_mut(&ticked)
                .unwrap();
            card.due = Some(day(11, 2));
            card.due_done = true;
        }
        let stats = stats(&board.projects[&id], today());
        assert_eq!(stats.open, 5, "the ticked card is done");
        // Overdue counts every list, as the status bar does: the card left
        // undone in the last list counts too.
        assert_eq!(stats.overdue, 3);
        assert_eq!(stats.due_this_week, 2);
        let order: Vec<_> = stats
            .most_overdue
            .iter()
            .map(|row| row.1.as_str())
            .collect();
        assert_eq!(order, ["finished", "late", "later"]);
        assert_eq!(stats.most_overdue[1].2, day(11, 10));
        let lists: Vec<_> = stats.per_list.iter().map(|(_, n)| *n).collect();
        assert_eq!(lists, [3, 3, 1]);
    }

    #[test]
    fn most_overdue_keeps_the_five_oldest() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        for n in 1..=7 {
            let card = board.add_card(id, todo, &format!("c{n}"), "", 0).unwrap();
            board
                .projects
                .get_mut(&id)
                .unwrap()
                .cards
                .get_mut(&card)
                .unwrap()
                .due = Some(day(11, 20 - n));
        }
        let stats = stats(&board.projects[&id], today());
        assert_eq!(stats.overdue, 7);
        assert_eq!(stats.most_overdue.len(), 5);
        assert_eq!(stats.most_overdue[0].1, "c7");
    }

    #[test]
    fn completions_are_counted_once_per_week_and_include_the_archive() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let a = board.add_card(id, todo, "a", "", 0).unwrap();
        let b = board.add_card(id, todo, "b", "", 0).unwrap();
        let c = board.add_card(id, todo, "c", "", 0).unwrap();
        let done_title = {
            let project = &board.projects[&id];
            project.columns[project.column_order.last().unwrap()]
                .title
                .clone()
        };
        let moved = |date: NaiveDate, to: &str| Activity::Moved {
            at: at(date),
            from: "x".into(),
            to: to.into(),
            to_id: None,
        };
        let project = board.projects.get_mut(&id).unwrap();
        // a: done twice this week (counts once), plus a move to another list.
        project.cards.get_mut(&a).unwrap().activity = vec![
            moved(day(11, 23), &done_title),
            Activity::Completed {
                at: at(day(11, 25)),
            },
            moved(day(11, 25), "Sürüyor"),
        ];
        // b: done last week, and 20 days ago (outside the last seven days).
        project.cards.get_mut(&b).unwrap().activity = vec![
            moved(day(11, 5), &done_title),
            moved(day(11, 17), &done_title),
        ];
        // c: archived, finished 6 days ago (inside the window) and 9 weeks ago.
        project.cards.get_mut(&c).unwrap().activity = vec![
            moved(day(9, 20), &done_title),
            Activity::Completed {
                at: at(day(11, 19)),
            },
        ];
        assert!(board.archive_card(id, c));
        let stats = stats(&board.projects[&id], today());
        assert_eq!(stats.done_this_week, 2, "a and the archived c");
        let counts: Vec<_> = stats.weekly.iter().map(|(_, n)| *n).collect();
        // Weeks start 2026-10-05 … 2026-11-23.
        assert_eq!(stats.weekly[7].0, day(11, 23));
        assert_eq!(stats.weekly[0].0, day(10, 5));
        assert_eq!(counts, [0, 0, 0, 0, 1, 0, 2, 1]);
    }

    #[test]
    fn an_empty_project_has_empty_stats() {
        let mut board = Board::empty();
        let id = board.add_project("Empty");
        let stats = stats(&board.projects[&id], today());
        assert_eq!(
            (
                stats.done_this_week,
                stats.overdue,
                stats.open,
                stats.due_this_week
            ),
            (0, 0, 0, 0)
        );
        assert!(stats.weekly.iter().all(|(_, n)| *n == 0));
        assert!(stats.most_overdue.is_empty());
    }

    #[test]
    fn the_chart_top_is_a_round_even_number() {
        for (largest, top) in [
            (0, 4),
            (4, 4),
            (5, 8),
            (9, 12),
            (13, 20),
            (21, 30),
            (37, 40),
        ] {
            assert_eq!(chart_max(largest), top, "{largest}");
        }
    }

    #[test]
    fn a_single_list_counts_as_open() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let order = board.projects[&id].column_order.clone();
        for column in &order[1..] {
            board.delete_column(id, *column);
        }
        board.add_card(id, order[0], "only", "", 0).unwrap();
        assert_eq!(stats(&board.projects[&id], today()).open, 1);
    }
}
