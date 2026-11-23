//! Small drawing helpers shared by the board and the card window.

use chrono::{Datelike, Duration, Months, NaiveDate};
use eframe::egui::{
    self, Button, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Rect, RichText, Sense,
    Stroke, Vec2, pos2, vec2,
};

use crate::i18n::t;
use crate::model::{Card, DueState, Label, format_day};
use crate::theme::{Palette, label_color, mix};

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

/// A small preview of a board ground, used in the picker.
pub fn ground_swatch(
    ui: &mut egui::Ui,
    index: u8,
    p: Palette,
    size: Vec2,
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, 6.0, p.background(index));
    let stroke = if response.hovered() {
        p.line_strong
    } else {
        p.line
    };
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, stroke),
        egui::StrokeKind::Inside,
    );
    if selected {
        painter.rect_stroke(
            rect.expand(3.0),
            8.0,
            Stroke::new(1.5, p.ink),
            egui::StrokeKind::Inside,
        );
    }
    let names = t().ground_names;
    let name = names[(index as usize).min(names.len() - 1)];
    response.on_hover_text(name)
}

/// A label: neutral chip, small colored dot, name in the secondary text color.
/// `large` is the card-window size; `width` stretches it, as in the label picker.
pub fn label_chip(
    ui: &mut egui::Ui,
    label: &Label,
    p: Palette,
    large: bool,
    width: Option<f32>,
    sense: Sense,
) -> egui::Response {
    let (font, height, dot, ink) = if large {
        (medium(13.0), 28.0, 4.0, p.ink)
    } else {
        (medium(11.0), 20.0, 3.0, p.text_secondary)
    };
    let pad_left = if large { 10.0 } else { 7.0 };
    let gap = if large { 7.0 } else { 5.0 };
    let galley = ui.painter().layout_no_wrap(label.name.clone(), font, ink);
    let text_width = if label.name.is_empty() {
        0.0
    } else {
        gap + galley.size().x
    };
    let natural = pad_left + dot * 2.0 + text_width + pad_left;
    let width = width.unwrap_or(natural);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
    let fill = if response.hovered() && sense.senses_click() {
        mix(p.chip, p.ink, 0.08)
    } else {
        p.chip
    };
    let painter = ui.painter();
    painter.rect_filled(rect, height / 2.0, fill);
    let center = pos2(rect.left() + pad_left + dot, rect.center().y);
    painter.circle_filled(center, dot, label_color(label.color));
    let text_pos = pos2(
        center.x + dot + gap,
        rect.center().y - galley.size().y / 2.0,
    );
    painter
        .with_clip_rect(rect.shrink(2.0))
        .galley(text_pos, galley, ink);
    response
}

/// Fill and text color for a due date. Only late and close dates get a ground;
/// done is a green check, a far date is plain secondary text.
pub fn due_colors(state: DueState, p: Palette) -> (Color32, Color32) {
    match state {
        DueState::Overdue => (p.danger_bg, p.danger),
        DueState::Soon => (p.warning_bg, p.warning),
        DueState::Done => (Color32::TRANSPARENT, p.success),
        DueState::Later => (Color32::TRANSPARENT, p.text_secondary),
    }
}

pub fn due_word(state: DueState) -> &'static str {
    match state {
        DueState::Done => t().due_done,
        DueState::Overdue => t().due_overdue,
        DueState::Soon => t().due_soon,
        DueState::Later => "",
    }
}

pub fn due_icon(state: DueState) -> &'static str {
    if state == DueState::Done {
        "✔"
    } else {
        "🕒"
    }
}

fn badge(ui: &mut egui::Ui, text: RichText, fill: Color32) -> egui::Response {
    let margin = if fill == Color32::TRANSPARENT { 0 } else { 6 };
    Frame::new()
        .fill(fill)
        .corner_radius(4)
        .inner_margin(Margin::symmetric(margin, 1))
        .show(ui, |ui| {
            ui.label(text);
        })
        .response
}

/// The line under a card title: due date, description and checklist.
pub fn card_badges(ui: &mut egui::Ui, card: &Card, today: NaiveDate, p: Palette) {
    if let (Some(due), Some(state)) = (card.due, card.due_state(today)) {
        let (fill, color) = due_colors(state, p);
        let mut text = RichText::new(format!("{} {}", due_icon(state), format_day(due, today)))
            .size(12.0)
            .color(color);
        if state == DueState::Overdue {
            text = text.font(semibold(12.0));
        }
        let response = badge(ui, text, fill);
        let word = due_word(state);
        if !word.is_empty() {
            response.on_hover_text(word);
        }
    }
    if !card.note.trim().is_empty() {
        ui.label(RichText::new("☰").size(12.0).color(p.text_tertiary))
            .on_hover_text(t().has_description);
    }
    if let Some((done, total)) = card.progress() {
        let color = if done == total {
            p.success
        } else {
            p.text_secondary
        };
        badge(
            ui,
            RichText::new(format!("☑ {done}/{total}"))
                .size(12.0)
                .color(color),
            Color32::TRANSPARENT,
        );
    }
}

pub fn has_badges(card: &Card) -> bool {
    card.due.is_some() || !card.note.trim().is_empty() || !card.checklist.is_empty()
}

/// A rounded count, as in list headers.
pub fn count_pill(ui: &mut egui::Ui, text: &str, color: Color32, fill: Color32) {
    // Painted by hand at a fixed size, so a tall row never stretches it.
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), semibold(11.0), color);
    let size = vec2((galley.size().x + 14.0).max(20.0), 18.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 9.0, fill);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
}

/// A month grid. Returns the day that was clicked.
pub fn calendar(
    ui: &mut egui::Ui,
    month: &mut NaiveDate,
    selected: Option<NaiveDate>,
    today: NaiveDate,
    p: Palette,
) -> Option<NaiveDate> {
    let first = month.with_day(1).unwrap_or(*month);
    let mut picked = None;
    ui.horizontal(|ui| {
        if quiet_icon(ui, "‹", p)
            .on_hover_text(t().prev_month)
            .clicked()
        {
            *month = first.checked_sub_months(Months::new(1)).unwrap_or(first);
        }
        let title = format!("{} {}", t().months[first.month0() as usize], first.year());
        ui.add_sized(
            vec2(176.0, 24.0),
            egui::Label::new(RichText::new(title).font(semibold(14.0)).color(p.ink)),
        );
        if quiet_icon(ui, "›", p)
            .on_hover_text(t().next_month)
            .clicked()
        {
            *month = first.checked_add_months(Months::new(1)).unwrap_or(first);
        }
    });
    let start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
    egui::Grid::new("calendar")
        .spacing(vec2(4.0, 4.0))
        .show(ui, |ui| {
            for name in t().weekdays {
                ui.add_sized(
                    vec2(30.0, 16.0),
                    egui::Label::new(RichText::new(name).size(11.0).color(p.text_secondary)),
                );
            }
            ui.end_row();
            for week in 0..6 {
                for weekday in 0..7 {
                    let day = start + Duration::days(week * 7 + weekday);
                    let chosen = selected == Some(day);
                    let color = if chosen {
                        p.on_accent
                    } else if day.month() == first.month() {
                        p.ink
                    } else {
                        p.text_tertiary
                    };
                    let mut text = RichText::new(day.day().to_string()).color(color);
                    if day == today || chosen {
                        text = text.font(semibold(13.0));
                    }
                    let stroke = if day == today && !chosen {
                        Stroke::new(1.0, p.line_strong)
                    } else {
                        Stroke::NONE
                    };
                    let button = Button::new(text)
                        .fill(if chosen {
                            p.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(stroke)
                        .corner_radius(6)
                        .min_size(vec2(30.0, 28.0));
                    if ui.add(button).clicked() {
                        picked = Some(day);
                    }
                }
                ui.end_row();
            }
        });
    picked
}

pub fn heading(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(RichText::new(text).font(semibold(15.0)).color(p.ink));
}

/// Small uppercase field label, e.g. "ETİKETLER".
pub fn overline(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(
        RichText::new(crate::i18n::upper(text))
            .font(semibold(11.0))
            .extra_letter_spacing(0.4)
            .color(p.text_secondary),
    );
}

pub fn caption(ui: &mut egui::Ui, text: &str, p: Palette) {
    ui.label(RichText::new(text).size(12.0).color(p.text_secondary));
}

/// A full-width, left-aligned button for the card window's side column.
pub fn side_button(ui: &mut egui::Ui, text: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(p.ink))
            .fill(p.chip)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(ui.available_width(), 32.0)),
    )
}

pub fn danger_side_button(ui: &mut egui::Ui, text: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(p.danger))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(ui.available_width(), 32.0)),
    )
}

/// The one strong button in a view. Ink on the board: black on light themes, white on dark.
pub fn accent_button(ui: &mut egui::Ui, text: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).font(medium(13.0)).color(p.on_accent))
            .fill(p.accent)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(0.0, 30.0)),
    )
}

pub fn danger_button(ui: &mut egui::Ui, text: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).font(medium(13.0)).color(Color32::WHITE))
            .fill(if p.dark {
                mix(p.danger, Color32::BLACK, 0.35)
            } else {
                p.danger
            })
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(0.0, 30.0)),
    )
}

/// A plain outlined button, for header actions.
pub fn outline_button(ui: &mut egui::Ui, text: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(p.ink))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(6)
            .min_size(vec2(32.0, 30.0)),
    )
}

pub fn quiet_button(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(color))
            .frame(false)
            .min_size(vec2(0.0, 28.0)),
    )
}

/// A square, frameless icon button that shows a soft ground on hover.
pub fn quiet_icon(ui: &mut egui::Ui, icon: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(icon).size(15.0).color(p.text_secondary))
            .frame_when_inactive(false)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(26.0, 26.0)),
    )
}

pub fn overflow_menu(ui: &mut egui::Ui, p: Palette, add_contents: impl FnOnce(&mut egui::Ui)) {
    let button = Button::new(RichText::new("···").size(15.0).color(p.text_secondary))
        .frame_when_inactive(false)
        .stroke(Stroke::NONE)
        .corner_radius(6)
        .min_size(vec2(26.0, 24.0));
    egui::menu::MenuButton::from_button(button).ui(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(p.ink);
        ui.set_min_width(180.0);
        add_contents(ui);
    });
}

/// A menu row in the danger color.
pub fn danger_menu_item(ui: &mut egui::Ui, text: &str, p: Palette) -> egui::Response {
    // Same padding as the menu's other rows, so the text lines up.
    ui.button(RichText::new(text).color(p.danger))
}

pub fn modal_frame(p: Palette, margin: i8) -> Frame {
    Frame::new()
        .fill(p.raised)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(12)
        .inner_margin(Margin::same(margin))
        .shadow(egui::Shadow {
            offset: [0, 16],
            blur: 48,
            spread: 0,
            color: Color32::from_black_alpha(if p.dark { 150 } else { 40 }),
        })
}

pub fn top_rounded(radius: u8) -> CornerRadius {
    CornerRadius {
        nw: radius,
        ne: radius,
        sw: 0,
        se: 0,
    }
}

/// The mark: three bars in the board color on an ink square, then the name.
pub fn brand(ui: &mut egui::Ui, p: Palette) {
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        let (rect, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(6), p.ink);
        for (x, h, alpha) in [(5.0, 14.0, 1.0), (10.5, 10.0, 0.7), (16.0, 6.0, 0.45)] {
            let bar =
                Rect::from_min_size(pos2(rect.left() + x, rect.bottom() - 5.0 - h), vec2(3.0, h));
            painter.rect_filled(bar, 1.0, p.board.gamma_multiply(alpha));
        }
        ui.add_space(4.0);
        ui.label(RichText::new("Levha").font(semibold(16.0)).color(p.ink));
    });
}
