//! Several cards picked at once (Ctrl or Shift and a click), and the bar
//! at the bottom of the board that acts on all of them together.

use chrono::NaiveDate;
use eframe::egui::{
    self, Align2, Area, Button, Frame, Id, Margin, Order, PopupCloseBehavior, RichText, ScrollArea,
    Stroke, vec2,
};

use crate::app::{LevhaApp, due_rows, label_row};
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::widgets::{calendar, semibold};

enum BulkAction {
    MoveTo(u64),
    ToggleLabel(u64),
    SetDue(Option<NaiveDate>),
    Archive,
    Clear,
}

impl LevhaApp {
    /// Cards in board order: every list from left to right, top to bottom.
    fn board_order(&self, project_id: u64) -> Vec<u64> {
        self.board
            .projects
            .get(&project_id)
            .map(|project| {
                project
                    .column_order
                    .iter()
                    .filter_map(|id| project.columns.get(id))
                    .flat_map(|column| column.card_ids.iter().copied())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn visible_order(&self, project_id: u64) -> Vec<u64> {
        let Some(project) = self.board.projects.get(&project_id) else {
            return Vec::new();
        };
        let filtering = self.filter.is_active();
        project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .filter(|column| !column.collapsed)
            .flat_map(|column| {
                column.card_ids.iter().filter_map(move |id| {
                    let card = project.cards.get(id)?;
                    let context = crate::filter::Context {
                        labels: &project.labels,
                        list: &column.title,
                    };
                    (!filtering || self.filter.matches(card, self.today, context)).then_some(*id)
                })
            })
            .collect()
    }

    /// Ctrl and a click. A card already highlighted (by the arrows or by
    /// opening it) joins the pick, so what is outlined is what is picked.
    pub(crate) fn toggle_pick(&mut self, card_id: u64) {
        if self.picked.is_empty()
            && let Some(current) = self.selected_card()
            && current != card_id
        {
            self.picked.insert(current);
        }
        if self.picked.remove(&card_id) {
            if self.selected_card() == Some(card_id) {
                self.clear_selected_card();
            }
        } else {
            self.picked.insert(card_id);
            self.select_card(card_id);
        }
    }

    /// Shift and a click: picks every card between the last one chosen and
    /// this one, in board order.
    pub(crate) fn pick_range(&mut self, project_id: u64, card_id: u64) {
        // Only what can be seen: not folded lists, not cards the search or
        // filter has faded out.
        let order = self.visible_order(project_id);
        let anchor = self
            .selected_card()
            .or_else(|| self.picked.iter().next_back().copied())
            .unwrap_or(card_id);
        let (Some(from), Some(to)) = (
            order.iter().position(|id| *id == anchor),
            order.iter().position(|id| *id == card_id),
        ) else {
            return;
        };
        let (start, end) = (from.min(to), from.max(to));
        self.picked.extend(order[start..=end].iter().copied());
    }

    pub(crate) fn archive_picked(&mut self, ctx: &egui::Context) {
        let Some(project_id) = self.board.active_project_id else {
            return;
        };
        let ids: Vec<u64> = self.picked.iter().copied().collect();
        let count = ids
            .into_iter()
            .filter(|id| self.board.archive_card(project_id, *id))
            .count();
        self.picked.clear();
        self.clear_selected_card();
        if count > 0 {
            self.touch();
            self.note_undo(ctx, fill(t().cards_archived, &[&count]));
        }
    }

    /// The bar along the bottom while cards are picked.
    pub(crate) fn bulk_bar(&mut self, ctx: &egui::Context) {
        let Some(project_id) = self.board.active_project_id else {
            self.picked.clear();
            return;
        };
        // Drop picks, the highlighted card and filter labels that are no
        // longer there, e.g. after an archive, a deleted label or an undo.
        let on_board = self.board_order(project_id);
        self.picked.retain(|id| on_board.contains(id));
        if self
            .selected_card()
            .is_some_and(|id| !on_board.contains(&id))
        {
            self.clear_selected_card();
        }
        let labels: Vec<u64> = self.board.projects[&project_id]
            .labels
            .iter()
            .map(|l| l.id)
            .collect();
        self.filter.labels.retain(|id| labels.contains(id));
        if self.picked.is_empty() || !self.showing_board() {
            return;
        }
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let columns: Vec<(u64, String)> = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id).map(|c| (c.id, c.title.clone())))
            .collect();
        // Whether all (true), none (false) or some of the cards wear a label.
        let labels: Vec<(crate::model::Label, Option<bool>)> = project
            .labels
            .iter()
            .map(|label| {
                let worn = self
                    .picked
                    .iter()
                    .filter_map(|id| project.cards.get(id))
                    .filter(|card| card.labels.contains(&label.id))
                    .count();
                let state = match worn {
                    0 => Some(false),
                    n if n == self.picked.len() => Some(true),
                    _ => None,
                };
                (label.clone(), state)
            })
            .collect();
        let count = self.picked.len();
        let bottom = if self.prefs.status_bar { 44.0 } else { 18.0 };
        let mut action = None;
        let mut month = ctx
            .data(|d| d.get_temp::<NaiveDate>(Id::unique("bulk-month")))
            .unwrap_or(self.today);

        Area::new(Id::unique("bulk-bar"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -bottom))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.raised)
                    .stroke(Stroke::new(1.0, p.line_strong))
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(8, 6))
                    .shadow(egui::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(if p.dark { 150 } else { 40 }),
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.set_height(28.0);
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(fill(t().selected_count, &[&count]))
                                    .font(semibold(13.0))
                                    .color(p.ink),
                            );
                            ui.add_space(6.0);
                            ui.separator();

                            let move_button = bar_button(ui, icons::ARROW_RIGHT, t().move_to, p);
                            egui::Popup::from_toggle_button_response(&move_button)
                                .close_behavior(PopupCloseBehavior::CloseOnClick)
                                .align(egui::RectAlign::TOP_START)
                                .style(egui::containers::menu::menu_style as fn(&mut egui::Style))
                                .show(|ui| {
                                    ui.set_min_width(200.0);
                                    ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                                        for (id, title) in &columns {
                                            if ui.button(title).clicked() {
                                                action = Some(BulkAction::MoveTo(*id));
                                                ui.close();
                                            }
                                        }
                                    });
                                });

                            let label_button = bar_button(ui, icons::TAG, t().side_label, p);
                            egui::Popup::from_toggle_button_response(&label_button)
                                // Stays open: several labels are often set at once.
                                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                                .align(egui::RectAlign::TOP_START)
                                .show(|ui| {
                                    ui.set_width(220.0);
                                    ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                                        for (label, worn) in &labels {
                                            if label_row(ui, label, *worn, p).clicked() {
                                                action = Some(BulkAction::ToggleLabel(label.id));
                                            }
                                        }
                                    });
                                });

                            let date_button = bar_button(ui, icons::CLOCK, t().side_due, p);
                            egui::Popup::from_toggle_button_response(&date_button)
                                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                                .align(egui::RectAlign::TOP_START)
                                .width(250.0)
                                .show(|ui| {
                                    if let Some(day) = due_rows(ui, self.today, false) {
                                        action = Some(BulkAction::SetDue(day));
                                        ui.close();
                                    }
                                    ui.separator();
                                    if let Some(day) = calendar(ui, &mut month, None, self.today, p)
                                    {
                                        action = Some(BulkAction::SetDue(Some(day)));
                                        ui.close();
                                    }
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(t().remove_date).color(p.danger),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        action = Some(BulkAction::SetDue(None));
                                        ui.close();
                                    }
                                });

                            if bar_button(ui, icons::ARCHIVE, t().archive_card, p).clicked() {
                                action = Some(BulkAction::Archive);
                            }
                            ui.separator();
                            if ui
                                .add(
                                    Button::new(icon(icons::CLOSE, 14.0, p.text_secondary))
                                        .frame_when_inactive(false)
                                        .stroke(Stroke::NONE),
                                )
                                .on_hover_text(format!("{} (Esc)", t().clear_selection))
                                .clicked()
                            {
                                action = Some(BulkAction::Clear);
                            }
                        });
                    });
            });
        ctx.data_mut(|d| d.insert_temp(Id::unique("bulk-month"), month));

        let Some(action) = action else {
            return;
        };
        let ids: Vec<u64> = self.picked.iter().copied().collect();
        match action {
            BulkAction::MoveTo(column) => {
                let lead = ids[0];
                let moved = self
                    .board
                    .move_cards(project_id, &ids, lead, column, usize::MAX);
                if moved > 0 {
                    self.touch();
                    self.note_undo(ctx, fill(t().cards_moved, &[&moved]));
                }
            }
            BulkAction::ToggleLabel(label) => {
                if self.board.toggle_label_on(project_id, &ids, label) {
                    self.touch();
                }
            }
            BulkAction::SetDue(due) => {
                let mut changed = false;
                for id in &ids {
                    changed |= self.board.set_due(project_id, *id, due);
                }
                if changed {
                    self.touch();
                }
            }
            BulkAction::Archive => self.archive_picked(ctx),
            BulkAction::Clear => self.picked.clear(),
        }
    }
}

fn bar_button(
    ui: &mut egui::Ui,
    glyph: &str,
    text: &str,
    p: crate::theme::Palette,
) -> egui::Response {
    ui.add(
        Button::new((
            icon(glyph, 13.0, p.text_secondary),
            RichText::new(text).size(13.0).color(p.ink),
        ))
        .frame_when_inactive(false)
        .stroke(Stroke::NONE)
        .corner_radius(6)
        .min_size(vec2(0.0, 28.0)),
    )
}
