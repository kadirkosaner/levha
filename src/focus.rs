//! Focus time: a stretch of work on one card and a break after it, each as
//! long as the person sets. The card's own timer runs meanwhile, so the work
//! is logged like any other.
//!
//! Everything goes by the clock, not by frames: Levha doesn't draw while it
//! is in the tray, and catches up when it is shown again.

use std::time::Duration;

use eframe::egui::{
    self, Align2, Area, DragValue, Frame, Id, Margin, Order, RichText, Stroke, vec2,
};

use crate::app::LevhaApp;
use crate::desktop::Pending;
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::model::Board;
use crate::store::{Prefs, now_unix};
use crate::theme::Palette;
use crate::widgets::{accent_button, caption, overline, quiet_button, semibold};

pub const MAX_WORK: u16 = 600;
pub const MAX_BREAK: u16 = 240;
const MORE: i64 = 5 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Work,
    Break,
    /// Both are over; waits for the person to go on or stop.
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Focus {
    pub project: u64,
    pub card: u64,
    pub phase: Phase,
    /// Unix time the phase ends.
    pub ends_at: i64,
    /// Seconds of the break after this stretch.
    rest: i64,
}

impl Focus {
    fn new(project: u64, card: u64, prefs: &Prefs, now: i64) -> Self {
        Self {
            project,
            card,
            phase: Phase::Work,
            ends_at: now + i64::from(prefs.focus_minutes) * 60,
            rest: i64::from(prefs.break_minutes) * 60,
        }
    }

    /// Moves on to what the clock says. Returns whether the work ended.
    fn catch_up(&mut self, now: i64) -> Option<i64> {
        let mut worked_until = None;
        if self.phase == Phase::Work && now >= self.ends_at {
            worked_until = Some(self.ends_at);
            self.phase = Phase::Break;
            self.ends_at += self.rest;
        }
        if self.phase == Phase::Break && now >= self.ends_at {
            self.phase = Phase::Over;
        }
        worked_until
    }

    /// "24:59" until the phase ends.
    pub(crate) fn left(&self, now: i64) -> String {
        let left = (self.ends_at - now).max(0);
        if left >= 3600 {
            let (hours, minutes) = (left / 3600, left / 60 % 60);
            format!("{hours}:{minutes:02}:{:02}", left % 60)
        } else {
            format!("{}:{:02}", left / 60, left % 60)
        }
    }
}

impl LevhaApp {
    pub(crate) fn start_focus(&mut self, project: u64, card: u64) {
        let now = now_unix();
        // A timer already running on this card just goes on.
        let running = self
            .board
            .card(project, card)
            .is_some_and(|card| card.timer_since.is_some());
        if !running && !self.board.start_timer(project, card, now) {
            return;
        }
        self.focus = Some(Focus::new(project, card, &self.prefs, now));
        self.touch();
    }

    pub(crate) fn stop_focus(&mut self) {
        if let Some(focus) = self.focus.take()
            && focus.phase == Phase::Work
            && self.board.stop_timer(focus.project, focus.card, now_unix())
        {
            self.touch();
        }
    }

    /// Runs once a frame: moves on when a phase is over.
    pub(crate) fn focus_tick(&mut self, ctx: &egui::Context) {
        let Some(mut focus) = self.focus else {
            return;
        };
        // The card is gone or its timer was stopped by hand.
        let card = self.board.card(focus.project, focus.card);
        if card.is_none_or(|card| focus.phase == Phase::Work && card.timer_since.is_none()) {
            self.focus = None;
            return;
        }
        if let Some(ended) = focus.catch_up(now_unix())
            && self.board.stop_timer(focus.project, focus.card, ended)
        {
            self.touch();
        }
        self.focus = Some(focus);
        if focus.phase != Phase::Over {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    /// What the notification thread should say, and when. Both ends are
    /// handed over at once, since the window may be hidden by then.
    pub(crate) fn focus_notices(&self) -> Vec<Pending> {
        self.focus
            .map(|focus| notices(&focus, &self.board, self.today))
            .unwrap_or_default()
    }

    /// The break, or the end of it, in the corner of the window.
    pub(crate) fn focus_banner(&mut self, ctx: &egui::Context) {
        let Some(focus) = self.focus.filter(|focus| focus.phase != Phase::Work) else {
            return;
        };
        let Some(card) = self.board.card(focus.project, focus.card) else {
            return;
        };
        let p = self.palette;
        let bottom = if self.prefs.status_bar { 40.0 } else { 14.0 };
        let (mut again, mut stop) = (false, false);
        Area::new(Id::unique("focus-banner"))
            .order(Order::Foreground)
            .anchor(Align2::LEFT_BOTTOM, vec2(16.0, -bottom))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.raised)
                    .stroke(Stroke::new(1.0, p.line_strong))
                    .corner_radius(12)
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(270.0);
                        ui.horizontal(|ui| {
                            ui.label(icon(icons::TIMER, 13.0, p.warning));
                            overline(ui, t().focus, p);
                        });
                        let text = if focus.phase == Phase::Over && self.prefs.break_minutes > 0 {
                            t().focus_break_over
                        } else {
                            t().focus_over
                        };
                        ui.label(RichText::new(text).font(semibold(14.5)).color(p.ink));
                        ui.add(
                            egui::Label::new(
                                RichText::new(&card.title)
                                    .size(12.0)
                                    .color(p.text_secondary),
                            )
                            .truncate(),
                        );
                        if focus.phase == Phase::Break {
                            let left = format!("{} {}", t().focus_break, focus.left(now_unix()));
                            caption(ui, &left, p);
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            again = accent_button(ui, t().focus_again, p).clicked();
                            stop = quiet_button(ui, t().focus_stop, p.text_secondary).clicked();
                        });
                    });
            });
        if again {
            self.start_focus(focus.project, focus.card);
        } else if stop {
            self.stop_focus();
        }
    }

    pub(crate) fn extend_focus(&mut self) {
        if let Some(focus) = &mut self.focus
            && focus.phase == Phase::Work
        {
            focus.ends_at += MORE;
        }
    }
}

fn notices(focus: &Focus, board: &Board, today: chrono::NaiveDate) -> Vec<Pending> {
    let Some(card) = board.card(focus.project, focus.card) else {
        return Vec::new();
    };
    let at = |ends_at: i64, title: String, body: String| Pending {
        card_id: focus.card,
        due: today,
        fire_at: ends_at,
        // Tells this round from the ones before it.
        snoozed_until: Some(ends_at),
        title,
        body,
    };
    let mut list = Vec::new();
    let break_ends = match focus.phase {
        Phase::Work => {
            let mut body = card.title.clone();
            if focus.rest > 0 {
                let minutes = focus.rest / 60;
                body = format!("{} · {body}", fill(t().focus_break_now, &[&minutes]));
            }
            list.push(at(focus.ends_at, t().focus_over.to_owned(), body));
            focus.ends_at + focus.rest
        }
        // Still listed once it is over: the thread looks every few seconds.
        Phase::Break | Phase::Over => {
            list.push(at(
                focus.ends_at - focus.rest,
                t().focus_over.to_owned(),
                card.title.clone(),
            ));
            focus.ends_at
        }
    };
    if focus.rest > 0 {
        list.push(at(
            break_ends,
            t().focus_break_over.to_owned(),
            card.title.clone(),
        ));
    }
    list
}

/// Two boxes for the minutes of work and of the break. A number can be typed
/// or dragged. Returns whether one changed.
pub(crate) fn minutes_boxes(ui: &mut egui::Ui, work: &mut u16, rest: &mut u16, p: Palette) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.spacing_mut().item_spacing.x = 6.0;
        // Right-aligned rows, as in Settings, are filled from the end.
        let backwards = ui.layout().main_dir() == egui::Direction::RightToLeft;
        let mut one = |ui: &mut egui::Ui, name: &str, value: &mut u16, least, most| {
            let label = |ui: &mut egui::Ui| caption(ui, name, p);
            if !backwards {
                label(ui);
            }
            let number = DragValue::new(value)
                .range(least..=most)
                .speed(0.2)
                .suffix(format!(" {}", t().focus_unit));
            changed |= ui.add_sized(vec2(68.0, 28.0), number).changed();
            if backwards {
                label(ui);
            }
        };
        if backwards {
            one(ui, t().focus_break, rest, 0, MAX_BREAK);
            ui.add_space(6.0);
            one(ui, t().focus_work, work, 1, MAX_WORK);
        } else {
            one(ui, t().focus_work, work, 1, MAX_WORK);
            ui.add_space(6.0);
            one(ui, t().focus_break, rest, 0, MAX_BREAK);
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefs(work: u16, rest: u16) -> Prefs {
        Prefs {
            focus_minutes: work,
            break_minutes: rest,
            ..Default::default()
        }
    }

    #[test]
    fn work_ends_when_set_and_the_break_follows() {
        let mut focus = Focus::new(1, 2, &prefs(50, 10), 1000);
        assert_eq!(focus.left(1000), "50:00");
        assert_eq!(focus.catch_up(1000 + 2999), None);
        assert_eq!(focus.catch_up(1000 + 3000), Some(4000));
        assert_eq!((focus.phase, focus.ends_at), (Phase::Break, 4600));
        assert_eq!(focus.catch_up(4600), None);
        assert_eq!(focus.phase, Phase::Over);
        assert_eq!(Focus::new(1, 2, &prefs(90, 0), 0).left(0), "1:30:00");
    }

    #[test]
    fn a_long_sleep_ends_both_but_logs_only_the_work() {
        let mut focus = Focus::new(1, 2, &prefs(25, 5), 0);
        assert_eq!(focus.catch_up(100_000), Some(1500));
        assert_eq!(focus.phase, Phase::Over);
        // Without a break it is over at once.
        let mut focus = Focus::new(1, 2, &prefs(25, 0), 0);
        assert_eq!(focus.catch_up(1500), Some(1500));
        assert_eq!(focus.phase, Phase::Over);
    }

    #[test]
    fn both_ends_are_announced_and_keep_their_keys() {
        let mut board = Board::empty();
        let project = board.add_project("Work");
        let todo = board.projects[&project].column_order[0];
        let card = board.add_card(project, todo, "Write", "", 0).unwrap();
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let mut focus = Focus::new(project, card, &prefs(25, 5), 0);
        let times = |focus: &Focus| -> Vec<i64> {
            notices(focus, &board, today)
                .iter()
                .map(|notice| notice.fire_at)
                .collect()
        };
        assert_eq!(times(&focus), [1500, 1800]);
        focus.catch_up(1600);
        assert_eq!(times(&focus), [1500, 1800]);
        focus.catch_up(1900);
        assert_eq!(times(&focus), [1500, 1800]);
    }
}
