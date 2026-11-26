//! Sidebar rows for project and card templates.

use eframe::egui::{self, Id, Rect, Sense, pos2, vec2};

use crate::app::{Dialog, LevhaApp, View};
use crate::i18n::t;
use crate::icons::{self};
use crate::store::now_unix;
use crate::widgets::overline;

impl LevhaApp {
    /// Project templates under the project list.
    pub(crate) fn template_rows(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        if self.board.templates.is_empty() {
            return;
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, t().templates, p);
        });
        ui.add_space(2.0);
        let mut create = None;
        let mut remove = None;
        for (index, template) in self.board.templates.iter().enumerate() {
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            let hovered = response.hovered();
            if hovered {
                ui.painter().rect_filled(rect, 6, p.hover);
            }
            ui.painter().text(
                rect.left_center() + vec2(14.0, 0.0),
                egui::Align2::CENTER_CENTER,
                icons::LAYOUT,
                icons::font(13.0),
                p.text_secondary,
            );
            let name = ui.painter().layout(
                template.name.clone(),
                egui::FontId::proportional(13.0),
                p.ink,
                rect.width() - 64.0,
            );
            ui.painter()
                .with_clip_rect(rect.shrink2(vec2(30.0, 0.0)))
                .galley(pos2(rect.left() + 30.0, rect.center().y - 9.0), name, p.ink);
            let response = response
                .on_hover_text(t().new_from_template)
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let close =
                Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), vec2(22.0, 22.0));
            let close_response = ui.interact(
                close,
                Id::unique(("template-remove", index)),
                Sense::click(),
            );
            if hovered || close_response.hovered() {
                ui.painter().text(
                    close.center(),
                    egui::Align2::CENTER_CENTER,
                    icons::CLOSE,
                    icons::font(12.0),
                    if close_response.hovered() {
                        p.danger
                    } else {
                        p.text_tertiary
                    },
                );
            }
            if close_response.on_hover_text(t().delete_template).clicked() {
                remove = Some(index);
            } else if response.clicked() {
                create = Some((index, template.name.clone()));
            }
        }
        if let Some(index) = remove
            && self.board.remove_template(index)
        {
            self.touch();
        }
        if let Some((index, name)) = create {
            self.dialog = Dialog::NewFromTemplate { index, name };
        }
    }

    /// Card templates under the project templates; a click adds a card.
    pub(crate) fn card_template_rows(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        if self.board.card_templates.is_empty() {
            return;
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, t().card_templates, p);
        });
        ui.add_space(2.0);
        let mut create = None;
        let mut remove = None;
        for (index, template) in self.board.card_templates.iter().enumerate() {
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            let hovered = response.hovered();
            if hovered {
                ui.painter().rect_filled(rect, 6, p.hover);
            }
            ui.painter().text(
                rect.left_center() + vec2(14.0, 0.0),
                egui::Align2::CENTER_CENTER,
                icons::CARD,
                icons::font(13.0),
                p.text_secondary,
            );
            let name = ui.painter().layout(
                template.name.clone(),
                egui::FontId::proportional(13.0),
                p.ink,
                rect.width() - 64.0,
            );
            ui.painter()
                .with_clip_rect(rect.shrink2(vec2(30.0, 0.0)))
                .galley(pos2(rect.left() + 30.0, rect.center().y - 9.0), name, p.ink);
            let response = response
                .on_hover_text(t().new_from_card_template)
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let close =
                Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), vec2(22.0, 22.0));
            let close_response = ui.interact(
                close,
                Id::unique(("card-template-remove", index)),
                Sense::click(),
            );
            if hovered || close_response.hovered() {
                ui.painter().text(
                    close.center(),
                    egui::Align2::CENTER_CENTER,
                    icons::CLOSE,
                    icons::font(12.0),
                    if close_response.hovered() {
                        p.danger
                    } else {
                        p.text_tertiary
                    },
                );
            }
            if close_response
                .on_hover_text(t().delete_card_template)
                .clicked()
            {
                remove = Some(index);
            } else if response.clicked() {
                create = Some(index);
            }
        }
        if let Some(index) = remove
            && self.board.remove_card_template(index)
        {
            self.touch();
        }
        if let Some(index) = create {
            self.apply_card_template(ui.ctx(), index);
        }
    }

    /// Puts a card from a template into the open project's first list.
    pub(crate) fn apply_card_template(&mut self, ctx: &egui::Context, index: usize) {
        let Some(project_id) = self.board.active_project_id else {
            return;
        };
        let Some(column_id) = self
            .board
            .projects
            .get(&project_id)
            .and_then(|project| project.column_order.first().copied())
        else {
            return;
        };
        if let Some(card_id) =
            self.board
                .add_card_from_template(project_id, column_id, index, now_unix())
        {
            self.view = View::Board;
            self.touch();
            self.note(ctx, t().card_from_template);
            self.open_card(card_id);
        }
    }
}
