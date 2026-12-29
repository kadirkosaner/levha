//! The frame shared by Settings and Project settings: sections on the left,
//! the chosen one on the right. It shrinks to fit a small window.

use eframe::egui::{
    self, Align, CornerRadius, Id, Layout, Rect, RichText, ScrollArea, Sense, Stroke, UiBuilder,
    pos2, vec2,
};

use crate::i18n::t;
use crate::icons;
use crate::theme::Palette;
use crate::widgets::{medium, modal_frame, one_line, quiet_icon, semibold};

const WIDTH: f32 = 860.0;
const HEIGHT: f32 = 580.0;

pub(crate) struct Section<S> {
    pub id: S,
    pub glyph: &'static str,
    pub title: String,
}

pub(crate) struct SectionedWindow<'a, S> {
    pub name: &'a str,
    pub sections: &'a [Section<S>],
    pub palette: Palette,
}

impl<S: Copy + PartialEq> SectionedWindow<'_, S> {
    /// Draws the window. `header` goes above the sections. Returns the
    /// modal's response and whether ✕ was clicked.
    pub(crate) fn show(
        &self,
        ctx: &egui::Context,
        section: &mut S,
        header: impl FnOnce(&mut egui::Ui),
        body: impl FnOnce(&mut egui::Ui, S),
    ) -> (egui::ModalResponse<()>, bool) {
        let p = self.palette;
        let id = Id::unique(("sectioned-window", self.name));
        let screen = ctx.content_rect();
        let width = WIDTH.min(screen.width() - 48.0);
        let height = HEIGHT.min(screen.height() - 48.0);
        let nav_width = if width < 760.0 { 176.0 } else { 212.0 };
        let mut close = false;
        let response = egui::Modal::new(id)
            .frame(modal_frame(p, 0))
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let nav_rect = Rect::from_min_size(rect.min, vec2(nav_width, height));
                let corners = CornerRadius {
                    nw: 12,
                    sw: 12,
                    ne: 0,
                    se: 0,
                };
                ui.painter().rect_filled(nav_rect, corners, p.sidebar);
                ui.painter().vline(
                    nav_rect.right(),
                    nav_rect.y_range(),
                    Stroke::new(1.0, p.line),
                );
                let mut nav = ui.new_child(
                    UiBuilder::new()
                        .max_rect(nav_rect.shrink2(vec2(10.0, 18.0)))
                        .layout(Layout::top_down(Align::Min)),
                );
                nav.spacing_mut().item_spacing.y = 2.0;
                nav.horizontal(|ui| {
                    ui.add_space(8.0);
                    header(ui);
                });
                nav.add_space(10.0);
                for item in self.sections {
                    if nav_item(&mut nav, item.glyph, &item.title, *section == item.id, p).clicked()
                    {
                        *section = item.id;
                    }
                }

                let content_rect = Rect::from_min_max(
                    pos2(nav_rect.right() + 26.0, rect.top() + 18.0),
                    pos2(rect.right() - 16.0, rect.bottom() - 12.0),
                );
                let mut content = ui.new_child(
                    UiBuilder::new()
                        .max_rect(content_rect)
                        .layout(Layout::top_down(Align::Min)),
                );
                let place = self.sections.iter().position(|item| item.id == *section);
                let title = place.map(|i| self.sections[i].title.as_str());
                content.horizontal(|ui| {
                    ui.label(
                        RichText::new(title.unwrap_or_default())
                            .font(semibold(18.0))
                            .color(p.ink),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if quiet_icon(ui, icons::CLOSE, p)
                            .on_hover_text(t().close_esc)
                            .clicked()
                        {
                            close = true;
                        }
                    });
                });
                content.add_space(10.0);
                // Each section starts at its top, every time it is opened.
                let shown = id.with("shown");
                let pass = ctx.cumulative_pass_nr();
                let last = ctx.data(|d| d.get_temp::<(u64, Option<usize>)>(shown));
                let fresh = last.is_none_or(|(at, was)| at + 2 < pass || was != place);
                ctx.data_mut(|d| d.insert_temp(shown, (pass, place)));
                let mut area = ScrollArea::vertical()
                    .id_salt(("section", place))
                    .auto_shrink([false, false]);
                if fresh {
                    area = area.vertical_scroll_offset(0.0);
                }
                let inside = content_rect.width() - 14.0;
                area.show(&mut content, |ui| {
                    ui.set_width(inside);
                    body(ui, *section);
                });
            });
        (response, close)
    }
}

fn nav_item(
    ui: &mut egui::Ui,
    glyph: &str,
    title: &str,
    selected: bool,
    p: Palette,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 6, p.sidebar_active);
        if !p.dark {
            let line = Stroke::new(1.0, p.line);
            painter.rect_stroke(rect, 6, line, egui::StrokeKind::Inside);
        }
    } else if response.hovered() {
        painter.rect_filled(rect, 6, p.hover);
    }
    let color = if selected { p.ink } else { p.text_secondary };
    let y = rect.center().y;
    painter.text(
        pos2(rect.left() + 18.0, y),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(15.0),
        color,
    );
    let font = if selected {
        medium(13.0)
    } else {
        egui::FontId::proportional(13.0)
    };
    let left = rect.left() + 34.0;
    let text = one_line(painter, title, font, color, rect.right() - left - 8.0);
    painter.galley(pos2(left, y - text.size().y / 2.0), text, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
