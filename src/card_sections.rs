//! The parts of the card window added in Card 2.0: the Markdown
//! description, attachments, and the activity feed with comments.
//!
//! These read the card as it is on the board and ask for changes through
//! `CardOp`, which `card_modal` applies after drawing. They never write into
//! the window's draft directly, except for the description text itself.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate, TimeZone};
use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, CursorIcon, Frame, Key, Layout, Margin, Modifiers,
    PopupCloseBehavior, Rect, RichText, Sense, Stroke, TextEdit, UiBuilder, vec2,
};

use crate::app::CardEditor;
use crate::filter::fold;
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::markdown::{self, Click};
use crate::model::{Activity, Attachment, Card, format_day};
use crate::store;
use crate::theme::Palette;
use crate::widgets::{
    accent_button, caption, file_size, file_uri, heading, image_cover, quiet_button, semibold,
};

/// A change the card window asks for.
pub(crate) enum CardOp {
    PickFiles,
    AddFiles(Vec<PathBuf>),
    RemoveAttachment(u64),
    SetCoverImage(Option<u64>),
    OpenFile(PathBuf),
    RevealFile(PathBuf),
    AddComment(String),
    DeleteComment(u64),
    OpenUrl(String),
    /// Open another card in the same project.
    OpenCard(u64),
    /// Open a card in some project: the project, then the card.
    OpenCardIn(u64, u64),
    AddBlocker(u64),
    RemoveBlocker(u64),
    /// Makes the first card part of the second, or of none.
    SetParent(u64, Option<u64>),
    /// A new card that is part of this one.
    NewPart(String),
    StartTimer,
    StopTimer,
    StartFocus,
    StopFocus,
    /// Minutes of work and of the break.
    FocusMinutes(u16, u16),
    /// A picture from the clipboard.
    PasteImage(std::sync::Arc<egui::ColorImage>),
    AddTime(u32),
    RemoveTime(u64),
    /// Turns a checklist item into a card that is part of this one.
    ItemToCard(usize),
}

/// What the sections need to know about the card and its surroundings.
pub(crate) struct CardContext<'a> {
    /// The card as it is on the board.
    pub card: &'a Card,
    pub board: &'a crate::model::Board,
    /// The save file, which attachment paths are relative to.
    pub data_path: &'a Path,
    pub today: NaiveDate,
    /// Card titles in this project, folded for matching, to their ids.
    pub titles: &'a HashMap<String, u64>,
    /// The focus time running on this card.
    pub focus: Option<crate::focus::Focus>,
    /// Minutes of work and of the break.
    pub focus_minutes: (u16, u16),
}

const TILE: egui::Vec2 = vec2(150.0, 112.0);
const THUMB_HEIGHT: f32 = 70.0;

/// "Nov 20, 14:05" in local time.
pub fn moment(unix: i64, today: NaiveDate) -> String {
    match Local.timestamp_opt(unix, 0).single() {
        Some(time) => format!(
            "{}, {}",
            format_day(time.date_naive(), today),
            time.format("%H:%M")
        ),
        None => String::new(),
    }
}

fn markdown_style<'a>(
    p: Palette,
    size: f32,
    exists: &'a dyn Fn(&str) -> bool,
) -> markdown::Style<'a> {
    markdown::Style {
        p,
        size,
        card_exists: exists,
        missing_card_hint: t().card_link_missing,
    }
}

fn handle_click(click: Option<Click>, cx: &CardContext, ops: &mut Vec<CardOp>) -> Option<usize> {
    match click? {
        Click::Url(url) => ops.push(CardOp::OpenUrl(url)),
        Click::Card(title) => {
            if let Some(id) = cx.titles.get(&fold(&title)) {
                ops.push(CardOp::OpenCard(*id));
            }
        }
        Click::ToggleTask(line) => return Some(line),
    }
    None
}

/// The description: rendered Markdown, or the text field while editing.
pub(crate) fn description(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    cx: &CardContext,
    p: Palette,
    ops: &mut Vec<CardOp>,
) {
    let empty = ed.draft.note.trim().is_empty();
    let editing = ed.editing_note;
    ui.horizontal(|ui| {
        heading(ui, t().description, p);
        if !empty {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (glyph, text) = if editing {
                    (icons::EYE, t().preview)
                } else {
                    (icons::PENCIL, t().edit)
                };
                if ui
                    .add(
                        Button::new((
                            icon(glyph, 13.0, p.text_secondary),
                            RichText::new(text).size(12.5).color(p.text_secondary),
                        ))
                        .frame_when_inactive(false)
                        .stroke(Stroke::NONE),
                    )
                    .clicked()
                {
                    ed.editing_note = !editing;
                }
            });
        }
    });
    if empty && !editing {
        // One line until it is needed.
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
        let ground = if response.hovered() { p.hover } else { p.chip };
        ui.painter().rect_filled(rect, 6, ground);
        ui.painter().text(
            egui::pos2(rect.left() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            t().description_hint,
            egui::FontId::proportional(13.5),
            p.text_secondary,
        );
        if response.on_hover_cursor(CursorIcon::Text).clicked() {
            ed.editing_note = true;
            ed.focus_note = true;
        }
        return;
    }
    if editing {
        let response = ui.add(
            TextEdit::multiline(&mut ed.draft.note)
                .char_limit(crate::model::MAX_NOTE)
                .id_salt("card-note")
                .hint_text(t().description_hint)
                .desired_rows(6)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 8)),
        );
        if ed.focus_note {
            response.request_focus();
            ed.focus_note = false;
        }
        // Leaving the field shows the result, as in Trello.
        if response.lost_focus() {
            ed.editing_note = false;
        }
        ui.label(
            RichText::new(t().markdown_help)
                .size(11.5)
                .color(p.text_tertiary),
        );
        return;
    }
    let exists = |title: &str| cx.titles.contains_key(&fold(title));
    let style = markdown_style(p, 13.5, &exists);
    let mut click = None;
    // The frame senses clicks underneath its contents, so links still work
    // and a click anywhere else starts editing.
    let frame = ui.scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
        Frame::new()
            .inner_margin(Margin::symmetric(10, 8))
            .corner_radius(6)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                click = markdown::show(ui, &ed.draft.note, &style);
            });
    });
    let response = frame.response.on_hover_cursor(CursorIcon::Text);
    if response.hovered() {
        ui.painter().rect_stroke(
            response.rect,
            6,
            Stroke::new(1.0, p.line),
            egui::StrokeKind::Inside,
        );
    }
    if response.clicked() && click.is_none() {
        ed.editing_note = true;
        ed.focus_note = true;
    }
    if let Some(line) = handle_click(click, cx, ops) {
        ed.draft.note = markdown::toggle_task(&ed.draft.note, line);
    }
}

/// Attachment tiles, with an "Add file" tile at the end.
pub(crate) fn attachments(ui: &mut egui::Ui, cx: &CardContext, p: Palette, ops: &mut Vec<CardOp>) {
    heading(ui, t().attachments, p);
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        for attachment in &cx.card.attachments {
            attachment_tile(ui, attachment, cx, p, ops);
        }
        let (rect, response) = ui.allocate_exact_size(TILE, Sense::click());
        let response = response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(fill(
                t().attach_hint,
                &[&(store::MAX_ATTACHMENT_BYTES / 1024 / 1024)],
            ));
        let stroke = if response.hovered() {
            p.text_tertiary
        } else {
            p.line_strong
        };
        dashed_rect(ui, rect, stroke);
        ui.painter().text(
            rect.center() - vec2(0.0, 10.0),
            egui::Align2::CENTER_CENTER,
            icons::PLUS,
            icons::font(18.0),
            p.text_secondary,
        );
        ui.painter().text(
            rect.center() + vec2(0.0, 14.0),
            egui::Align2::CENTER_CENTER,
            t().add_file,
            egui::FontId::proportional(12.5),
            p.text_secondary,
        );
        if response.clicked() {
            ops.push(CardOp::PickFiles);
        }
    });
}

fn attachment_tile(
    ui: &mut egui::Ui,
    attachment: &Attachment,
    cx: &CardContext,
    p: Palette,
    ops: &mut Vec<CardOp>,
) {
    let path = store::attachment_path(cx.data_path, &attachment.file);
    let present = path.as_ref().is_some_and(|path| path.is_file());
    let is_cover = cx.card.cover_image == Some(attachment.id);
    let (rect, response) = ui.allocate_exact_size(TILE, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter();
    let border = if is_cover {
        Stroke::new(2.0, p.ink)
    } else if response.hovered() {
        Stroke::new(1.0, p.line_strong)
    } else {
        Stroke::new(1.0, p.line)
    };
    painter.rect_filled(rect, 8, p.card);

    let thumb = Rect::from_min_size(rect.min, vec2(rect.width(), THUMB_HEIGHT));
    let thumb_corners = CornerRadius {
        nw: 8,
        ne: 8,
        sw: 0,
        se: 0,
    };
    match &path {
        Some(path) if present && attachment.is_image() => {
            image_cover(ui, thumb, &file_uri(path), thumb_corners, p);
        }
        _ => {
            painter.rect_filled(thumb, thumb_corners, p.chip);
            let glyph = if present { icons::FILE } else { icons::ALERT };
            let color = if present { p.text_secondary } else { p.warning };
            painter.text(
                thumb.center(),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(22.0),
                color,
            );
            if present {
                let extension = Path::new(&attachment.name)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .unwrap_or_default()
                    .to_uppercase();
                painter.text(
                    thumb.center() + vec2(0.0, 22.0),
                    egui::Align2::CENTER_CENTER,
                    extension,
                    semibold(10.0),
                    p.text_tertiary,
                );
            }
        }
    }
    painter.rect_stroke(rect, 8, border, egui::StrokeKind::Inside);

    // Name and size under the thumbnail, with a menu button on the right.
    let text_left = rect.left() + 10.0;
    let menu_rect = Rect::from_min_size(
        egui::pos2(rect.right() - 30.0, thumb.bottom() + 8.0),
        vec2(24.0, 24.0),
    );
    let name_width = menu_rect.left() - text_left - 4.0;
    let name = crate::widgets::one_line(
        painter,
        &attachment.name,
        egui::FontId::proportional(12.5),
        p.ink,
        name_width,
    );
    painter.galley(egui::pos2(text_left, thumb.bottom() + 5.0), name, p.ink);
    let detail = if present {
        let size = file_size(attachment.size);
        if is_cover {
            format!("{size} · {}", t().side_cover)
        } else {
            size
        }
    } else {
        t().file_missing.to_owned()
    };
    painter.with_clip_rect(rect).text(
        egui::pos2(text_left, rect.bottom() - 6.0),
        egui::Align2::LEFT_BOTTOM,
        detail,
        egui::FontId::proportional(11.0),
        if present { p.text_tertiary } else { p.warning },
    );

    // Drawn by hand rather than added as a widget, so it takes no room in
    // the wrapping row of tiles.
    let menu = ui
        .interact(
            menu_rect,
            egui::Id::unique(("attachment-menu", attachment.id)),
            Sense::click(),
        )
        .on_hover_cursor(CursorIcon::PointingHand);
    if menu.hovered() {
        ui.painter().rect_filled(menu_rect, 6, p.hover);
    }
    crate::widgets::more_dots(ui.painter(), menu_rect.center(), p.text_secondary);
    egui::Popup::from_toggle_button_response(&menu)
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.set_min_width(170.0);
            if let Some(path) = path.as_ref().filter(|_| present) {
                if ui
                    .button((icon(icons::EXTERNAL, 13.0, p.text_secondary), t().open_file))
                    .clicked()
                {
                    ops.push(CardOp::OpenFile(path.clone()));
                }
                if ui
                    .button((
                        icon(icons::FOLDER_OPEN, 13.0, p.text_secondary),
                        t().show_in_folder,
                    ))
                    .clicked()
                {
                    ops.push(CardOp::RevealFile(path.clone()));
                }
                if attachment.is_image() {
                    if is_cover {
                        if ui
                            .button((icon(icons::COVER, 13.0, p.text_secondary), t().remove_cover))
                            .clicked()
                        {
                            ops.push(CardOp::SetCoverImage(None));
                        }
                    } else if ui
                        .button((icon(icons::IMAGE, 13.0, p.text_secondary), t().make_cover))
                        .clicked()
                    {
                        ops.push(CardOp::SetCoverImage(Some(attachment.id)));
                    }
                }
                ui.separator();
            }
            if ui
                .button((
                    icon(icons::TRASH, 13.0, p.danger),
                    RichText::new(t().remove_attachment).color(p.danger),
                ))
                .clicked()
            {
                ops.push(CardOp::RemoveAttachment(attachment.id));
            }
        });

    if !present {
        response.clone().on_hover_text(t().attachment_missing);
    } else {
        response.clone().on_hover_text(&attachment.name);
    }
    if response.clicked()
        && !menu.clicked()
        && let Some(path) = path.filter(|_| present)
    {
        ops.push(CardOp::OpenFile(path));
    }
}

fn dashed_rect(ui: &egui::Ui, rect: Rect, color: Color32) {
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    let stroke = Stroke::new(1.0, color);
    for pair in corners.windows(2) {
        ui.painter()
            .extend(egui::Shape::dashed_line(pair, stroke, 5.0, 4.0));
    }
}

/// One entry in the activity feed, newest first.
enum Entry<'a> {
    Comment(&'a crate::model::Comment),
    Event(&'a Activity),
    Created(i64),
}

impl Entry<'_> {
    fn at(&self) -> i64 {
        match self {
            Entry::Comment(comment) => comment.at,
            Entry::Event(activity) => activity.at(),
            Entry::Created(at) => *at,
        }
    }
}

/// The comment box and the card's history, newest first.
pub(crate) fn activity(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    cx: &CardContext,
    p: Palette,
    ops: &mut Vec<CardOp>,
) {
    ui.horizontal(|ui| {
        heading(ui, t().comments, p);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let text = if ed.show_history {
                t().hide_history
            } else {
                t().show_history
            };
            if quiet_button(ui, text, p.text_secondary).clicked() {
                ed.show_history = !ed.show_history;
            }
        });
    });
    let response = ui.add(
        TextEdit::multiline(&mut ed.new_comment)
            .char_limit(crate::model::MAX_COMMENT)
            .id_salt("card-comment")
            .hint_text(t().comment_hint)
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(10, 8)),
    );
    let send_key = response.has_focus()
        && ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Enter));
    if !ed.new_comment.trim().is_empty() {
        ui.horizontal(|ui| {
            if accent_button(ui, t().comment_button, p).clicked() || send_key {
                ops.push(CardOp::AddComment(std::mem::take(&mut ed.new_comment)));
            }
            caption(ui, "Ctrl+Enter", p);
        });
    }
    ui.add_space(8.0);

    let mut entries: Vec<Entry> = cx.card.comments.iter().map(Entry::Comment).collect();
    if ed.show_history {
        entries.extend(cx.card.activity.iter().map(Entry::Event));
    }
    // Cards from some older imports have no creation time.
    if ed.show_history && cx.card.created_at > 0 {
        entries.push(Entry::Created(cx.card.created_at));
    }
    // Newest first; on equal times a comment stays above the event it follows.
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.at()));

    let exists = |title: &str| cx.titles.contains_key(&fold(title));
    for entry in entries {
        ui.horizontal_top(|ui| {
            let (glyph, text) = match &entry {
                Entry::Comment(_) => (icons::COMMENT, None),
                Entry::Event(Activity::Moved { from, to, .. }) => {
                    (icons::ARROW_RIGHT, Some(fill(t().act_moved, &[from, to])))
                }
                Entry::Event(Activity::Archived { .. }) => {
                    (icons::ARCHIVE, Some(t().act_archived.to_owned()))
                }
                Entry::Event(Activity::Restored { to, .. }) => {
                    (icons::RESTORE, Some(fill(t().act_restored, &[to])))
                }
                Entry::Event(Activity::Completed { .. }) => {
                    (icons::CHECK, Some(t().act_completed.to_owned()))
                }
                Entry::Created(_) => (icons::PLUS, Some(t().act_created.to_owned())),
            };
            let (dot, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 12.0, p.chip);
            ui.painter().text(
                dot.center(),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(12.0),
                p.text_secondary,
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                match (&entry, text) {
                    (Entry::Comment(comment), _) => {
                        let style = markdown_style(p, 13.0, &exists);
                        let mut click = None;
                        let bubble = Frame::new()
                            .fill(p.hover)
                            .corner_radius(8)
                            .inner_margin(Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                click = markdown::show(ui, &comment.text, &style);
                            })
                            .response;
                        // Ticking a box in a comment isn't meant to change it.
                        let _ = handle_click(click, cx, ops);
                        ui.horizontal(|ui| {
                            caption(ui, &moment(comment.at, cx.today), p);
                            let hovered =
                                ui.rect_contains_pointer(bubble.rect.union(ui.max_rect()));
                            // Its room is kept, so nothing moves as it shows.
                            ui.scope(|ui| {
                                ui.set_height(18.0);
                                if !hovered {
                                    ui.set_invisible();
                                }
                                let text = RichText::new(t().delete_comment)
                                    .size(12.0)
                                    .color(p.text_secondary);
                                if ui.add(Button::new(text).frame(false)).clicked() {
                                    ops.push(CardOp::DeleteComment(comment.id));
                                }
                            });
                        });
                    }
                    (entry, Some(text)) => {
                        ui.add_space(3.0);
                        ui.label(RichText::new(text).size(13.0).color(p.ink));
                        caption(ui, &moment(entry.at(), cx.today), p);
                    }
                    _ => {}
                }
            });
        });
        ui.add_space(6.0);
    }
}
