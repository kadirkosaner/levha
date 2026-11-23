//! Small drawing helpers shared by the board and the card window.

use chrono::{Datelike, Duration, Months, NaiveDate};
use eframe::egui::{
    self, Button, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Rect, RichText, Sense,
    Stroke, Vec2, vec2,
};

use crate::model::{BACKGROUND_COUNT, Card, DueState, Label, MONTHS, format_day};
use crate::theme::{BACKGROUNDS, Palette, label_color, text_on};

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

/// The two ends of a board background, or `None` for the theme's paper.
pub fn background(index: u8) -> Option<(Color32, Color32)> {
    if index == 0 || index >= BACKGROUND_COUNT {
        return None;
    }
    let (_, top, bottom) = BACKGROUNDS[index as usize];
    Some((top, bottom))
}

pub fn paint_gradient(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mid = mix(top, bottom);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), mid);
    mesh.colored_vertex(rect.left_bottom(), mid);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(mesh);
}

fn mix(a: Color32, b: Color32) -> Color32 {
    let avg = |x: u8, y: u8| ((x as u16 + y as u16) / 2) as u8;
    Color32::from_rgb(avg(a.r(), b.r()), avg(a.g(), b.g()), avg(a.b(), b.b()))
}

/// A small preview of a board background, used in the picker and the sidebar.
pub fn background_swatch(
    ui: &mut egui::Ui,
    index: u8,
    palette: Palette,
    size: Vec2,
    selected: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    match background(index) {
        Some((top, bottom)) => paint_gradient(painter, rect, top, bottom),
        None => {
            painter.rect_filled(rect, 3.0, palette.paper);
            painter.rect_stroke(
                rect,
                3.0,
                Stroke::new(1.0, palette.line),
                egui::StrokeKind::Inside,
            );
        }
    }
    if selected || response.hovered() {
        let width = if selected { 2.0 } else { 1.0 };
        painter.rect_stroke(
            rect.expand(2.0),
            4.0,
            Stroke::new(width, palette.accent),
            egui::StrokeKind::Outside,
        );
    }
    let name = BACKGROUNDS[(index as usize).min(BACKGROUNDS.len() - 1)].0;
    response.on_hover_text(name)
}

/// A colored label chip. `width` stretches it, as in the label picker.
pub fn label_pill(
    ui: &mut egui::Ui,
    label: &Label,
    small: bool,
    width: Option<f32>,
    sense: Sense,
) -> egui::Response {
    let fill = label_color(label.color);
    let ink = text_on(fill);
    let (font, height, pad, min_width) = if small {
        (semibold(11.0), 18.0, 8.0, 40.0)
    } else {
        (semibold(13.0), 30.0, 12.0, 48.0)
    };
    let galley = ui.painter().layout_no_wrap(label.name.clone(), font, ink);
    let width = width.unwrap_or((galley.size().x + pad * 2.0).max(min_width));
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
    let fill = if response.hovered() && sense.senses_click() {
        fill.gamma_multiply(0.85)
    } else {
        fill
    };
    ui.painter().rect_filled(rect, 4.0, fill);
    let pos = rect.left_center() + vec2(pad, -galley.size().y / 2.0);
    ui.painter()
        .with_clip_rect(rect.shrink(2.0))
        .galley(pos, galley, ink);
    response
}

pub fn due_colors(state: DueState, palette: Palette) -> (Color32, Color32) {
    match state {
        DueState::Done => (label_color(0), Color32::WHITE),
        DueState::Overdue => (label_color(3), Color32::WHITE),
        DueState::Soon => (label_color(1), text_on(label_color(1))),
        DueState::Later => (Color32::TRANSPARENT, palette.muted),
    }
}

pub fn due_word(state: DueState) -> &'static str {
    match state {
        DueState::Done => "Tamamlandı",
        DueState::Overdue => "Gecikti",
        DueState::Soon => "Yaklaşıyor",
        DueState::Later => "",
    }
}

fn badge(ui: &mut egui::Ui, text: &str, fill: Color32, color: Color32) -> egui::Response {
    Frame::new()
        .fill(fill)
        .corner_radius(4)
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).color(color));
        })
        .response
}

/// The little row under a card title: due date, description and checklist.
pub fn card_badges(ui: &mut egui::Ui, card: &Card, today: NaiveDate, palette: Palette) {
    if let (Some(due), Some(state)) = (card.due, card.due_state(today)) {
        let (fill, color) = due_colors(state, palette);
        let text = format!("🕒 {}", format_day(due, today));
        let word = due_word(state);
        let response = badge(ui, &text, fill, color);
        if !word.is_empty() {
            response.on_hover_text(word);
        }
    }
    if !card.note.trim().is_empty() {
        ui.label(RichText::new("☰").size(12.0).color(palette.muted))
            .on_hover_text("Bu kartın açıklaması var");
    }
    if let Some((done, total)) = card.progress() {
        let (fill, color) = if done == total {
            (label_color(0), Color32::WHITE)
        } else {
            (Color32::TRANSPARENT, palette.muted)
        };
        badge(ui, &format!("☑ {done}/{total}"), fill, color);
    }
}

pub fn has_badges(card: &Card) -> bool {
    card.due.is_some() || !card.note.trim().is_empty() || !card.checklist.is_empty()
}

/// A month grid. Returns the day that was clicked.
pub fn calendar(
    ui: &mut egui::Ui,
    month: &mut NaiveDate,
    selected: Option<NaiveDate>,
    today: NaiveDate,
    palette: Palette,
) -> Option<NaiveDate> {
    let first = month.with_day(1).unwrap_or(*month);
    let mut picked = None;
    ui.horizontal(|ui| {
        if ui.small_button("‹").on_hover_text("Önceki ay").clicked() {
            *month = first.checked_sub_months(Months::new(1)).unwrap_or(first);
        }
        let title = format!("{} {}", MONTHS[first.month0() as usize], first.year());
        ui.add_sized(
            vec2(170.0, 20.0),
            egui::Label::new(RichText::new(title).font(semibold(14.0)).color(palette.ink)),
        );
        if ui.small_button("›").on_hover_text("Sonraki ay").clicked() {
            *month = first.checked_add_months(Months::new(1)).unwrap_or(first);
        }
    });
    let start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
    egui::Grid::new("calendar")
        .spacing(vec2(2.0, 2.0))
        .show(ui, |ui| {
            for name in ["Pt", "Sa", "Ça", "Pe", "Cu", "Ct", "Pz"] {
                ui.add_sized(
                    vec2(30.0, 18.0),
                    egui::Label::new(RichText::new(name).size(11.0).color(palette.muted)),
                );
            }
            ui.end_row();
            for week in 0..6 {
                for weekday in 0..7 {
                    let day = start + Duration::days(week * 7 + weekday);
                    let chosen = selected == Some(day);
                    let color = if chosen {
                        Color32::WHITE
                    } else if day.month() == first.month() {
                        palette.ink
                    } else {
                        palette.muted.gamma_multiply(0.5)
                    };
                    let stroke = if day == today && !chosen {
                        Stroke::new(1.0, palette.accent)
                    } else {
                        Stroke::NONE
                    };
                    let button = Button::new(RichText::new(day.day().to_string()).color(color))
                        .fill(if chosen {
                            palette.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(stroke)
                        .corner_radius(4)
                        .min_size(vec2(30.0, 26.0));
                    if ui.add(button).clicked() {
                        picked = Some(day);
                    }
                }
                ui.end_row();
            }
        });
    picked
}

pub fn heading(ui: &mut egui::Ui, text: &str, palette: Palette) {
    ui.label(RichText::new(text).font(semibold(15.0)).color(palette.ink));
}

pub fn caption(ui: &mut egui::Ui, text: &str, palette: Palette) {
    ui.label(RichText::new(text).size(12.0).color(palette.muted));
}

/// A full-width, left-aligned button for the card window's side column.
pub fn side_button(ui: &mut egui::Ui, text: &str, palette: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(palette.ink))
            .fill(palette.column)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(ui.available_width(), 32.0)),
    )
}

pub fn accent_button(ui: &mut egui::Ui, text: &str, palette: Palette) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE))
            .fill(palette.accent)
            .corner_radius(6)
            .min_size(vec2(0.0, 30.0)),
    )
}

pub fn clay_button(ui: &mut egui::Ui, text: &str, accent: Color32) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE))
            .fill(accent)
            .min_size(vec2(ui.available_width().max(140.0), 34.0))
            .corner_radius(8),
    )
}

pub fn quiet_button(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(color))
            .frame(false)
            .min_size(vec2(0.0, 28.0)),
    )
}

pub fn overflow_menu(
    ui: &mut egui::Ui,
    color: Color32,
    ink: Color32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let button = Button::new(RichText::new("...").color(color).size(16.0))
        .frame(false)
        .min_size(vec2(28.0, 24.0));
    egui::menu::MenuButton::from_button(button).ui(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(ink);
        add_contents(ui);
    });
}

pub fn modal_frame(palette: Palette, fill: Color32, margin: i8) -> Frame {
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, palette.line))
        .corner_radius(12)
        .inner_margin(Margin::same(margin))
}

pub fn top_rounded(radius: u8) -> CornerRadius {
    CornerRadius {
        nw: radius,
        ne: radius,
        sw: 0,
        se: 0,
    }
}

pub fn brand(ui: &mut egui::Ui, palette: Palette) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
        let painter = ui.painter().clone();
        painter.rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(40));
        let bars = [
            (6.0, 20.0, Color32::from_rgb(224, 138, 82)),
            (15.0, 14.0, Color32::from_rgb(226, 181, 106)),
            (24.0, 9.0, Color32::from_rgb(143, 175, 134)),
        ];
        for (x, h, color) in bars {
            let bar = Rect::from_min_size(rect.min + vec2(x, 8.0), vec2(5.0, h));
            painter.rect_filled(bar, 2.0, color);
        }
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Levha")
                    .font(semibold(22.0))
                    .color(palette.sidebar_text),
            );
            ui.label(
                RichText::new("Proje tahtası")
                    .size(12.0)
                    .color(palette.sidebar_text.gamma_multiply(0.7)),
            );
        });
    });
}
