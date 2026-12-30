//! Small drawing helpers shared by the board and the card window.

use chrono::{Datelike, Duration, Months, NaiveDate};
use eframe::egui::{
    self, Button, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Rect, RichText, Sense,
    Stroke, Vec2, pos2, vec2,
};

use crate::i18n::t;
use crate::icons::{self, icon};
use crate::model::{Card, DueState, Label};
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
    // Never wider than the space there is.
    let room = width.unwrap_or(ui.max_rect().width()) - pad_left * 2.0 - dot * 2.0 - gap;
    let galley = one_line(ui.painter(), &label.name, font, ink, room.max(24.0));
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
        icons::CHECK
    } else {
        icons::CLOCK
    }
}

/// A small icon and text, on a tinted ground when `fill` isn't transparent.
pub fn badge(
    ui: &mut egui::Ui,
    glyph: &str,
    text: RichText,
    color: Color32,
    fill: Color32,
) -> egui::Response {
    // Measured first and painted in one piece, so a wrapping row knows its
    // width and can move it to the next line.
    let pad = if fill == Color32::TRANSPARENT {
        0.0
    } else {
        6.0
    };
    let mark = ui
        .painter()
        .layout_no_wrap(glyph.to_owned(), icons::font(12.0), color);
    let words = egui::WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    let width = pad * 2.0 + mark.size().x + 4.0 + words.size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 4, fill);
    let left = rect.left() + pad;
    let gap = mark.size().x + 4.0;
    painter.galley(
        pos2(left, rect.center().y - mark.size().y / 2.0),
        mark,
        color,
    );
    painter.galley(
        pos2(left + gap, rect.center().y - words.size().y / 2.0),
        words,
        color,
    );
    response
}

/// What the board knows about a card beyond the card itself.
#[derive(Default)]
pub struct Around {
    /// Titles of the unfinished cards it waits for.
    pub waiting: Vec<String>,
    /// Its parts, done and in all.
    pub parts: Option<(usize, usize)>,
}

/// The line under a card title: priority, what it waits for, due date,
/// description, checklist and so on.
pub fn card_badges(ui: &mut egui::Ui, card: &Card, around: &Around, today: NaiveDate, p: Palette) {
    if card.priority > 0 {
        let color = crate::card_links::priority_color(card.priority, p);
        let name = t().priority_names[usize::from(card.priority)];
        ui.label(icon(icons::FLAG, 13.0, color))
            .on_hover_text(format!("{}: {name}", t().priority));
    }
    if !around.waiting.is_empty() {
        ui.label(icon(icons::LOCK, 13.0, p.warning))
            .on_hover_text(crate::i18n::fill(
                t().waiting_hint,
                &[&around.waiting.join(", ")],
            ));
    }
    if card.due.is_none() && card.due_done {
        badge(
            ui,
            icons::CHECK,
            RichText::new(t().completed).size(12.0).color(p.success),
            p.success,
            Color32::TRANSPARENT,
        );
    }
    if let (Some(_), Some(state)) = (card.due, card.due_state(today)) {
        let (fill, color) = due_colors(state, p);
        let mut text = RichText::new(crate::model::schedule_text(card, today, false))
            .size(12.0)
            .color(color);
        if state == DueState::Overdue {
            text = text.font(semibold(12.0));
        }
        let response = badge(ui, due_icon(state), text, color, fill);
        let word = due_word(state);
        if !word.is_empty() {
            response.on_hover_text(word);
        }
    }
    if card.remind.is_some() && !card.due_done {
        ui.label(icon(icons::BELL, 13.0, p.text_tertiary))
            .on_hover_text(t().reminder);
    }
    if let Some(text) = crate::model::repeat_text(card) {
        ui.label(icon(icons::REPEAT, 13.0, p.text_tertiary))
            .on_hover_text(text);
    }
    if !card.note.trim().is_empty() {
        ui.label(icon(icons::DESCRIPTION, 13.0, p.text_tertiary))
            .on_hover_text(t().has_description);
    }
    if let Some((done, total)) = around.parts {
        let color = if done == total {
            p.success
        } else {
            p.text_secondary
        };
        let text = RichText::new(format!("{done}/{total}"))
            .size(12.0)
            .color(color);
        badge(ui, icons::PARTS, text, color, Color32::TRANSPARENT)
            .on_hover_text(crate::i18n::fill(t().parts_count, &[&done, &total]));
    }
    let worked = card.worked(crate::store::now_unix());
    if worked >= 60 || card.timer_since.is_some() || card.estimate.is_some() {
        let color = if card.timer_since.is_some() {
            p.danger
        } else {
            p.text_secondary
        };
        let text = RichText::new(crate::card_links::time_text(worked, card.estimate))
            .size(12.0)
            .color(color);
        badge(ui, icons::TIMER, text, color, Color32::TRANSPARENT);
    }
    if let Some((done, total)) = card.progress() {
        let color = if done == total {
            p.success
        } else {
            p.text_secondary
        };
        badge(
            ui,
            icons::CHECKLIST,
            RichText::new(format!("{done}/{total}"))
                .size(12.0)
                .color(color),
            color,
            Color32::TRANSPARENT,
        );
    }
    for (glyph, count, hint) in [
        (
            icons::PAPERCLIP,
            card.attachments.len(),
            t().attachments_count,
        ),
        (icons::COMMENT, card.comments.len(), t().comments_count),
    ] {
        if count > 0 {
            badge(
                ui,
                glyph,
                RichText::new(count.to_string())
                    .size(12.0)
                    .color(p.text_secondary),
                p.text_secondary,
                Color32::TRANSPARENT,
            )
            .on_hover_text(crate::i18n::fill(hint, &[&count]));
        }
    }
}

pub fn has_badges(card: &Card, around: &Around) -> bool {
    card.due.is_some()
        || card.due_done
        || card.priority > 0
        || !around.waiting.is_empty()
        || around.parts.is_some()
        || !card.time_log.is_empty()
        || card.timer_since.is_some()
        || card.estimate.is_some()
        || !card.note.trim().is_empty()
        || !card.checklist.is_empty()
        || !card.attachments.is_empty()
        || !card.comments.is_empty()
}

/// A loadable address for an image file, for `egui::Image`.
pub fn file_uri(path: &std::path::Path) -> String {
    format!("file://{}", path.display())
}

/// Fills `rect` with an image, cropped from the middle so it keeps its shape.
/// Shows a quiet placeholder while it loads or when it can't be read.
pub fn image_cover(
    ui: &egui::Ui,
    rect: egui::Rect,
    uri: &str,
    corners: egui::CornerRadius,
    p: Palette,
) {
    let image = egui::Image::new(uri.to_owned());
    // Sending the graphics card a picture larger than it takes would end the
    // program, so such a one keeps the placeholder.
    let most = ui.ctx().input(|input| input.max_texture_side);
    let fits = matches!(
        ui.ctx().try_load_image(uri, egui::SizeHint::default()),
        Ok(egui::load::ImagePoll::Ready { image }) if image.width().max(image.height()) <= most
    );
    let size = match fits.then(|| image.load_for_size(ui.ctx(), rect.size())) {
        Some(Ok(egui::load::TexturePoll::Ready { texture })) => Some(texture.size),
        _ => None,
    };
    let Some(size) = size.filter(|size| size.x > 0.0 && size.y > 0.0) else {
        ui.painter().rect_filled(rect, corners, p.chip);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icons::IMAGE,
            icons::font(18.0),
            p.text_tertiary,
        );
        return;
    };
    let (image_aspect, rect_aspect) = (size.x / size.y, rect.width() / rect.height());
    let uv = if image_aspect > rect_aspect {
        let width = rect_aspect / image_aspect;
        egui::Rect::from_min_max(
            pos2((1.0 - width) / 2.0, 0.0),
            pos2((1.0 + width) / 2.0, 1.0),
        )
    } else {
        let height = image_aspect / rect_aspect;
        egui::Rect::from_min_max(
            pos2(0.0, (1.0 - height) / 2.0),
            pos2(1.0, (1.0 + height) / 2.0),
        )
    };
    image.uv(uv).corner_radius(corners).paint_at(ui, rect);
}

/// "840 KB", "2.4 MB".
pub fn file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let bytes = bytes as f64;
    if bytes < KB * KB {
        format!("{} KB", (bytes / KB).ceil().max(1.0) as u64)
    } else {
        format!("{:.1} MB", bytes / KB / KB)
    }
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
        if quiet_icon(ui, icons::CHEVRON_LEFT, p)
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
        if quiet_icon(ui, icons::CHEVRON_RIGHT, p)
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

/// Small uppercase field label, e.g. "LABELS".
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

/// An outlined button with an icon in front of its text.
pub fn outline_icon_button(
    ui: &mut egui::Ui,
    glyph: &str,
    text: &str,
    p: Palette,
) -> egui::Response {
    ui.add(
        Button::new((
            icon(glyph, 14.0, p.text_secondary),
            RichText::new(text).color(p.ink),
        ))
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
pub fn quiet_icon(ui: &mut egui::Ui, glyph: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(icon(glyph, 16.0, p.text_secondary))
            .frame_when_inactive(false)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(26.0, 26.0)),
    )
}

/// A small frameless icon button, for inside a text box or a row.
pub fn small_icon(ui: &mut egui::Ui, glyph: &str, p: Palette) -> egui::Response {
    ui.add(
        Button::new(icon(glyph, 13.0, p.text_secondary))
            .frame_when_inactive(false)
            .stroke(Stroke::NONE)
            .corner_radius(4)
            .min_size(vec2(22.0, 22.0)),
    )
}

/// One line of text, ended with "…" where it runs out of room.
pub fn one_line(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    painter.layout_job(job)
}

/// The ⋯ button and its menu. Returns whether the menu is open.
pub fn overflow_menu(
    ui: &mut egui::Ui,
    p: Palette,
    tooltip: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> bool {
    let button = Button::new("")
        .frame_when_inactive(false)
        .stroke(Stroke::NONE)
        .corner_radius(6)
        .min_size(vec2(26.0, 24.0));
    let (response, inner) = egui::menu::MenuButton::from_button(button).ui(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(p.ink);
        ui.set_min_width(180.0);
        add_contents(ui);
    });
    more_dots(ui.painter(), response.rect.center(), p.text_secondary);
    let open = inner.is_some();
    if !open {
        response.on_hover_text(tooltip);
    }
    open
}

/// Three dots for a "more" button. Drawn rather than taken from the icon
/// font, whose ellipsis turns into faint specks at this size.
pub fn more_dots(painter: &egui::Painter, center: egui::Pos2, color: Color32) {
    for dx in [-5.0, 0.0, 5.0] {
        painter.circle_filled(center + vec2(dx, 0.0), 1.6, color);
    }
}

/// A project's color as a small rounded square, centred on the text line.
pub fn project_swatch(ui: &mut egui::Ui, color: Color32, size: f32, row_height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size + 4.0, row_height), Sense::hover());
    ui.painter().rect_filled(
        egui::Rect::from_center_size(rect.center(), vec2(size, size)),
        (size / 4.0) as u8,
        color,
    );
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

/// An on/off switch, as in system settings. Returns the response; the value
/// flips on click.
pub fn toggle(ui: &mut egui::Ui, on: &mut bool, p: Palette) -> egui::Response {
    let size = vec2(34.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(response.id, *on, 0.12);
    let track = mix(p.line_strong, p.accent, t);
    let painter = ui.painter();
    painter.rect_filled(rect, 10.0, track);
    let knob_x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    let knob = match (*on, p.dark) {
        (true, _) => p.on_accent,
        (false, true) => p.text_secondary,
        (false, false) => p.raised,
    };
    painter.circle_filled(pos2(knob_x, rect.center().y), 7.0, knob);
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            12.0,
            Stroke::new(1.5, p.focus),
            egui::StrokeKind::Outside,
        );
    }
    response
}

/// A row of joined buttons, one of them chosen. Returns true when it changes.
pub fn segmented(ui: &mut egui::Ui, options: &[&str], selected: &mut u8, p: Palette) -> bool {
    let mut changed = false;
    Frame::new()
        .fill(p.chip)
        .corner_radius(8)
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                // In a right-aligned row the first button added sits rightmost,
                // so add them backwards to keep the reading order.
                let backwards = ui.layout().main_dir() == egui::Direction::RightToLeft;
                let mut order: Vec<usize> = (0..options.len()).collect();
                if backwards {
                    order.reverse();
                }
                for index in order {
                    let option = &options[index];
                    let chosen = *selected as usize == index;
                    let button = Button::new(RichText::new(*option).size(12.5).color(if chosen {
                        p.ink
                    } else {
                        p.text_secondary
                    }))
                    .fill(if chosen {
                        p.raised
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(if chosen {
                        Stroke::new(1.0, p.line)
                    } else {
                        Stroke::NONE
                    })
                    .corner_radius(6)
                    .min_size(vec2(64.0, 26.0));
                    if ui.add(button).clicked() && !chosen {
                        *selected = index as u8;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// One line in the settings window: name and explanation on the left, the
/// control on the right, a hairline below.
pub fn setting_row(
    ui: &mut egui::Ui,
    p: Palette,
    title: &str,
    description: &str,
    control: impl FnOnce(&mut egui::Ui),
) {
    let width = ui.available_width();
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.set_min_height(40.0);
        let text_width = (width - 230.0).max(200.0);
        let text = ui.allocate_ui_with_layout(
            vec2(text_width, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_max_width(text_width);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(title).font(medium(13.5)).color(p.ink));
                if !description.is_empty() {
                    ui.label(
                        RichText::new(description)
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                }
            },
        );
        // As tall as the text beside it, so the control lines up with the
        // title and doesn't stretch the row.
        let height = text.response.rect.height().max(28.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), height),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.set_max_height(height);
                control(ui);
            },
        );
    });
    let y = ui.cursor().top() + 4.0;
    ui.painter().hline(
        ui.max_rect().left()..=ui.max_rect().left() + width,
        y,
        Stroke::new(1.0, p.line),
    );
    ui.add_space(9.0);
}

/// Like `Ui::dnd_drag_source`, but a press alone doesn't lift the card:
/// it starts moving only once the pointer has really moved (or is held), and
/// then stays where it was grabbed instead of jumping to its centre. The
/// response also reports right-clicks.
pub fn drag_source<Payload, R>(
    ui: &mut egui::Ui,
    id: egui::Id,
    payload: Payload,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R>
where
    Payload: std::any::Any + Send + Sync,
{
    let ctx = ui.ctx().clone();
    let dragging =
        ctx.is_being_dragged(id) && ctx.input(|input| input.pointer.is_decidedly_dragging());
    if dragging {
        egui::DragAndDrop::set_payload(&ctx, payload);
        let layer_id = egui::LayerId::new(egui::Order::Tooltip, id);
        let inner = ui.scope_builder(egui::UiBuilder::new().layer_id(layer_id), add_contents);
        if let (Some(origin), Some(pointer)) = (
            ctx.input(|input| input.pointer.press_origin()),
            ctx.pointer_interact_pos(),
        ) {
            ctx.transform_layer_shapes(
                layer_id,
                egui::emath::TSTransform::from_translation(pointer - origin),
            );
        }
        inner
    } else {
        let egui::InnerResponse { inner, response } = ui.scope(add_contents);
        let drag = ui
            .interact(response.rect, id, egui::Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::Grab);
        egui::InnerResponse::new(inner, drag | response)
    }
}
