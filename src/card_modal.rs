//! The large card window: title, list, labels, due date, description,
//! checklist, attachments, fields and comments in one column.

use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{
    self, Align, Button, Color32, Frame, Id, Layout, Margin, PopupCloseBehavior, RichText,
    ScrollArea, Sense, Stroke, TextEdit, vec2,
};

use crate::app::{CardEditor, LabelEdit, LevhaApp, ProjectSection, label_row};
use crate::card_fields;
use crate::card_links;
use crate::card_sections::{self, CardContext, CardOp};
use crate::filter::fold;
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::model::{
    CheckItem, DueState, Label, MAX_CHECK_ITEMS, MAX_CHECK_TEXT, MAX_LABELS, MAX_TITLE, Repeat,
    TimeOfDay,
};
use crate::store;
use crate::theme::{LABEL_COLORS, Palette};
use crate::widgets::{
    accent_button, calendar, caption, danger_button, due_colors, due_icon, due_word, heading,
    label_chip, modal_frame, outline_icon_button, overflow_menu, overline, quiet_button,
    quiet_icon, segmented, semibold, small_icon, top_rounded,
};

const WIDTH: f32 = 680.0;
const MARGIN: f32 = 24.0;
const IMAGE_COVER: f32 = 120.0;
const COLOR_COVER: f32 = 52.0;
/// The window hangs from here rather than the middle, so its top stays put
/// while things are added below.
const TOP: f32 = 40.0;

enum LabelOp {
    Save {
        id: Option<u64>,
        name: String,
        color: u8,
    },
    Delete(u64),
}

impl LevhaApp {
    /// Keeps what was typed in a card's window but not yet added: a checklist
    /// item joins the list, a comment waits for the card to be opened again.
    fn keep_unsent(&mut self, ed: &mut CardEditor) {
        add_item(ed);
        if ed.new_comment.trim().is_empty() {
            self.comment_drafts.remove(&ed.id);
        } else {
            self.comment_drafts.insert(ed.id, ed.new_comment.clone());
        }
    }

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
            board: &self.board,
            data_path: &data_path,
            today: self.today,
            titles: &titles,
            focus: self.focus.filter(|focus| focus.card == ed.id),
            focus_minutes: (self.prefs.focus_minutes, self.prefs.break_minutes),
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
        if let Some(image) = pasted_image(ctx) {
            card_ops.push(CardOp::PasteImage(image));
        }

        let mut keep = true;
        let mut move_to = None;
        let mut delete = false;
        let mut archive = false;
        let mut save_template = false;
        let mut edit_fields = false;
        let mut print = false;
        let mut deleted = None;
        let mut ops = Vec::new();

        let screen = ctx.content_rect();
        let width = WIDTH.min(screen.width() - 48.0);
        let inside = width - MARGIN * 2.0;
        let max_height = (screen.height() - TOP - 24.0).max(320.0);
        // By card: text boxes inside keep their own undo history by id.
        let id = Id::unique(("card-modal", ed.id));
        let area = egui::Modal::default_area(id).anchor(egui::Align2::CENTER_TOP, vec2(0.0, TOP));
        let response = egui::Modal::new(id)
            .area(area)
            .frame(modal_frame(p, 0))
            .show(ctx, |ui| {
                ui.set_width(width);
                let top = ui.cursor().top();
                // The cover is painted once the window's width is known, so
                // it reaches both edges.
                let cover_height = if cover_image.is_some() {
                    IMAGE_COVER
                } else {
                    COLOR_COVER
                };
                let covered = cover_image.is_some() || ed.draft.cover.is_some();
                let cover_band = covered.then(|| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.allocate_exact_size(vec2(width, cover_height), Sense::hover())
                        .0
                });
                let frame = Frame::new().inner_margin(Margin {
                    left: MARGIN as i8,
                    right: MARGIN as i8,
                    top: 18,
                    bottom: 16,
                });
                frame.show(ui, |ui| {
                    ui.set_width(inside);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    // The corner buttons sit beside the title unless a cover
                    // holds them.
                    let title_width = if covered { inside } else { inside - 76.0 };
                    ScrollArea::vertical()
                        .id_salt("card-title")
                        .max_height(84.0)
                        .show(ui, |ui| {
                            let title = ui.add(
                                TextEdit::multiline(&mut ed.draft.title)
                                    .char_limit(MAX_TITLE)
                                    .font(semibold(20.0))
                                    .frame(Frame::NONE)
                                    .desired_rows(1)
                                    .return_key(None)
                                    .desired_width(title_width),
                            );
                            if title.changed() {
                                ed.draft.title = ed.draft.title.replace(['\n', '\r'], " ");
                            }
                        });
                    ui.add_space(2.0);
                    let current = columns
                        .iter()
                        .find(|(id, _)| Some(*id) == current_column)
                        .map(|(_, title)| title.clone())
                        .unwrap_or_default();
                    egui::ComboBox::from_id_salt("card-column")
                        .selected_text(RichText::new(current).size(13.0))
                        .width(180.0)
                        .truncate()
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
                    ui.add_space(4.0);
                    action_row(
                        ui,
                        ed,
                        &labels,
                        cover_image.is_some(),
                        &cx,
                        p,
                        today,
                        &mut ops,
                        &mut card_ops,
                    );
                    ui.add_space(8.0);
                    // Whatever the header took, the rest scrolls, and the
                    // whole window stays on the screen.
                    let used = ui.cursor().top() - top + 16.0;
                    let room = (max_height - used).max(140.0);
                    ScrollArea::vertical()
                        .id_salt(("card-body", ed.id))
                        .max_height(room)
                        .min_scrolled_height(room)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_width(inside - 14.0);
                            deleted = body(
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
                // ⋯ and ✕ sit in the top-right corner, over the cover if there is one.
                let corner = ui.min_rect().right_top() + vec2(-14.0, 10.0);
                let bar =
                    egui::Rect::from_min_max(corner - vec2(64.0, 0.0), corner + vec2(0.0, 32.0));
                let mut bar_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(bar)
                        .layout(Layout::right_to_left(Align::Center)),
                );
                bar_ui.spacing_mut().item_spacing.x = 2.0;
                if covered {
                    bar_ui
                        .painter()
                        .rect_filled(bar.expand2(vec2(2.0, -1.0)), 8, p.raised);
                }
                if quiet_icon(&mut bar_ui, icons::CLOSE, p)
                    .on_hover_text(t().close_esc)
                    .clicked()
                {
                    keep = false;
                }
                overflow_menu(&mut bar_ui, p, t().card, |ui| {
                    if ui
                        .button(t().save_as_card_template)
                        .on_hover_text(t().save_card_template_hint)
                        .clicked()
                    {
                        save_template = true;
                    }
                    if ui.button(t().edit_fields).clicked() {
                        edit_fields = true;
                    }
                    if ui.button(t().print).clicked() {
                        print = true;
                    }
                    ui.separator();
                    if ui
                        .button(t().archive_card)
                        .on_hover_text(t().archive_card_hint)
                        .clicked()
                    {
                        archive = true;
                    }
                    if ui
                        .button(RichText::new(t().delete_card_menu).color(p.danger))
                        .clicked()
                    {
                        delete = true;
                    }
                });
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
        if self.modal_closes(&response) {
            keep = false;
        }
        let leaving = !keep || archive || save_template || edit_fields;
        if leaving {
            self.keep_unsent(ed);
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
                        self.note_undo(ctx, t().label_deleted);
                        self.touch();
                    }
                }
            }
        }
        if let Some((project, next)) = self.apply_card_ops(ctx, project_id, ed, card_ops) {
            // Save this card first, then open the linked one.
            self.keep_unsent(ed);
            if self.board.save_card(project_id, &ed.draft) {
                self.touch();
            }
            self.open_card_in(project, next);
            return false;
        }
        if delete {
            if self.board.delete_card(project_id, ed.id) {
                self.note_undo(ctx, t().card_deleted);
                self.touch();
            }
            return false;
        }
        if archive {
            // Save the last edits first, then take the card off the board.
            self.board.save_card(project_id, &ed.draft);
            if self.board.archive_card(project_id, ed.id) {
                self.note_undo(ctx, t().card_archived);
                self.touch();
            }
            return false;
        }
        if edit_fields {
            if self.board.save_card(project_id, &ed.draft) {
                self.touch();
            }
            self.open_project_section(project_id, ProjectSection::Fields);
            return false;
        }
        if save_template {
            if self.board.save_card(project_id, &ed.draft) {
                self.touch();
            }
            self.dialog = crate::app::Dialog::SaveCardTemplate {
                project_id,
                card_id: ed.id,
                name: ed.draft.title.clone(),
            };
            return false;
        }
        if self.board.save_card(project_id, &ed.draft) {
            if let Some(text) = deleted {
                self.note_undo(ctx, text);
            }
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
        if print {
            self.print_card(ctx, project_id, ed.id);
        }
        // The estimate box starts from the card's own the next time.
        if !std::mem::take(&mut ed.time_open) {
            ed.links.estimate = None;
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
    ) -> Option<(u64, u64)> {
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
                        self.note_undo(ctx, t().attachment_removed);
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
                        self.note_undo(ctx, t().comment_deleted);
                        self.touch();
                    }
                }
                CardOp::OpenUrl(url) => crate::system::open_url(&url),
                CardOp::OpenCard(id) if id != ed.id => open = Some((project_id, id)),
                CardOp::OpenCard(_) => {}
                CardOp::OpenCardIn(project, id) => open = Some((project, id)),
                CardOp::AddBlocker(id) => {
                    if self.board.add_blocker(project_id, ed.id, id) {
                        self.touch();
                    } else {
                        self.note(ctx, t().link_refused);
                    }
                }
                CardOp::RemoveBlocker(id) => {
                    if self.board.remove_blocker(project_id, ed.id, id) {
                        self.touch();
                    }
                }
                CardOp::SetParent(card, parent) => {
                    let home = self.board.find_card(card).map(|(project, _)| project);
                    if home.is_some_and(|home| self.board.set_parent(home, card, parent)) {
                        self.touch();
                    } else if parent.is_some() {
                        self.note(ctx, t().link_refused);
                    }
                }
                CardOp::NewPart(title) => {
                    self.board.add_part(project_id, ed.id, &title, None);
                    self.touch();
                }
                CardOp::ItemToCard(index) if index < ed.draft.checklist.len() => {
                    let item = ed.draft.checklist.remove(index);
                    if self
                        .board
                        .add_part(project_id, ed.id, &item.text, item.due)
                        .is_some()
                    {
                        self.note_undo(ctx, t().item_now_card);
                        self.touch();
                    } else {
                        ed.draft.checklist.insert(index, item);
                    }
                }
                CardOp::ItemToCard(_) => {}
                CardOp::StartTimer => {
                    if self.board.start_timer(project_id, ed.id, store::now_unix()) {
                        self.touch();
                    }
                }
                CardOp::StopTimer => {
                    if self.board.stop_timer(project_id, ed.id, store::now_unix()) {
                        self.touch();
                    }
                }
                CardOp::StartFocus => self.start_focus(project_id, ed.id),
                CardOp::StopFocus => self.stop_focus(),
                CardOp::FocusMinutes(work, rest) => {
                    self.prefs.focus_minutes = work;
                    self.prefs.break_minutes = rest;
                    self.touch();
                }
                CardOp::PasteImage(image) => self.attach_pasted(ctx, project_id, ed.id, &image),
                CardOp::AddTime(minutes) => {
                    let now = store::now_unix();
                    if self.board.add_time(project_id, ed.id, minutes, now) {
                        self.touch();
                    }
                }
                CardOp::RemoveTime(id) => {
                    if self.board.remove_time(project_id, ed.id, id) {
                        self.touch();
                    }
                }
            }
        }
        open
    }

    /// Saves a picture from the clipboard as an attachment of the card.
    pub(crate) fn attach_pasted(
        &mut self,
        ctx: &egui::Context,
        project_id: u64,
        card_id: u64,
        image: &egui::ColorImage,
    ) {
        let Some(card) = self.board.card(project_id, card_id) else {
            return;
        };
        if card.attachments.len() >= crate::model::MAX_ATTACHMENTS {
            let limit = &crate::model::MAX_ATTACHMENTS;
            self.note(ctx, fill(t().attach_limit, &[limit]));
            return;
        }
        let when = chrono::Local::now().format("%Y-%m-%d %H.%M.%S");
        let name = format!("{} {when}.png", t().pasted_image);
        let [width, height] = image.resolution().map(|side| side as u32);
        let bytes = image
            .pixels()
            .iter()
            .flat_map(|pixel| pixel.to_srgba_unmultiplied())
            .collect();
        let saved = image::RgbaImage::from_raw(width, height, bytes)
            .filter(|_| width > 0 && height > 0)
            .and_then(|pixels| store::attach_image(&self.path, card_id, &name, &pixels).ok());
        let Some((file, size)) = saved else {
            self.note(ctx, fill(t().attach_failed, &[&name]));
            return;
        };
        let added = self
            .board
            .add_attachment(project_id, card_id, &name, &file, size);
        if added.is_some() {
            self.note_undo(ctx, t().image_pasted);
            self.touch();
        }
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

/// A picture pasted in this frame, with Ctrl+V anywhere in the window.
pub(crate) fn pasted_image(ctx: &egui::Context) -> Option<std::sync::Arc<egui::ColorImage>> {
    ctx.input(|input| {
        input.events.iter().find_map(|event| match event {
            egui::Event::PasteImage(image) => Some(image.clone()),
            _ => None,
        })
    })
}

/// What can be added to a card. The buttons are always here, even once the
/// card has the thing: a popup belongs to the button that opened it, and
/// would vanish with it after the first choice.
#[allow(clippy::too_many_arguments)]
fn action_row(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    labels: &[Label],
    image_cover: bool,
    cx: &CardContext,
    p: Palette,
    today: NaiveDate,
    ops: &mut Vec<LabelOp>,
    card_ops: &mut Vec<CardOp>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        let response = outline_icon_button(ui, icons::TAG, t().side_label, p);
        labels_popup(&response, ed, labels, p, ops);
        let response = outline_icon_button(ui, icons::CLOCK, t().side_date, p);
        date_popup(&response, ed, p, today);
        if outline_icon_button(ui, icons::CHECKLIST, t().side_checklist, p).clicked() {
            ed.show_checklist = true;
            ed.focus_new_item = true;
        }
        let limit = store::MAX_ATTACHMENT_BYTES / 1024 / 1024;
        if outline_icon_button(ui, icons::PAPERCLIP, t().side_attachment, p)
            .on_hover_text(format!(
                "{}\n{}",
                fill(t().attach_hint, &[&limit]),
                t().paste_hint
            ))
            .clicked()
        {
            card_ops.push(CardOp::PickFiles);
        }
        let response = outline_icon_button(ui, icons::FLAG, t().priority, p);
        card_links::priority_popup(&response, ed, p);
        let response = outline_icon_button(ui, icons::LINK, t().side_links, p);
        card_links::link_popup(&response, ed, cx, p, card_ops);
        let response = outline_icon_button(ui, icons::TIMER, t().side_time, p);
        card_links::time_popup(&response, ed, cx, p, card_ops);
        let response = outline_icon_button(ui, icons::COVER, t().side_cover, p);
        cover_popup(&response, ed, image_cover, p, card_ops);
    });
}

/// Everything below the header. Returns whether the checklist was deleted.
#[allow(clippy::too_many_arguments)]
fn body(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    labels: &[Label],
    fields: &[crate::model::Field],
    p: Palette,
    today: NaiveDate,
    ops: &mut Vec<LabelOp>,
    cx: &CardContext,
    card_ops: &mut Vec<CardOp>,
) -> Option<&'static str> {
    const GAP: f32 = 18.0;
    if !ed.draft.labels.is_empty() {
        let worn: Vec<Label> = ed
            .draft
            .labels
            .iter()
            .filter_map(|id| labels.iter().find(|label| label.id == *id))
            .cloned()
            .collect();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for label in &worn {
                let response = label_chip(ui, label, p, true, None, Sense::click());
                labels_popup(&response, ed, labels, p, ops);
            }
        });
        ui.add_space(6.0);
    }
    status_row(ui, ed, cx, p, today, card_ops);
    ui.add_space(GAP - 6.0);
    card_sections::description(ui, ed, cx, p, card_ops);
    ui.add_space(GAP);

    let mut deleted = None;
    if ed.show_checklist || !ed.draft.checklist.is_empty() {
        deleted = checklist(ui, ed, today, p, card_ops);
        ui.add_space(GAP);
    }
    if card_links::has_links(cx) {
        ui.scope(|ui| card_links::links(ui, ed, cx, p, card_ops));
        ui.add_space(GAP);
    }
    if !cx.card.attachments.is_empty() {
        card_sections::attachments(ui, cx, p, card_ops);
        ui.add_space(GAP);
    }
    if !fields.is_empty() {
        card_fields::values(ui, ed, fields, p);
        ui.add_space(GAP);
    }
    card_sections::activity(ui, ed, cx, p, card_ops);
    deleted
}

/// Where the card stands: its dates, the tick that marks it done, its
/// priority, the time worked, and any reminder and repeat.
fn status_row(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    cx: &CardContext,
    p: Palette,
    today: NaiveDate,
    ops: &mut Vec<CardOp>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 4.0);
        if let (Some(_), Some(state)) = (ed.draft.due, ed.draft.due_state(today)) {
            due_button(ui, ed, state, p, today);
        }
        ui.checkbox(&mut ed.draft.due_done, t().completed);
        if ed.draft.priority > 0 {
            let name = t().priority_names[usize::from(ed.draft.priority)];
            let color = card_links::priority_color(ed.draft.priority, p);
            let button = Button::new((
                icon(icons::FLAG, 13.0, color),
                RichText::new(name).size(13.0).color(p.ink),
            ))
            .fill(p.chip)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(0.0, 24.0));
            let response = ui.add(button).on_hover_text(t().priority);
            card_links::priority_popup(&response, ed, p);
        }
        card_links::time_chip(ui, ed, cx, p, ops);
        for (glyph, text) in schedule_summary(ed) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(icon(glyph, 12.0, p.text_secondary));
                caption(ui, &text, p);
            });
        }
    });
}

/// The dates as a button that opens the date popup.
fn due_button(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    state: DueState,
    p: Palette,
    today: NaiveDate,
) {
    let (ground, color) = due_colors(state, p);
    let ground = if ground == Color32::TRANSPARENT {
        p.chip
    } else {
        ground
    };
    let dates = crate::model::schedule_text(&ed.draft, today, true);
    let word = due_word(state);
    let text = if word.is_empty() || state == DueState::Done {
        dates
    } else {
        format!("{dates} · {word}")
    };
    let response = ui.add(
        Button::new((
            icon(due_icon(state), 14.0, color),
            RichText::new(text).size(13.0).color(color),
        ))
        .fill(ground)
        .stroke(Stroke::NONE)
        .corner_radius(6)
        .min_size(vec2(0.0, 28.0)),
    );
    date_popup(&response, ed, p, today);
}

/// Puts the item being typed at the end of the checklist.
fn add_item(ed: &mut CardEditor) {
    let text = std::mem::take(&mut ed.new_item);
    let text = text.trim();
    if !text.is_empty() && ed.draft.checklist.len() < MAX_CHECK_ITEMS {
        ed.draft.checklist.push(CheckItem {
            text: text.to_owned(),
            done: false,
            due: None,
        });
    }
}

/// The checklist. Returns what to say when something was deleted from it.
fn checklist(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    today: NaiveDate,
    p: Palette,
    ops: &mut Vec<CardOp>,
) -> Option<&'static str> {
    let total = ed.draft.checklist.len();
    let done = ed.draft.checklist.iter().filter(|item| item.done).count();
    let mut deleted = false;
    ui.horizontal(|ui| {
        heading(ui, t().checklist, p);
        if total > 0 {
            caption(ui, &format!("{done}/{total}"), p);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            overflow_menu(ui, p, t().checklist, |ui| {
                let text = RichText::new(t().delete_checklist).color(p.danger);
                deleted = ui.button(text).clicked();
            });
        });
    });
    if deleted {
        ed.draft.checklist.clear();
        ed.new_item.clear();
        ed.show_checklist = false;
        return (total > 0).then_some(t().checklist_deleted);
    }
    if total > 0 {
        let color = if done == total { p.success } else { p.ink };
        // The empty part of the bar uses the field color, which is the card color here.
        ui.scope(|ui| {
            ui.visuals_mut().extreme_bg_color = p.chip;
            ui.add(
                egui::ProgressBar::new(done as f32 / total as f32)
                    .desired_height(5.0)
                    .desired_width(ui.available_width())
                    .fill(color),
            );
        });
        ui.add_space(2.0);
    }
    let mut remove = None;
    let mut next = None;
    let mut to_card = None;
    let mut carried: Option<(usize, bool)> = None;
    let mut rows: Vec<egui::Rect> = Vec::with_capacity(total);
    let card = ed.id;
    let width = ui.available_width();
    ui.spacing_mut().item_spacing.y = 5.0;
    for (index, item) in ed.draft.checklist.iter_mut().enumerate() {
        let row = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (grip, _) = ui.allocate_exact_size(vec2(12.0, 24.0), Sense::hover());
            let grip = ui
                .interact(grip, Id::unique(("check-grip", card, index)), Sense::drag())
                .on_hover_cursor(egui::CursorIcon::Grab)
                .on_hover_text(t().drag_to_order);
            if grip.dragged() || grip.drag_stopped() {
                carried = Some((index, grip.drag_stopped()));
            }
            ui.checkbox(&mut item.done, "");
            let color = if item.done { p.text_secondary } else { p.ink };
            let date = item.due.map(|due| crate::model::format_day(due, today));
            let date = date.map(|text| {
                let late = !item.done && item.due.is_some_and(|due| due < today);
                let color = if late { p.danger } else { p.text_secondary };
                ui.painter()
                    .layout_no_wrap(text, egui::FontId::proportional(12.0), color)
            });
            let date_room = date.as_ref().map_or(0.0, |date| date.size().x + 10.0);
            let edit = ui.add(
                TextEdit::multiline(&mut item.text)
                    .id(check_item_id(card, index))
                    .char_limit(MAX_CHECK_TEXT)
                    .frame(Frame::NONE)
                    .margin(Margin::symmetric(0, 4))
                    .desired_rows(1)
                    .return_key(None)
                    .text_color(color)
                    .desired_width(width - 82.0 - date_room),
            );
            if edit.changed() {
                item.text = item.text.replace(['\n', '\r'], " ");
            }
            if edit.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                next = Some(index + 1);
            }
            (date, grip)
        });
        // The handle and the menu show on the row under the pointer; their
        // room is always kept.
        let line = row.response.rect.with_max_x(ui.max_rect().right());
        rows.push(line);
        let (date, grip) = row.inner;
        if let Some(date) = date {
            let place = egui::pos2(line.right() - 32.0 - date.size().x, line.top() + 6.0);
            ui.painter().galley(place, date, p.text_secondary);
        }
        let menu = Id::unique(("check-menu", card, index));
        let menu_open = egui::Popup::is_id_open(ui.ctx(), menu);
        let hovered = ui.rect_contains_pointer(line);
        if hovered || grip.dragged() {
            ui.painter().text(
                grip.rect.center(),
                egui::Align2::CENTER_CENTER,
                icons::GRIP,
                icons::font(13.0),
                p.text_tertiary,
            );
        }
        if hovered || menu_open {
            let place = egui::Rect::from_min_size(
                egui::pos2(line.right() - 26.0, line.top()),
                vec2(24.0, 24.0),
            );
            let mut corner = ui.new_child(egui::UiBuilder::new().max_rect(place));
            let button = small_icon(&mut corner, icons::CHEVRON_DOWN, p);
            egui::Popup::from_toggle_button_response(&button)
                .id(menu)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .width(236.0)
                .show(|ui| {
                    ui.set_width(236.0);
                    overline(ui, t().item_date, p);
                    if let Some(day) = calendar(ui, &mut ed.month, item.due, today, p) {
                        item.due = Some(day);
                        ui.close();
                    }
                    if item.due.is_some() && quiet_button(ui, t().remove_date, p.ink).clicked() {
                        item.due = None;
                        ui.close();
                    }
                    ui.separator();
                    if quiet_button(ui, t().item_to_card, p.ink).clicked() {
                        to_card = Some(index);
                        ui.close();
                    }
                    if quiet_button(ui, t().delete_item, p.danger).clicked() {
                        remove = Some(index);
                        ui.close();
                    }
                });
        }
    }
    if let Some((from, dropped)) = carried
        && let Some(pointer) = ui.ctx().pointer_interact_pos()
    {
        // The gap the item would land in, counted with the item still there.
        let gap = rows
            .iter()
            .position(|row| pointer.y < row.center().y)
            .unwrap_or(rows.len());
        let y = match rows.get(gap) {
            Some(row) => row.top() - 2.0,
            None => rows[rows.len() - 1].bottom() + 2.0,
        };
        let stroke = Stroke::new(2.0, p.focus);
        ui.painter().hline(rows[from].x_range(), y, stroke);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        if dropped {
            let to = if gap > from { gap - 1 } else { gap };
            let item = ed.draft.checklist.remove(from);
            ed.draft.checklist.insert(to, item);
            forget_typing(ui.ctx(), card, from.min(to)..total);
        }
    }
    if let Some(index) = to_card
        && !ed.draft.checklist[index].text.trim().is_empty()
    {
        ops.push(CardOp::ItemToCard(index));
        forget_typing(ui.ctx(), card, index..total);
    }
    if let Some(index) = next {
        if index < total {
            ui.memory_mut(|memory| memory.request_focus(check_item_id(card, index)));
        } else {
            ed.focus_new_item = true;
        }
    }
    let deleted = remove.map(|index| {
        ed.draft.checklist.remove(index);
        forget_typing(ui.ctx(), card, index..total);
        t().item_deleted
    });
    if total < MAX_CHECK_ITEMS {
        ui.add_space(4.0);
        let mut add = false;
        ui.horizontal(|ui| {
            let typing = !ed.new_item.trim().is_empty();
            let response = ui.add(
                TextEdit::singleline(&mut ed.new_item)
                    .char_limit(MAX_CHECK_TEXT)
                    .id_salt("new-check-item")
                    .hint_text(t().add_item_hint)
                    .desired_width(if typing { width - 90.0 } else { width })
                    .margin(Margin::symmetric(8, 6)),
            );
            if ed.focus_new_item {
                response.request_focus();
                response.scroll_to_me(None);
                ed.focus_new_item = false;
            }
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                add = true;
            }
            add |= typing && accent_button(ui, t().add, p).clicked();
        });
        if add && !ed.new_item.trim().is_empty() {
            add_item(ed);
            ed.focus_new_item = true;
        }
    }
    deleted
}

/// Items moved to other rows' boxes: Ctrl+Z there must not bring back what
/// another item said.
fn forget_typing(ctx: &egui::Context, card: u64, rows: std::ops::Range<usize>) {
    for row in rows {
        let id = check_item_id(card, row);
        if let Some(mut state) = TextEdit::load_state(ctx, id) {
            state.clear_undoer();
            state.store(ctx, id);
        }
    }
}

/// A checklist row's text box. It names the card, because a box keeps its own
/// undo history under its id.
fn check_item_id(card: u64, index: usize) -> Id {
    Id::unique(("check-item", card, index))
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
    let shown = popup(response).width(280.0).show(|ui| {
        ui.set_width(280.0);
        match &mut ed.label_edit {
            None => {
                heading(ui, t().labels, p);
                ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                    for label in labels {
                        let worn = ed.draft.labels.contains(&label.id);
                        let size = vec2(ui.available_width(), 28.0);
                        let layout = Layout::right_to_left(Align::Center);
                        ui.allocate_ui_with_layout(size, layout, |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if small_icon(ui, icons::PENCIL, p)
                                .on_hover_text(t().edit_label)
                                .clicked()
                            {
                                ed.focus_label = true;
                                ed.label_edit = Some(LabelEdit {
                                    id: Some(label.id),
                                    name: label.name.clone(),
                                    color: label.color,
                                });
                            }
                            if label_row(ui, label, Some(worn), p).clicked() {
                                if worn {
                                    ed.draft.labels.retain(|id| *id != label.id);
                                } else {
                                    ed.draft.labels.push(label.id);
                                }
                            }
                        });
                    }
                });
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
                    ed.focus_label = true;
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
                let field = ui.add(
                    TextEdit::singleline(&mut edit.name)
                        .hint_text(t().optional)
                        .desired_width(f32::INFINITY),
                );
                if std::mem::take(&mut ed.focus_label) {
                    field.request_focus();
                }
                let enter =
                    field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                overline(ui, t().color, p);
                color_grid(ui, Some(edit.color), p, |color| edit.color = color);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, t().save, p).clicked() || enter {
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
    // A form left half filled in doesn't wait there for the next time.
    if shown.is_some_and(|shown| shown.response.should_close()) {
        ed.label_edit = None;
    }
}

/// The calendar on the left, the time, reminder and repeat on the right, at
/// one size whatever is set, so nothing moves under the pointer.
fn date_popup(response: &egui::Response, ed: &mut CardEditor, p: Palette, today: NaiveDate) {
    const LEFT: f32 = 236.0;
    const RIGHT: f32 = 236.0;
    popup(response).width(LEFT + RIGHT + 25.0).show(|ui| {
        ui.set_width(LEFT + RIGHT + 25.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.vertical(|ui| {
                ui.set_width(LEFT);
                if ed.draft.due.is_none() {
                    ed.pick_start = false;
                }
                // Which date the calendar below sets.
                let mut tab = ed.pick_start as u8;
                ui.add_enabled_ui(ed.draft.due.is_some(), |ui| {
                    if segmented(ui, &[t().due_tab, t().start_date], &mut tab, p) {
                        ed.pick_start = tab == 1;
                    }
                });
                ui.add_space(4.0);
                let shown = if ed.pick_start {
                    ed.draft.start
                } else {
                    ed.draft.due
                };
                let mut picked = calendar(ui, &mut ed.month, shown, today, p);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (text, days) in [(t().today, 0), (t().tomorrow, 1), (t().one_week, 7)] {
                        if ui.button(RichText::new(text).size(12.5)).clicked() {
                            let day = today + Duration::days(days);
                            ed.month = day.with_day(1).unwrap_or(day);
                            picked = Some(day);
                        }
                    }
                });
                if let Some(day) = picked {
                    set_date(ed, day);
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(RIGHT);
                if ed.draft.due.is_none() {
                    caption(ui, t().pick_date_first, p);
                    return;
                }
                time_controls(ui, ed);
                ui.add_space(8.0);
                reminder_controls(ui, ed, p);
                ui.add_space(8.0);
                repeat_controls(ui, ed, p);
                ui.add_space(8.0);
                if ed.pick_start && ed.draft.start.is_some() {
                    if quiet_button(ui, t().remove_start, p.danger).clicked() {
                        ed.draft.start = None;
                    }
                } else if quiet_button(ui, t().remove_date, p.danger).clicked() {
                    ed.draft.due = None;
                    ed.draft.due_done = false;
                    ed.draft.due_time = None;
                    ed.draft.start = None;
                    ed.draft.remind = None;
                    ed.draft.repeat = None;
                    ui.close();
                }
            });
        });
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
            .selectable_label(ed.draft.remind.is_none(), t().reminder_none)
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
    if let Some(repeat) = ed.draft.repeat {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            caption(ui, t().repeat_every, p);
            let mut every = ed.draft.repeat_every.max(1);
            let range = 1..=crate::model::MAX_REPEAT_EVERY;
            if ui
                .add(egui::DragValue::new(&mut every).range(range).speed(0.1))
                .changed()
            {
                ed.draft.repeat_every = if every > 1 { every } else { 0 };
            }
            let index = Repeat::ALL.iter().position(|r| *r == repeat).unwrap_or(0);
            caption(ui, t().repeat_units[index], p);
        });
        if repeat == Repeat::Daily {
            ui.checkbox(&mut ed.draft.repeat_weekdays, t().weekdays_only);
        }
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
    if let Some(text) = crate::model::repeat_text(&ed.draft) {
        parts.push((icons::REPEAT, text));
    }
    parts
}

fn cover_popup(
    response: &egui::Response,
    ed: &mut CardEditor,
    image: bool,
    p: Palette,
    card_ops: &mut Vec<CardOp>,
) {
    popup(response).width(250.0).show(|ui| {
        heading(ui, t().cover_color, p);
        color_grid(ui, ed.draft.cover, p, |color| ed.draft.cover = Some(color));
        if ed.draft.cover.is_some() || image {
            ui.add_space(4.0);
            if quiet_button(ui, t().remove_cover, p.danger).clicked() {
                ed.draft.cover = None;
                if image {
                    card_ops.push(CardOp::SetCoverImage(None));
                }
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
