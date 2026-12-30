//! Reminders inside the window, and the hand-off to the desktop: the list
//! the notification thread watches, and closing to the tray.

use std::sync::atomic::Ordering;
use std::time::Duration;

use chrono::{Local, TimeZone};
use eframe::egui::{
    self, Align, Align2, Area, Button, Frame, Id, Layout, Margin, Order, RichText, Stroke,
    ViewportCommand, vec2,
};

use crate::app::LevhaApp;
use crate::desktop::Pending;
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::model::format_long;
use crate::widgets::{
    accent_button, caption, outline_icon_button, overline, quiet_button, semibold,
};

enum ReminderAction {
    Open(u64, u64),
    Snooze(u64, u64),
    Done(u64, u64),
    Dismiss(u64, u64),
}

const SNOOZE_SECONDS: i64 = 60 * 60;

impl LevhaApp {
    /// Runs once a frame, after the rest of the interface.
    pub(crate) fn reminders(&mut self, ctx: &egui::Context) {
        self.handle_close(ctx);
        let mut pending = self.pending_reminders();
        pending.extend(self.focus_notices());
        self.desktop.set_pending(pending);

        let now = Local::now();
        let due = self.board.due_reminders(now.naive_local(), now.timestamp());
        // Not over an open window: a card window would write its own copy of
        // the card back over what the banner changes.
        if matches!(self.dialog, crate::app::Dialog::None)
            && let Some(&(project_id, card_id)) = due.first()
            && let Some(action) = self.reminder_banner(ctx, project_id, card_id, due.len() - 1)
        {
            self.apply_reminder(ctx, action, now.timestamp());
        }
        // Wake up now and then, so a reminder shows even with no input.
        ctx.request_repaint_after(Duration::from_secs(30));
    }

    /// The new version is in place: save, start it, and close for real.
    pub(crate) fn restart_into_update(&mut self) {
        self.stop_focus();
        self.save_before_exit();
        if let Ok(exe) = std::env::current_exe()
            && std::process::Command::new(exe)
                .arg(crate::update::AFTER_UPDATE)
                .spawn()
                .is_ok()
        {
            self.desktop.quit.store(true, Ordering::Relaxed);
        }
    }

    /// With the tray on, closing the window hides it; Quit in the tray menu
    /// closes it for real.
    fn handle_close(&mut self, ctx: &egui::Context) {
        let quitting = self.desktop.quit.load(Ordering::Relaxed);
        if ctx.input(|input| input.viewport().close_requested())
            && !quitting
            && self.prefs.tray
            && self.desktop.has_tray()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.desktop.hide_window();
        }
        if quitting && !self.closing {
            self.closing = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// Every reminder still to come or not yet seen, for system notifications.
    fn pending_reminders(&self) -> Vec<Pending> {
        let mut list = Vec::new();
        for project in self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
        {
            for card in project
                .column_order
                .iter()
                .filter_map(|id| project.columns.get(id))
                .flat_map(|column| column.card_ids.iter())
                .filter_map(|id| project.cards.get(id))
            {
                let (Some(due), Some(remind)) = (card.due, card.remind) else {
                    continue;
                };
                if card.due_done || card.reminded == Some(due) {
                    continue;
                }
                let Some(fire_at) = Local
                    .from_local_datetime(&remind.fires_at(due))
                    .earliest()
                    .map(|time| time.timestamp())
                else {
                    continue;
                };
                list.push(Pending {
                    card_id: card.id,
                    due,
                    fire_at,
                    snoozed_until: card.snoozed_until,
                    title: card.title.clone(),
                    body: format!(
                        "{} · {}",
                        fill(t().reminder_due_text, &[&format_long(due)]),
                        project.name
                    ),
                });
            }
        }
        list
    }

    fn reminder_banner(
        &self,
        ctx: &egui::Context,
        project_id: u64,
        card_id: u64,
        more: usize,
    ) -> Option<ReminderAction> {
        let p = self.palette;
        let project = self.board.projects.get(&project_id)?;
        let card = project.cards.get(&card_id)?;
        let due = card.due?;
        let bottom = if self.prefs.status_bar { 40.0 } else { 14.0 };
        let mut action = None;
        Area::new(Id::unique("reminder-banner"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -bottom))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.raised)
                    .stroke(Stroke::new(1.0, p.line_strong))
                    .corner_radius(12)
                    .inner_margin(Margin::same(14))
                    .shadow(egui::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(if p.dark { 150 } else { 40 }),
                    })
                    .show(ui, |ui| {
                        ui.set_width(320.0);
                        ui.horizontal(|ui| {
                            ui.label(icon(icons::CLOCK, 13.0, p.warning));
                            overline(ui, t().reminder, p);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        Button::new(icon(icons::CLOSE, 14.0, p.text_secondary))
                                            .frame_when_inactive(false)
                                            .stroke(Stroke::NONE),
                                    )
                                    .on_hover_text(t().close)
                                    .clicked()
                                {
                                    action = Some(ReminderAction::Dismiss(project_id, card_id));
                                }
                            });
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(&card.title).font(semibold(14.5)).color(p.ink),
                            )
                            .wrap(),
                        );
                        caption(
                            ui,
                            &format!(
                                "{} · {}",
                                fill(t().reminder_due_text, &[&format_long(due)]),
                                project.name
                            ),
                            p,
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if accent_button(ui, t().open_card, p).clicked() {
                                action = Some(ReminderAction::Open(project_id, card_id));
                            }
                            if outline_icon_button(ui, icons::CLOCK, t().snooze, p).clicked() {
                                action = Some(ReminderAction::Snooze(project_id, card_id));
                            }
                            if quiet_button(ui, t().mark_complete, p.text_secondary).clicked() {
                                action = Some(ReminderAction::Done(project_id, card_id));
                            }
                        });
                        if more > 0 {
                            ui.add_space(2.0);
                            caption(ui, &fill(t().reminders_more, &[&more]), p);
                        }
                    });
            });
        action
    }

    fn apply_reminder(&mut self, ctx: &egui::Context, action: ReminderAction, now: i64) {
        let changed = match action {
            ReminderAction::Open(project_id, card_id) => {
                let seen = self.board.dismiss_reminder(project_id, card_id);
                self.open_project(project_id);
                self.open_card(card_id);
                seen
            }
            ReminderAction::Snooze(project_id, card_id) => {
                self.board
                    .snooze_reminder(project_id, card_id, now + SNOOZE_SECONDS)
            }
            ReminderAction::Done(project_id, card_id) => {
                let draft = self.board.card(project_id, card_id).cloned();
                match draft {
                    Some(mut draft) => {
                        draft.due_done = true;
                        let done = self.board.save_card(project_id, &draft);
                        self.board.dismiss_reminder(project_id, card_id) || done
                    }
                    None => false,
                }
            }
            ReminderAction::Dismiss(project_id, card_id) => {
                self.board.dismiss_reminder(project_id, card_id)
            }
        };
        if changed {
            self.touch();
        }
        ctx.request_repaint();
    }
}
