//! The large card window: title, list, labels, due date, description,
//! checklist and cover, laid out like Trello's card back.

use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{
    self, Align, Button, Color32, Frame, Id, Layout, Margin, PopupCloseBehavior, RichText,
    ScrollArea, Sense, Stroke, TextEdit, vec2,
};

use crate::app::{CardEditor, LabelEdit, LevhaApp};
use crate::card_fields::{self, FieldOp};
use crate::card_sections::{self, CardContext, CardOp};
use crate::filter::fold;
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::model::{
    CheckItem, Label, MAX_CHECK_ITEMS, MAX_LABELS, Repeat, TimeOfDay, date_of, format_long,
};
use crate::store;
use crate::theme::{LABEL_COLORS, Palette};
use crate::widgets::{
    accent_button, calendar, caption, danger_button, danger_side_button, due_colors, due_icon,
    due_word, heading, label_chip, modal_frame, overline, quiet_button, semibold, side_button,
    top_rounded,
};

const WIDTH: f32 = 720.0;
const MAIN: f32 = 488.0;
const SIDE: f32 = 168.0;
const IMAGE_COVER: f32 = 132.0;

enum LabelOp {
    Save {
        id: Option<u64>,
        name: String,
        color: u8,
    },
    Delete(u64),
}

impl LevhaApp {
    /// Shows the card window. Returns false once it should close.
    pub(crate) fn card_modal(&mut self, ctx: &egui::Context, ed: &mut CardEditor) -> bool {
        let Some(project_id) = self.board.active_project_id else {
            return false;
        };
        let Some(project) = self.board.projects.get(&project_id) else {
            return false;
        };
        if !project.cards.contains_key(&ed.id) {
            return false;
        }
        let labels = project.labels.clone();
        let fields = project.fields.clone();
        let columns: Vec<(u64, String)> = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id).map(|c| (c.id, c.title.clone())))
            .collect();
        let current_column = project.column_of(ed.id);
        // The card as the board has it: attachments, comments and history are
        // changed through `CardOp`, never through the draft.
        let card_now = project.cards[&ed.id].clone();
        let titles: std::collections::HashMap<String, u64> = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .flat_map(|column| column.card_ids.iter())
            .filter_map(|id| project.cards.get(id))
            .map(|card| (fold(&card.title), card.id))
            .collect();
        let data_path = self.path.clone();
        let cx = CardContext {
            card: &card_now,
            data_path: &data_path,
            today: self.today,
            titles: &titles,
        };
        let mut card_ops: Vec<CardOp> = Vec::new();
        let cover_image = card_now
            .cover_attachment()
            .and_then(|attachment| store::attachment_path(&data_path, &attachment.file))
            .filter(|path| path.is_file());
        let p = self.palette;
        let today = self.today;
        let (files_hovering, dropped): (bool, Vec<std::path::PathBuf>) = ctx.input(|input| {
            (
                !input.raw.hovered_files.is_empty(),
                input
                    .raw
                    .dropped_files
                    .iter()
                    .map(|file| file.path().to_path_buf())
                    .filter(|path| !path.as_os_str().is_empty())
                    .collect(),
            )
        });
        if !dropped.is_empty() {
            card_ops.push(CardOp::AddFiles(dropped));
        }

        let mut keep = true;
        let mut move_to = None;
        let mut delete = false;
        let mut archive = false;
        let mut save_template = false;
        let mut ops = Vec::new();
        let mut field_ops = Vec::new();

        let max_height = (ctx.content_rect().height() - 80.0).max(320.0);
        let response = egui::Modal::new(Id::unique("card-modal"))
            .frame(modal_frame(p, 0))
            .show(ctx, |ui| {
                ui.set_width(WIDTH);
                // The cover is painted once the window's width is known, so
                // it reaches both edges.
                let cover_band = if cover_image.is_some() {
                    Some(
                        ui.allocate_exact_size(vec2(WIDTH, IMAGE_COVER), Sense::hover())
                            .0,
                    )
                } else if ed.draft.cover.is_some() {
                    Some(ui.allocate_exact_size(vec2(WIDTH, 56.0), Sense::hover()).0)
                } else {
                    None
                };
                Frame::new().inner_margin(Margin::same(24)).show(ui, |ui| {
                    ui.set_width(WIDTH - 48.0);
                    ui.add(
                        TextEdit::singleline(&mut ed.draft.title)
                            .font(semibold(20.0))
                            .frame(Frame::NONE)
                            .desired_width(WIDTH - 100.0),
                    );
                    ui.horizontal(|ui| {
                        let current = columns
                            .iter()
                            .find(|(id, _)| Some(*id) == current_column)
                            .map(|(_, title)| title.clone())
                            .unwrap_or_default();
                        if !t().in_list_before.is_empty() {
                            caption(ui, t().in_list_before, p);
                        }
                        egui::ComboBox::from_id_salt("card-column")
                            .selected_text(current)
                            .show_ui(ui, |ui| {
                                for (id, title) in &columns {
                                    if ui
                                        .selectable_label(Some(*id) == current_column, title)
                                        .clicked()
                                    {
                                        move_to = Some(*id);
                                    }
                                }
                            });
                        if !t().in_list_after.is_empty() {
                            caption(ui, t().in_list_after, p);
                        }
                    });
                    ui.add_space(16.0);
                    // Keep the whole window on screen: a tall image cover leaves less room below it.
                    let cover = if cover_image.is_some() {
                        IMAGE_COVER
                    } else {
                        56.0
                    };
                    let body = (max_height - 94.0 - cover).max(200.0);
                    ScrollArea::vertical()
                        .max_height(body)
                        .min_scrolled_height(body)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.horizontal_top(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(MAIN);
                                    main_column(
                                        ui,
                                        ed,
                                        &labels,
                                        &fields,
                                        p,
                                        today,
                                        &mut ops,
                                        &cx,
                                        &mut card_ops,
                                    );
                                });
                                ui.add_space(16.0);
                                ui.vertical(|ui| {
                                    ui.set_width(SIDE);
                                    side_column(
                                        ui,
                                        ed,
                                        &labels,
                                        &fields,
                                        &mut field_ops,
                                        p,
                                        today,
                                        &mut ops,
                                        &mut delete,
                                        &mut archive,
                                        &mut save_template,
                                        &mut card_ops,
                                    );
                                });
                            });
                        });
                });
                if let Some(band) = cover_band {
                    let whole = ui.min_rect();
                    let band = egui::Rect::from_min_max(
                        egui::pos2(whole.left(), band.top()),
                        egui::pos2(whole.right(), band.bottom()),
                    );
                    if let Some(path) = &cover_image {
                        crate::widgets::image_cover(
                            ui,
                            band,
                            &crate::widgets::file_uri(path),
                            top_rounded(12),
                            p,
                        );
                    } else if let Some(color) = ed.draft.cover {
                        ui.painter()
                            .rect_filled(band, top_rounded(12), p.cover(color));
                    }
                }
                // The close button sits in the top-right corner, over the cover if there is one.
                let corner = ui.min_rect().right_top();
                let close_rect =
                    egui::Rect::from_min_size(corner + vec2(-42.0, 12.0), vec2(30.0, 30.0));
                let close = Button::new(icon(icons::CLOSE, 18.0, p.text_secondary))
                    .stroke(Stroke::NONE)
                    .corner_radius(15);
                let close = if ed.draft.cover.is_some() || cover_image.is_some() {
                    close.fill(p.raised)
                } else {
                    close.frame_when_inactive(false)
                };
                if ui
                    .put(close_rect, close)
                    .on_hover_text(t().close_esc)
                    .clicked()
                {
                    keep = false;
                }
                if files_hovering {
                    let rect = ui.min_rect();
                    ui.painter()
                        .rect_filled(rect, 12, p.raised.gamma_multiply(0.92));
                    ui.painter().rect_stroke(
                        rect.shrink(6.0),
                        10,
                        Stroke::new(2.0, p.focus),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        rect.center() - vec2(0.0, 14.0),
                        egui::Align2::CENTER_CENTER,
                        icons::PAPERCLIP,
                        icons::font(28.0),
                        p.ink,
                    );
                    ui.painter().text(
                        rect.center() + vec2(0.0, 18.0),
                        egui::Align2::CENTER_CENTER,
                        t().drop_files,
                        semibold(15.0),
                        p.ink,
                    );
                }
            });
        if response.should_close() {
            keep = false;
        }

        for op in ops {
            match op {
                LabelOp::Save {
                    id: Some(id),
                    name,
                    color,
                } => {
                    if self.board.update_label(project_id, id, &name, color) {
                        self.touch();
                    }
                }
                LabelOp::Save {
                    id: None,
                    name,
                    color,
                } => {
                    if let Some(id) = self.board.add_label(project_id, &name, color) {
                        ed.draft.labels.push(id);
                        self.touch();
                    }
                }
                LabelOp::Delete(id) => {
                    if self.board.delete_label(project_id, id) {
                        ed.draft.labels.retain(|label| *label != id);
                        self.touch();
                    }
                }
            }
        }
        for op in field_ops {
            let changed = match op {
                FieldOp::Save {
                    id: Some(id),
                    name,
                    options,
                    ..
                } => self.board.update_field(project_id, id, &name, &options),
                FieldOp::Save {
                    id: None,
                    name,
                    kind,
                    options,
                } => self
                    .board
                    .add_field(project_id, &name, kind, &options)
                    .is_some(),
                FieldOp::Delete(id) => {
                    ed.draft.fields.remove(&id);
                    self.board.delete_field(project_id, id)
                }
            };
            if changed {
                // Values that the changed field can no longer hold go.
                if let Some(card) = self.board.card(project_id, ed.id) {
                    ed.draft.fields = card.fields.clone();
                }
                self.touch();
            }
        }
        if let Some(next) = self.apply_card_ops(ctx, project_id, ed, card_ops) {
            // Save this card first, then open the linked one.
            if self.board.save_card(project_id, &ed.draft) {
                self.touch();
            }
            self.open_card(next);
            return false;
        }
        if delete {
            if self.board.delete_card(project_id, ed.id) {
                self.touch();
            }
            return false;
        }
        if archive {
            // Save the last edits first, then take the card off the board.
            self.board.save_card(project_id, &ed.draft);
            if self.board.archive_card(project_id, ed.id) {
                self.touch();
            }
            return false;
        }
        if save_template {
            self.board.save_card(project_id, &ed.draft);
            self.dialog = crate::app::Dialog::SaveCardTemplate {
                project_id,
                card_id: ed.id,
                name: ed.draft.title.clone(),
            };
            return false;
        }
        if self.board.save_card(project_id, &ed.draft) {
            self.touch();
            // Completing a repeating card hands its repeat on to the next
            // copy. The draft has to follow, or the next frame's save would
            // put the repeat back and a second tick would copy it again.
            if let Some(card) = self.board.card(project_id, ed.id)
                && card.due_done
                && card.repeat.is_none()
            {
                ed.draft.repeat = None;
            }
        }
        if ed.draft.cover.is_some()
            && card_now.cover_image.is_some()
            && self.board.set_cover_image(project_id, ed.id, None)
        {
            self.touch();
        }
        if let Some(column) = move_to
            && Some(column) != current_column
            && self.board.relocate(project_id, ed.id, column, None)
        {
            self.touch();
        }
        keep
    }
}

impl LevhaApp {
    /// Carries out what the card window asked for. Returns a card to open
    /// instead, when a `[[card]]` link was clicked.
    fn apply_card_ops(
        &mut self,
        ctx: &egui::Context,
        project_id: u64,
        ed: &mut CardEditor,
        ops: Vec<CardOp>,
    ) -> Option<u64> {
        let mut open = None;
        for op in ops {
            match op {
                CardOp::PickFiles => {
                    if let Some(files) = rfd::FileDialog::new().pick_files() {
                        self.attach_files(ctx, project_id, ed.id, files);
                    }
                }
                CardOp::AddFiles(files) => self.attach_files(ctx, project_id, ed.id, files),
                CardOp::RemoveAttachment(id) => {
                    if self.board.remove_attachment(project_id, ed.id, id) {
                        self.touch();
                    }
                }
                CardOp::SetCoverImage(id) => {
                    if self.board.set_cover_image(project_id, ed.id, id) {
                        if id.is_some() {
                            ed.draft.cover = None;
                        }
                        self.touch();
                    }
                }
                CardOp::OpenFile(path) => crate::system::open_path(&path),
                CardOp::RevealFile(path) => crate::system::reveal(&path),
                CardOp::AddComment(text) => {
                    if self.board.add_comment(project_id, ed.id, &text) {
                        self.touch();
                    }
                }
                CardOp::DeleteComment(id) => {
                    if self.board.delete_comment(project_id, ed.id, id) {
                        self.touch();
                    }
                }
                CardOp::OpenUrl(url) => crate::system::open_url(&url),
                CardOp::OpenCard(id) if id != ed.id => open = Some(id),
                CardOp::OpenCard(_) => {}
            }
        }
        open
    }

    fn attach_files(
        &mut self,
        ctx: &egui::Context,
        project_id: u64,
        card_id: u64,
        files: Vec<std::path::PathBuf>,
    ) {
        for source in files.into_iter().filter(|path| path.is_file()) {
            let shown = source
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let full = self
                .board
                .card(project_id, card_id)
                .is_none_or(|card| card.attachments.len() >= crate::model::MAX_ATTACHMENTS);
            if full {
                self.note(
                    ctx,
                    fill(t().attach_limit, &[&crate::model::MAX_ATTACHMENTS]),
                );
                return;
            }
            match store::copy_attachment(&self.path, card_id, &source) {
                Ok((name, file, size)) => {
                    if self
                        .board
                        .add_attachment(project_id, card_id, &name, &file, size)
                        .is_some()
                    {
                        self.touch();
                    }
                }
                Err(store::AttachError::TooBig) => {
                    let limit = store::MAX_ATTACHMENT_BYTES / 1024 / 1024;
                    self.note(ctx, fill(t().attach_too_big, &[&shown, &limit]));
                }
                Err(store::AttachError::Io) => {
                    self.note(ctx, fill(t().attach_failed, &[&shown]));
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn main_column(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    labels: &[Label],
    fields: &[crate::model::Field],
    p: Palette,
    today: NaiveDate,
    ops: &mut Vec<LabelOp>,
    cx: &CardContext,
    card_ops: &mut Vec<CardOp>,
) {
    let has_labels = !ed.draft.labels.is_empty();
    if has_labels || ed.draft.due.is_some() {
        ui.horizontal_top(|ui| {
            if has_labels {
                ui.vertical(|ui| {
                    overline(ui, t().labels, p);
                    ui.horizontal_wrapped(|ui| {
                        ui.set_max_width(MAIN - 200.0);
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        let worn: Vec<Label> = ed
                            .draft
                            .labels
                            .iter()
                            .filter_map(|id| labels.iter().find(|label| label.id == *id))
                            .cloned()
                            .collect();
                        for label in &worn {
                            let response = label_chip(ui, label, p, true, None, Sense::click());
                            labels_popup(&response, ed, labels, p, ops);
                        }
                        let plus = ui.add(
                            Button::new(RichText::new("+").size(15.0).color(p.text_secondary))
                                .fill(p.chip)
                                .stroke(Stroke::NONE)
                                .corner_radius(14)
                                .min_size(vec2(28.0, 28.0)),
                        );
                        labels_popup(&plus, ed, labels, p, ops);
                    });
                });
                ui.add_space(20.0);
            }
            if let (Some(_), Some(state)) = (ed.draft.due, ed.draft.due_state(today)) {
                ui.vertical(|ui| {
                    overline(ui, t().due_date, p);
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut ed.draft.due_done, "")
                            .on_hover_text(t().mark_done);
                        let (fill, color) = due_colors(state, p);
                        let fill = if fill == Color32::TRANSPARENT {
                            p.chip
                        } else {
                            fill
                        };
                        let word = due_word(state);
                        let dates = crate::model::schedule_text(&ed.draft, today, true);
                        let text = if word.is_empty() {
                            dates
                        } else {
                            format!("{dates} · {word}")
                        };
                        let response = ui.add(
                            Button::new((
                                icon(due_icon(state), 14.0, color),
                                RichText::new(text).size(13.0).color(color),
                            ))
                            .fill(fill)
                            .stroke(Stroke::NONE)
                            .corner_radius(6)
                            .min_size(vec2(0.0, 28.0)),
                        );
                        date_popup(&response, ed, p, today);
                    });
                    for (glyph, text) in schedule_summary(ed) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.add_space(26.0);
                            ui.label(icon(glyph, 12.0, p.text_secondary));
                            caption(ui, &text, p);
                        });
                    }
                });
            }
        });
        ui.add_space(14.0);
    }

    if !fields.is_empty() {
        card_fields::values(ui, ed, fields, p);
    }
    card_sections::description(ui, ed, cx, p, card_ops);
    ui.add_space(14.0);

    if ed.show_checklist || !ed.draft.checklist.is_empty() {
        checklist(ui, ed, p);
    }
    if !cx.card.attachments.is_empty() {
        card_sections::attachments(ui, cx, p, card_ops);
        ui.add_space(18.0);
    }
    card_sections::activity(ui, ed, cx, p, card_ops);
}

fn checklist(ui: &mut egui::Ui, ed: &mut CardEditor, p: Palette) {
    let total = ed.draft.checklist.len();
    let done = ed.draft.checklist.iter().filter(|item| item.done).count();
    let fraction = if total == 0 {
        0.0
    } else {
        done as f32 / total as f32
    };
    ui.horizontal(|ui| {
        heading(ui, t().checklist, p);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !ed.draft.checklist.is_empty()
                && quiet_button(ui, t().delete_checklist, p.text_secondary)
                    .on_hover_text(t().delete_checklist_hint)
                    .clicked()
            {
                ed.draft.checklist.clear();
                ed.show_checklist = false;
            }
        });
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(fill(t().percent, &[&((fraction * 100.0).round() as u32)]))
                .size(12.0)
                .color(p.text_secondary),
        );
        let fill = if total > 0 && done == total {
            p.success
        } else {
            p.ink
        };
        // The empty part of the bar uses the field color, which is the card color here.
        ui.visuals_mut().extreme_bg_color = p.chip;
        ui.add(
            egui::ProgressBar::new(fraction)
                .desired_height(6.0)
                .desired_width(MAIN - 48.0)
                .fill(fill),
        );
    });
    let mut remove = None;
    for (index, item) in ed.draft.checklist.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.checkbox(&mut item.done, "");
            let color = if item.done { p.text_tertiary } else { p.ink };
            ui.add(
                TextEdit::singleline(&mut item.text)
                    .id_salt(("check-item", index))
                    .frame(Frame::NONE)
                    .text_color(color)
                    .desired_width(MAIN - 80.0),
            );
            if ui
                .add(Button::new(icon(icons::CLOSE, 14.0, p.text_tertiary)).frame(false))
                .on_hover_text(t().delete_item)
                .clicked()
            {
                remove = Some(index);
            }
        });
    }
    if let Some(index) = remove {
        ed.draft.checklist.remove(index);
    }
    if ed.draft.checklist.len() < MAX_CHECK_ITEMS {
        let mut add = false;
        ui.horizontal(|ui| {
            let response = ui.add(
                TextEdit::singleline(&mut ed.new_item)
                    .id_salt("new-check-item")
                    .hint_text(t().add_item_hint)
                    .desired_width(MAIN - 70.0)
                    .margin(Margin::symmetric(8, 6)),
            );
            if ed.focus_new_item {
                response.request_focus();
                ed.focus_new_item = false;
            }
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                add = true;
                ed.focus_new_item = true;
            }
            add |= accent_button(ui, t().add, p).clicked();
        });
        if add && !ed.new_item.trim().is_empty() {
            ed.draft.checklist.push(CheckItem {
                text: ed.new_item.trim().to_owned(),
                done: false,
            });
            ed.new_item.clear();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn side_column(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    labels: &[Label],
    fields: &[crate::model::Field],
    field_ops: &mut Vec<FieldOp>,
    p: Palette,
    today: NaiveDate,
    ops: &mut Vec<LabelOp>,
    delete: &mut bool,
    archive: &mut bool,
    save_template: &mut bool,
    card_ops: &mut Vec<CardOp>,
) {
    // Label, due date and cover always have their button here, even once
    // the card has them: a popup belongs to the button that opened it, and
    // would vanish with it after the first choice.
    let missing_checklist = !ed.show_checklist && ed.draft.checklist.is_empty();
    {
        overline(ui, t().add_to_card, p);
        let response = side_button(ui, icons::TAG, t().side_label, p);
        labels_popup(&response, ed, labels, p, ops);
        let response = side_button(ui, icons::CLOCK, t().side_due, p);
        date_popup(&response, ed, p, today);
        let response = side_button(ui, icons::COVER, t().side_cover, p);
        cover_popup(&response, ed, p);
        let response = side_button(ui, icons::SLIDERS, t().fields, p);
        card_fields::manage_popup(&response, ed, fields, p, field_ops);
        if missing_checklist && side_button(ui, icons::CHECKLIST, t().side_checklist, p).clicked() {
            ed.show_checklist = true;
            ed.focus_new_item = true;
        }
        if side_button(ui, icons::PAPERCLIP, t().side_attachment, p)
            .on_hover_text(fill(
                t().attach_hint,
                &[&(store::MAX_ATTACHMENT_BYTES / 1024 / 1024)],
            ))
            .clicked()
        {
            card_ops.push(CardOp::PickFiles);
        }
        ui.add_space(14.0);
    }
    overline(ui, t().card, p);
    if side_button(ui, icons::BOOKMARK_ADD, t().save_as_card_template, p)
        .on_hover_text(t().save_card_template_hint)
        .clicked()
    {
        *save_template = true;
    }
    if side_button(ui, icons::ARCHIVE, t().archive_card, p)
        .on_hover_text(t().archive_card_hint)
        .clicked()
    {
        *archive = true;
    }
    if !ed.confirm_delete {
        if danger_side_button(ui, t().delete_card_menu, p).clicked() {
            ed.confirm_delete = true;
        }
    } else {
        ui.label(RichText::new(t().delete_card_question).color(p.ink));
        ui.horizontal(|ui| {
            if danger_button(ui, t().delete, p).clicked() {
                *delete = true;
            }
            if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                ed.confirm_delete = false;
            }
        });
    }
    ui.add_space(12.0);
    if ed.draft.created_at > 0 {
        caption(
            ui,
            &fill(
                t().created_on,
                &[&format_long(date_of(ed.draft.created_at))],
            ),
            p,
        );
    }
}

fn popup(response: &egui::Response) -> egui::Popup<'_> {
    egui::Popup::from_toggle_button_response(response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(4.0)
}

fn labels_popup(
    response: &egui::Response,
    ed: &mut CardEditor,
    labels: &[Label],
    p: Palette,
    ops: &mut Vec<LabelOp>,
) {
    popup(response).width(280.0).show(|ui| {
        ui.set_width(280.0);
        match &mut ed.label_edit {
            None => {
                heading(ui, t().labels, p);
                for label in labels {
                    ui.horizontal(|ui| {
                        let was = ed.draft.labels.contains(&label.id);
                        let mut on = was;
                        ui.checkbox(&mut on, "");
                        if label_chip(ui, label, p, true, Some(196.0), Sense::click()).clicked() {
                            on = !on;
                        }
                        if ui
                            .add(
                                Button::new(icon(icons::PENCIL, 14.0, p.text_secondary))
                                    .frame(false),
                            )
                            .on_hover_text(t().edit_label)
                            .clicked()
                        {
                            ed.label_edit = Some(LabelEdit {
                                id: Some(label.id),
                                name: label.name.clone(),
                                color: label.color,
                            });
                        }
                        if on != was {
                            if on {
                                ed.draft.labels.push(label.id);
                            } else {
                                ed.draft.labels.retain(|id| *id != label.id);
                            }
                        }
                    });
                }
                ui.add_space(4.0);
                if labels.len() < MAX_LABELS
                    && ui
                        .add(
                            Button::new(RichText::new(t().new_label_button).color(p.ink))
                                .fill(p.chip)
                                .stroke(Stroke::NONE)
                                .min_size(vec2(ui.available_width(), 30.0)),
                        )
                        .clicked()
                {
                    ed.label_edit = Some(LabelEdit {
                        id: None,
                        name: String::new(),
                        color: 0,
                    });
                }
            }
            Some(edit) => {
                let mut done = false;
                heading(
                    ui,
                    if edit.id.is_some() {
                        t().edit_label
                    } else {
                        t().new_label
                    },
                    p,
                );
                let preview = Label {
                    id: 0,
                    name: edit.name.clone(),
                    color: edit.color,
                };
                label_chip(ui, &preview, p, true, None, Sense::hover());
                overline(ui, t().name, p);
                ui.add(
                    TextEdit::singleline(&mut edit.name)
                        .hint_text(t().optional)
                        .desired_width(f32::INFINITY),
                );
                overline(ui, t().color, p);
                color_grid(ui, Some(edit.color), p, |color| edit.color = color);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, t().save, p).clicked() {
                        ops.push(LabelOp::Save {
                            id: edit.id,
                            name: edit.name.clone(),
                            color: edit.color,
                        });
                        done = true;
                    }
                    if quiet_button(ui, t().back, p.text_secondary).clicked() {
                        done = true;
                    }
                    if let Some(id) = edit.id {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if danger_button(ui, t().delete, p)
                                .on_hover_text(t().label_delete_hint)
                                .clicked()
                            {
                                ops.push(LabelOp::Delete(id));
                                done = true;
                            }
                        });
                    }
                });
                if done {
                    ed.label_edit = None;
                }
            }
        }
    });
}

fn date_popup(response: &egui::Response, ed: &mut CardEditor, p: Palette, today: NaiveDate) {
    popup(response).width(250.0).show(|ui| {
        if ed.draft.due.is_some() {
            // Which date the calendar below sets.
            ui.horizontal(|ui| {
                if ui.selectable_label(!ed.pick_start, t().due_tab).clicked() {
                    ed.pick_start = false;
                }
                if ui.selectable_label(ed.pick_start, t().start_date).clicked() {
                    ed.pick_start = true;
                }
            });
        } else {
            ed.pick_start = false;
            heading(ui, t().due_date, p);
        }
        let shown = if ed.pick_start {
            ed.draft.start
        } else {
            ed.draft.due
        };
        let mut picked = calendar(ui, &mut ed.month, shown, today, p);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for (text, days) in [(t().today, 0), (t().tomorrow, 1), (t().one_week, 7)] {
                if ui.button(text).clicked() {
                    let day = today + Duration::days(days);
                    ed.month = day.with_day(1).unwrap_or(day);
                    picked = Some(day);
                }
            }
        });
        if let Some(day) = picked {
            set_date(ed, day);
        }
        if ed.draft.due.is_some() {
            ui.add_space(4.0);
            if ed.pick_start {
                if ed.draft.start.is_some()
                    && quiet_button(ui, t().remove_start, p.danger).clicked()
                {
                    ed.draft.start = None;
                }
            } else {
                time_controls(ui, ed);
                if quiet_button(ui, t().remove_date, p.danger).clicked() {
                    ed.draft.due = None;
                    ed.draft.due_done = false;
                    ed.draft.due_time = None;
                    ed.draft.start = None;
                    ed.draft.remind = None;
                    ed.draft.repeat = None;
                    ui.close();
                }
            }
            ui.separator();
            reminder_controls(ui, ed, p);
            ui.add_space(6.0);
            repeat_controls(ui, ed, p);
        }
    });
}

/// Puts a day picked in the date popup where it belongs. A start after the
/// due date pushes the due date along; a due date before the start pulls
/// the start back.
fn set_date(ed: &mut CardEditor, day: NaiveDate) {
    if ed.pick_start {
        ed.draft.start = Some(day);
        if ed.draft.due.is_some_and(|due| due < day) {
            ed.draft.due = Some(day);
        }
    } else {
        ed.draft.due = Some(day);
        if ed.draft.start.is_some_and(|start| start > day) {
            ed.draft.start = Some(day);
        }
    }
}

/// An optional time on the due date. Number fields, not a dropdown, which
/// would close the popup.
fn time_controls(ui: &mut egui::Ui, ed: &mut CardEditor) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let mut on = ed.draft.due_time.is_some();
        if ui.checkbox(&mut on, t().due_time).changed() {
            ed.draft.due_time = on.then(|| {
                // A reminder already set suggests the time.
                ed.draft
                    .remind
                    .map(|r| TimeOfDay::new(r.hour, r.minute))
                    .unwrap_or_default()
            });
        }
        if let Some(time) = ed.draft.due_time.as_mut() {
            ui.add_space(6.0);
            ui.add(
                egui::DragValue::new(&mut time.hour)
                    .range(0..=23)
                    .custom_formatter(|n, _| format!("{n:02}")),
            );
            ui.label(":");
            ui.add(
                egui::DragValue::new(&mut time.minute)
                    .range(0..=59)
                    .speed(0.5)
                    .custom_formatter(|n, _| format!("{n:02}")),
            );
        }
    });
}

/// Days before the due date for each reminder choice.
const REMINDER_DAYS: [u8; 4] = [0, 1, 2, 7];

/// Toggle chips and number fields, not dropdowns: a dropdown inside this
/// popup would count as a click outside it and close it.
fn reminder_controls(ui: &mut egui::Ui, ed: &mut CardEditor, p: Palette) {
    overline(ui, t().reminder, p);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        if ui
            .selectable_label(ed.draft.remind.is_none(), t().repeat_options[0])
            .clicked()
        {
            ed.draft.remind = None;
        }
        for (text, days) in t().reminder_options.iter().zip(REMINDER_DAYS) {
            let on = ed.draft.remind.is_some_and(|r| r.days_before == days);
            if ui.selectable_label(on, *text).clicked() {
                // A new reminder starts at the card's time, if it has one.
                let mut remind = ed.draft.remind.unwrap_or_else(|| {
                    let mut remind = crate::model::Reminder::default();
                    if let Some(time) = ed.draft.due_time {
                        (remind.hour, remind.minute) = (time.hour, time.minute);
                    }
                    remind
                });
                remind.days_before = days;
                ed.draft.remind = Some(remind);
            }
        }
    });
    if let Some(remind) = ed.draft.remind.as_mut() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(icon(icons::BELL, 13.0, p.text_secondary));
            caption(ui, t().reminder_at, p);
            ui.add(
                egui::DragValue::new(&mut remind.hour)
                    .range(0..=23)
                    .custom_formatter(|n, _| format!("{n:02}")),
            );
            ui.label(":");
            ui.add(
                egui::DragValue::new(&mut remind.minute)
                    .range(0..=59)
                    .speed(0.5)
                    .custom_formatter(|n, _| format!("{n:02}")),
            );
        });
    }
}

fn repeat_controls(ui: &mut egui::Ui, ed: &mut CardEditor, p: Palette) {
    overline(ui, t().repeat, p);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        let choices = std::iter::once(None).chain(Repeat::ALL.into_iter().map(Some));
        for (text, choice) in t().repeat_options.iter().zip(choices) {
            if ui
                .selectable_label(ed.draft.repeat == choice, *text)
                .clicked()
            {
                ed.draft.repeat = choice;
            }
        }
    });
    if ed.draft.repeat.is_some() {
        caption(ui, t().repeat_hint, p);
    }
}

/// "1 day before · 09:00" and "Every week", shown beside the due date.
fn schedule_summary(ed: &CardEditor) -> Vec<(&'static str, String)> {
    let mut parts = Vec::new();
    if let Some(remind) = ed.draft.remind
        && let Some(index) = REMINDER_DAYS.iter().position(|d| *d == remind.days_before)
    {
        parts.push((
            icons::BELL,
            format!(
                "{} · {:02}:{:02}",
                t().reminder_options[index],
                remind.hour,
                remind.minute
            ),
        ));
    }
    if let Some(repeat) = ed.draft.repeat
        && let Some(index) = Repeat::ALL.iter().position(|r| *r == repeat)
    {
        parts.push((icons::REPEAT, t().repeat_options[index + 1].to_owned()));
    }
    parts
}

fn cover_popup(response: &egui::Response, ed: &mut CardEditor, p: Palette) {
    popup(response).width(250.0).show(|ui| {
        heading(ui, t().cover_color, p);
        color_grid(ui, ed.draft.cover, p, |color| ed.draft.cover = Some(color));
        if ed.draft.cover.is_some() {
            ui.add_space(4.0);
            if quiet_button(ui, t().remove_cover, p.danger).clicked() {
                ed.draft.cover = None;
            }
        }
    });
}

/// Five-by-two grid of the label colors.
pub(crate) fn color_grid(
    ui: &mut egui::Ui,
    selected: Option<u8>,
    p: Palette,
    mut pick: impl FnMut(u8),
) {
    egui::Grid::new(ui.next_auto_id())
        .spacing(vec2(6.0, 6.0))
        .show(ui, |ui| {
            for (index, color) in LABEL_COLORS.iter().enumerate() {
                let name = t().color_names[index];
                let (rect, response) = ui.allocate_exact_size(vec2(42.0, 30.0), Sense::click());
                ui.painter().rect_filled(rect, 4.0, *color);
                if selected == Some(index as u8) {
                    ui.painter().rect_stroke(
                        rect.expand(2.0),
                        5.0,
                        Stroke::new(1.5, p.ink),
                        egui::StrokeKind::Outside,
                    );
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        icons::CHECK,
                        icons::font(14.0),
                        Color32::WHITE,
                    );
                }
                if response.on_hover_text(name).clicked() {
                    pick(index as u8);
                }
                if index % 5 == 4 {
                    ui.end_row();
                }
            }
        });
}
