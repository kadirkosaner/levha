//! The New project window, which starts empty or from a saved template, and
//! adding cards from card templates.

use eframe::egui::{
    self, Align, Id, Key, Layout, Margin, RichText, ScrollArea, Sense, TextEdit, pos2, vec2,
};

use crate::app::{LevhaApp, View, row_close};
use crate::dialogs::Outcome;
use crate::i18n::t;
use crate::icons;
use crate::store::now_unix;
use crate::theme::Palette;
use crate::widgets::{accent_button, modal_frame, one_line, overline, quiet_button, semibold};

impl LevhaApp {
    /// Name and starting point of a new project. Returns false once the
    /// window should close.
    pub(crate) fn new_project_modal(
        &mut self,
        ctx: &egui::Context,
        name: &mut String,
        template: &mut Option<usize>,
    ) -> bool {
        let p = self.palette;
        let mut outcome = Outcome::Open;
        let mut remove = None;
        let response = egui::Modal::new(Id::unique("new-project"))
            .frame(modal_frame(p, 24))
            .show(ctx, |ui| {
                ui.set_width(400.0);
                ui.label(
                    RichText::new(t().new_project)
                        .font(semibold(18.0))
                        .color(p.ink),
                );
                ui.add_space(8.0);
                overline(ui, t().project_name, p);
                let field = ui.add(
                    TextEdit::singleline(name)
                        .hint_text(t().project_name_example)
                        .desired_width(f32::INFINITY)
                        .margin(Margin::symmetric(10, 8)),
                );
                if ui.memory(|memory| memory.focused().is_none()) {
                    field.request_focus();
                }
                if !self.board.templates.is_empty() {
                    ui.add_space(10.0);
                    overline(ui, t().start_from, p);
                    ScrollArea::vertical()
                        .max_height(220.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            let blank = t().new_project_hint;
                            if start_row(ui, t().blank_project, blank, template.is_none(), p)
                                .clicked()
                            {
                                *template = None;
                            }
                            for (index, saved) in self.board.templates.iter().enumerate() {
                                let lists = saved.columns.join(" · ");
                                let chosen = *template == Some(index);
                                let row = start_row(ui, &saved.name, &lists, chosen, p);
                                if ui.rect_contains_pointer(row.rect)
                                    && row_close(ui, row.rect, ("template-remove", index), p)
                                        .on_hover_text(t().delete_template)
                                        .clicked()
                                {
                                    remove = Some(index);
                                } else if row.clicked() {
                                    *template = Some(index);
                                }
                            }
                        });
                } else {
                    ui.label(
                        RichText::new(t().new_project_hint)
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                }
                let submit = ui.input(|input| input.key_pressed(Key::Enter));
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let ready = !name.trim().is_empty();
                    let create = ui
                        .add_enabled_ui(ready, |ui| accent_button(ui, t().create, p))
                        .inner;
                    if ready && (create.clicked() || submit) {
                        outcome = Outcome::Confirm;
                    }
                    if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                        outcome = Outcome::Close;
                    }
                });
            });
        if let Some(index) = remove
            && self.board.remove_template(index)
        {
            *template = None;
            self.touch();
        }
        match outcome {
            Outcome::Open => !response.should_close(),
            Outcome::Close => false,
            Outcome::Confirm => {
                let id = match template {
                    Some(index) => self.board.add_project_from_template(*index, name),
                    None => Some(self.board.add_project(name)),
                };
                if let Some(id) = id {
                    self.show_new_project(id);
                    self.touch();
                }
                false
            }
        }
    }

    /// The card templates as rows of a list's menu. Returns the chosen one.
    pub(crate) fn card_template_menu(&mut self, ui: &mut egui::Ui) -> Option<usize> {
        let mut chosen = None;
        let mut remove = None;
        ui.set_min_width(200.0);
        for (index, template) in self.board.card_templates.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.button(&template.name).clicked() {
                    chosen = Some(index);
                    ui.close();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if crate::widgets::quiet_icon(ui, icons::TRASH, self.palette)
                        .on_hover_text(t().delete_card_template)
                        .clicked()
                    {
                        remove = Some(index);
                    }
                });
            });
        }
        if let Some(index) = remove
            && self.board.remove_card_template(index)
        {
            self.touch();
        }
        chosen
    }

    /// Puts a card from a template into a list of the open project, or its
    /// first list, and opens it.
    pub(crate) fn apply_card_template(
        &mut self,
        ctx: &egui::Context,
        index: usize,
        column_id: Option<u64>,
    ) {
        let Some(project_id) = self.board.active_project_id else {
            return;
        };
        let first = self
            .board
            .projects
            .get(&project_id)
            .and_then(|project| project.column_order.first().copied());
        let Some(column_id) = column_id.or(first) else {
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

/// One starting point in the New project window: a name over its lists.
fn start_row(
    ui: &mut egui::Ui,
    name: &str,
    detail: &str,
    chosen: bool,
    p: Palette,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    let ground = if chosen || response.hovered() {
        p.hover
    } else {
        egui::Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 8, ground);
    let edge = if chosen {
        egui::Stroke::new(1.5, p.focus)
    } else {
        egui::Stroke::new(1.0, p.line)
    };
    ui.painter()
        .rect_stroke(rect, 8, edge, egui::StrokeKind::Inside);
    let left = rect.left() + 12.0;
    let width = rect.width() - 48.0;
    let painter = ui.painter();
    let title = one_line(painter, name, crate::widgets::medium(13.0), p.ink, width);
    painter.galley(pos2(left, rect.top() + 6.0), title, p.ink);
    let font = egui::FontId::proportional(11.5);
    let lists = one_line(painter, detail, font, p.text_secondary, width);
    painter.galley(pos2(left, rect.top() + 25.0), lists, p.text_secondary);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
