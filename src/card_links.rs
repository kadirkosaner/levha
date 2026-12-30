//! Linked cards and time in the card window: what the card waits for, what
//! it is part of and its own parts; the timer, the estimate and the log.

use eframe::egui::{
    self, Align, Button, Color32, Id, Key, Layout, Margin, RichText, ScrollArea, Sense, Stroke,
    TextEdit, pos2, vec2,
};

use crate::app::{CardEditor, row_close};
use crate::card_sections::{CardContext, CardOp, moment};
use crate::filter::fold;
use crate::focus::Phase;
use crate::i18n::t;
use crate::icons::{self, icon};
use crate::model::{Board, MAX_PRIORITY, MAX_TITLE};
use crate::store::now_unix;
use crate::theme::Palette;
use crate::timelog::{clock, parse_minutes};
use crate::widgets::{
    accent_button, caption, heading, medium, one_line, outline_icon_button, overline, quiet_button,
    segmented,
};

/// What is being typed in the links and time popups.
#[derive(Default)]
pub(crate) struct LinkTyping {
    query: String,
    kind: u8,
    new_part: String,
    pub estimate: Option<String>,
    minutes: String,
}

/// How many found cards the link popup lists.
const FOUND: usize = 30;

pub(crate) fn priority_color(priority: u8, p: Palette) -> Color32 {
    match priority {
        3 => p.danger,
        2 => p.warning,
        1 => p.focus,
        _ => p.text_tertiary,
    }
}

/// The priorities as menu rows.
pub(crate) fn priority_rows(ui: &mut egui::Ui, current: Option<u8>, p: Palette) -> Option<u8> {
    let mut chosen = None;
    ui.set_min_width(150.0);
    for priority in (0..=MAX_PRIORITY).rev() {
        let name = t().priority_names[usize::from(priority)];
        let row = Button::new((
            icon(icons::FLAG, 13.0, priority_color(priority, p)),
            RichText::new(name).color(p.ink),
        ))
        .selected(current == Some(priority));
        if ui.add(row).clicked() {
            chosen = Some(priority);
            ui.close();
        }
    }
    chosen
}

pub(crate) fn priority_popup(response: &egui::Response, ed: &mut CardEditor, p: Palette) {
    egui::Popup::menu(response).show(|ui| {
        if let Some(priority) = priority_rows(ui, Some(ed.draft.priority), p) {
            ed.draft.priority = priority;
        }
    });
}

/// Finds a card in any project and links it.
pub(crate) fn link_popup(
    response: &egui::Response,
    ed: &mut CardEditor,
    cx: &CardContext,
    p: Palette,
    ops: &mut Vec<CardOp>,
) {
    let popup = egui::Popup::from_toggle_button_response(response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .gap(4.0)
        .width(340.0);
    let shown = popup.show(|ui| {
        ui.set_width(340.0);
        segmented(ui, &t().link_kinds, &mut ed.links.kind, p);
        caption(ui, t().link_kind_hints[usize::from(ed.links.kind)], p);
        ui.add_space(4.0);
        let field = ui.add(
            TextEdit::singleline(&mut ed.links.query)
                .hint_text(t().find_card)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 7)),
        );
        if ui.memory(|memory| memory.focused().is_none()) {
            field.request_focus();
        }
        ui.add_space(4.0);
        let words = fold(ed.links.query.trim());
        let mut found = candidates(cx.board, ed.id, ed.links.kind, &words);
        found.truncate(FOUND);
        if found.is_empty() {
            caption(ui, t().no_cards_found, p);
        }
        let enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (index, (project, card)) in found.into_iter().enumerate() {
                let row = card_row(ui, cx.board, (project, card), "found", false, p);
                if row.opened || (enter && index == 0 && !words.is_empty()) {
                    ops.push(match ed.links.kind {
                        0 => CardOp::AddBlocker(card),
                        1 => CardOp::SetParent(ed.id, Some(card)),
                        _ => CardOp::SetParent(card, Some(ed.id)),
                    });
                    ui.close();
                }
            }
        });
    });
    if shown.is_none() {
        ed.links.query.clear();
    }
}

/// Cards on the board whose title has `words`, without those already linked
/// this way; this project's come first.
fn candidates(board: &Board, own: u64, kind: u8, words: &str) -> Vec<(u64, u64)> {
    let home = board.find_card(own).map(|(project, _)| project);
    let mine = home.and_then(|id| board.projects[&id].cards.get(&own));
    let linked = |card: &crate::model::Card| match kind {
        0 => mine.is_some_and(|mine| mine.blocked_by.contains(&card.id)),
        1 => mine.is_some_and(|mine| mine.parent == Some(card.id)),
        _ => card.parent == Some(own),
    };
    let mut projects: Vec<u64> = board.project_order.clone();
    projects.sort_by_key(|id| Some(*id) != home);
    projects
        .iter()
        .filter_map(|id| board.projects.get(id))
        .flat_map(|project| {
            project
                .column_order
                .iter()
                .filter_map(|id| project.columns.get(id))
                .flat_map(|column| &column.card_ids)
                .filter_map(|id| project.cards.get(id))
                .filter(|card| card.id != own && !linked(card) && fold(&card.title).contains(words))
                .map(|card| (project.id, card.id))
        })
        .take(FOUND + 1)
        .collect()
}

struct RowAnswer {
    opened: bool,
    removed: bool,
}

/// A linked card: whether it is done, its title and where it is.
fn card_row(
    ui: &mut egui::Ui,
    board: &Board,
    (project_id, card_id): (u64, u64),
    place: &str,
    removable: bool,
    p: Palette,
) -> RowAnswer {
    let mut answer = RowAnswer {
        opened: false,
        removed: false,
    };
    let Some(project) = board.projects.get(&project_id) else {
        return answer;
    };
    let Some(card) = project.cards.get(&card_id) else {
        return answer;
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let id = Id::unique(("linked-card", place, card_id));
    let row = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = ui.rect_contains_pointer(rect);
    if hovered {
        ui.painter().rect_filled(rect, 6, p.hover);
    }
    let archived = project.archived.contains(&card_id);
    let (glyph, color) = if card.due_done || archived {
        (icons::SAVED, p.success)
    } else {
        (icons::CIRCLE, p.text_tertiary)
    };
    let y = rect.center().y;
    ui.painter().text(
        pos2(rect.left() + 14.0, y),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(14.0),
        color,
    );
    let list = project
        .column_of(card_id)
        .and_then(|id| project.columns.get(&id))
        .map_or(t().archive, |column| column.title.as_str());
    let small = egui::FontId::proportional(12.0);
    let place_text = format!("{} · {list}", project.name);
    let room = rect.width() * 0.4;
    let place_text = one_line(ui.painter(), &place_text, small, p.text_secondary, room);
    let end = rect.right() - if removable { 32.0 } else { 10.0 };
    let right = end - place_text.size().x;
    ui.painter().galley(
        pos2(right, y - place_text.size().y / 2.0),
        place_text,
        p.text_secondary,
    );
    let left = rect.left() + 28.0;
    let font = egui::FontId::proportional(13.5);
    let title = one_line(ui.painter(), &card.title, font, p.ink, right - left - 10.0);
    ui.painter()
        .galley(pos2(left, y - title.size().y / 2.0), title, p.ink);
    if removable
        && hovered
        && row_close(ui, rect, ("linked-card-remove", place, card_id), p)
            .on_hover_text(t().remove_link)
            .clicked()
    {
        answer.removed = true;
    } else {
        answer.opened = row.clicked();
    }
    answer
}

/// Whether the card has links worth a section of their own.
pub(crate) fn has_links(cx: &CardContext) -> bool {
    !cx.card.blocked_by.is_empty()
        || cx.card.parent.is_some()
        || !cx.board.parts_of(cx.card.id).is_empty()
}

pub(crate) fn links(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    cx: &CardContext,
    p: Palette,
    ops: &mut Vec<CardOp>,
) {
    heading(ui, t().links, p);
    ui.add_space(2.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    let find = |id: u64| Some((cx.board.find_card(id)?.0, id));
    let own = cx.card.id;
    let blockers: Vec<_> = cx
        .card
        .blocked_by
        .iter()
        .filter_map(|id| find(*id))
        .collect();
    if !blockers.is_empty() {
        overline(ui, t().waits_for, p);
        for link in blockers {
            let answer = card_row(ui, cx.board, link, "waits", true, p);
            if answer.opened {
                ops.push(CardOp::OpenCardIn(link.0, link.1));
            } else if answer.removed {
                ops.push(CardOp::RemoveBlocker(link.1));
            }
        }
        ui.add_space(6.0);
    }
    if let Some(link) = cx.card.parent.and_then(find) {
        overline(ui, t().part_of, p);
        let answer = card_row(ui, cx.board, link, "parent", true, p);
        if answer.opened {
            ops.push(CardOp::OpenCardIn(link.0, link.1));
        } else if answer.removed {
            ops.push(CardOp::SetParent(own, None));
        }
        ui.add_space(6.0);
    }
    let parts = cx.board.parts_of(own);
    if let Some((done, total)) = cx.board.parts_progress(own) {
        ui.horizontal(|ui| {
            overline(ui, t().parts, p);
            caption(ui, &format!("{done}/{total}"), p);
        });
        for link in parts {
            let answer = card_row(ui, cx.board, link, "part", true, p);
            if answer.opened {
                ops.push(CardOp::OpenCardIn(link.0, link.1));
            } else if answer.removed {
                ops.push(CardOp::SetParent(link.1, None));
            }
        }
        ui.add_space(4.0);
        let field = ui.add(
            TextEdit::singleline(&mut ed.links.new_part)
                .id_salt("new-part")
                .char_limit(MAX_TITLE)
                .hint_text(t().add_part_hint)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(8, 6)),
        );
        if field.lost_focus()
            && ui.input(|input| input.key_pressed(Key::Enter))
            && !ed.links.new_part.trim().is_empty()
        {
            ops.push(CardOp::NewPart(std::mem::take(&mut ed.links.new_part)));
            field.request_focus();
        }
    }
}

/// "1:05 / 2:00" with a button that starts or stops the timer.
pub(crate) fn time_chip(
    ui: &mut egui::Ui,
    ed: &mut CardEditor,
    cx: &CardContext,
    p: Palette,
    ops: &mut Vec<CardOp>,
) {
    let now = now_unix();
    let worked = cx.card.worked(now);
    let running = cx.card.timer_since.is_some();
    if worked == 0 && !running && ed.draft.estimate.is_none() {
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let (glyph, hint, color) = if running {
            (icons::CARD, t().stop_timer, p.danger)
        } else {
            (icons::PLAY, t().start_timer, p.text_secondary)
        };
        let button = Button::new(icon(glyph, 12.0, color))
            .frame_when_inactive(false)
            .corner_radius(6)
            .min_size(vec2(24.0, 24.0));
        if ui.add(button).on_hover_text(hint).clicked() {
            ops.push(if running {
                CardOp::StopTimer
            } else {
                CardOp::StartTimer
            });
        }
        let text = time_text(worked, ed.draft.estimate);
        let over = ed
            .draft
            .estimate
            .is_some_and(|minutes| worked > i64::from(minutes) * 60);
        let color = if over { p.danger } else { p.text_secondary };
        let button = Button::new(RichText::new(text).font(medium(12.5)).color(color))
            .fill(p.chip)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(0.0, 24.0));
        let response = ui.add(button);
        time_popup(&response, ed, cx, p, ops);
    });
    if running {
        // Counts on by itself, a minute at a time.
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(10));
    }
}

/// What was worked, and of how much.
pub(crate) fn time_text(worked: i64, estimate: Option<u32>) -> String {
    match estimate {
        Some(minutes) => format!("{} / {}", clock(worked), clock(i64::from(minutes) * 60)),
        None => clock(worked),
    }
}

/// How long to focus and to rest, and the button that starts it; while it
/// runs, what is left.
fn focus_part(ui: &mut egui::Ui, cx: &CardContext, p: Palette, ops: &mut Vec<CardOp>) {
    overline(ui, t().focus, p);
    if let Some(focus) = cx.focus.filter(|focus| focus.phase != Phase::Over) {
        let name = if focus.phase == Phase::Work {
            t().focus_work
        } else {
            t().focus_break
        };
        ui.horizontal(|ui| {
            let text = format!("{name} {}", focus.left(now_unix()));
            ui.label(RichText::new(text).font(medium(14.0)).color(p.ink));
            if quiet_button(ui, t().focus_stop, p.danger).clicked() {
                ops.push(CardOp::StopFocus);
            }
        });
        return;
    }
    let (mut work, mut rest) = cx.focus_minutes;
    if crate::focus::minutes_boxes(ui, &mut work, &mut rest, p) {
        ops.push(CardOp::FocusMinutes(work, rest));
    }
    ui.add_space(2.0);
    if outline_icon_button(ui, icons::TIMER, t().focus_start, p).clicked() {
        ops.push(CardOp::StartFocus);
    }
}

pub(crate) fn time_popup(
    response: &egui::Response,
    ed: &mut CardEditor,
    cx: &CardContext,
    p: Palette,
    ops: &mut Vec<CardOp>,
) {
    let popup = egui::Popup::from_toggle_button_response(response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .gap(4.0)
        .width(270.0);
    let shown = popup.show(|ui| {
        ui.set_width(270.0);
        let running = cx.card.timer_since.is_some();
        ui.horizontal(|ui| {
            heading(ui, t().time_worked, p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let total = clock(cx.card.worked(now_unix()));
                ui.label(RichText::new(total).font(medium(14.0)).color(p.ink));
            });
        });
        ui.add_space(4.0);
        let text = if running {
            t().stop_timer
        } else {
            t().start_timer
        };
        if accent_button(ui, text, p).clicked() {
            ops.push(if running {
                CardOp::StopTimer
            } else {
                CardOp::StartTimer
            });
        }
        ui.add_space(8.0);
        focus_part(ui, cx, p, ops);
        ui.add_space(8.0);
        overline(ui, t().estimate, p);
        let draft = ed.draft.estimate;
        let typed = ed.links.estimate.get_or_insert_with(|| {
            draft.map_or(String::new(), |minutes| clock(i64::from(minutes) * 60))
        });
        let field = ui.add(
            TextEdit::singleline(typed)
                .id_salt("estimate")
                .hint_text(t().estimate_hint)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(8, 6)),
        );
        if field.changed() {
            if typed.trim().is_empty() {
                ed.draft.estimate = None;
            } else if let Some(minutes) = parse_minutes(typed) {
                ed.draft.estimate = Some(minutes);
            }
        }
        ui.add_space(6.0);
        overline(ui, t().add_time, p);
        ui.horizontal(|ui| {
            let field = ui.add(
                TextEdit::singleline(&mut ed.links.minutes)
                    .id_salt("add-time")
                    .hint_text(t().estimate_hint)
                    .desired_width(150.0)
                    .margin(Margin::symmetric(8, 6)),
            );
            let minutes = parse_minutes(&ed.links.minutes);
            let enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let button = ui
                .add_enabled_ui(minutes.is_some(), |ui| quiet_button(ui, t().add, p.ink))
                .inner;
            if let Some(minutes) = minutes.filter(|_| enter || button.clicked()) {
                ops.push(CardOp::AddTime(minutes));
                ed.links.minutes.clear();
            }
        });
        if cx.card.time_log.is_empty() {
            return;
        }
        ui.separator();
        ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for entry in cx.card.time_log.iter().rev() {
                let size = vec2(ui.available_width(), 24.0);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let y = rect.center().y;
                let font = egui::FontId::proportional(12.5);
                let painter = ui.painter();
                painter.text(
                    pos2(rect.left() + 2.0, y),
                    egui::Align2::LEFT_CENTER,
                    moment(entry.at, cx.today),
                    font.clone(),
                    p.text_secondary,
                );
                painter.text(
                    pos2(rect.right() - 34.0, y),
                    egui::Align2::RIGHT_CENTER,
                    clock(entry.seconds.into()),
                    font,
                    p.ink,
                );
                if row_close(ui, rect, ("time-entry", entry.id), p)
                    .on_hover_text(t().remove_time)
                    .clicked()
                {
                    ops.push(CardOp::RemoveTime(entry.id));
                }
            }
        });
    });
    // Only the open popup's text is kept. There are two buttons for it, so
    // the one that is closed must not clear what the other shows.
    if shown.is_some() {
        ed.time_open = true;
    }
}
