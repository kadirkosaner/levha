//! The small window: My day or one short list in a window of its own that
//! stays on top of the others, even while Levha itself is in the tray.

use eframe::egui::{
    self, Align, Button, Frame, Id, Key, Layout, Margin, Pos2, RichText, ScrollArea, Sense, Stroke,
    TextEdit, Vec2, ViewportBuilder, ViewportId, WindowLevel, pos2, vec2,
};

use crate::app::{LevhaApp, tick_box};
use crate::focus::Phase;
use crate::i18n::t;
use crate::icons::{self, icon};
use crate::store::now_unix;
use crate::theme::Palette;
use crate::widgets::{medium, one_line, overline, quiet_button, quiet_icon, semibold};

const ROW: f32 = 32.0;
const SIZE: Vec2 = vec2(300.0, 380.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Page {
    MyDay,
    List(u64),
}

/// What is remembered on this computer until the next start.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Kept {
    page: Option<Page>,
    pos: Option<Pos2>,
    size: Option<Vec2>,
}

#[derive(Default)]
pub(crate) struct Mini {
    page: Option<Page>,
    /// Where the window was put when it opened. The builder keeps getting
    /// the same values, so it never pulls the window back.
    opened_at: Option<Pos2>,
    opened_size: Option<Vec2>,
    new_item: String,
    loaded: bool,
}

/// What was asked for in the small window.
enum Ask {
    Show(Page),
    /// Tick a card: its project and id.
    Card(u64, u64),
    Open(u64, u64),
    Item(u64, u64),
    Add(u64),
    MoreFocus,
    StopFocus,
    AgainFocus(u64, u64),
    Levha,
    Close,
}

/// One line: what it does when ticked, and when its text is clicked.
struct Row {
    id: u64,
    text: String,
    /// The day or time, at the right.
    note: String,
    done: bool,
    late: bool,
    tick: Ask,
    open: Option<Ask>,
}

fn kept_id() -> Id {
    Id::unique("small-window-kept")
}

impl LevhaApp {
    pub(crate) fn open_small_window(&mut self, ctx: &egui::Context, page: Page) {
        if self.mini.page.is_none() {
            // Where the system puts it, so that asking for it always brings
            // it into sight, whatever screen it was on last time.
            self.mini.opened_at = None;
        }
        self.mini.page = Some(page);
        self.keep_small_window(ctx, None);
    }

    fn keep_small_window(&self, ctx: &egui::Context, place: Option<(Pos2, Vec2)>) {
        ctx.data_mut(|data| {
            let kept: &mut Kept = data.get_persisted_mut_or_default(kept_id());
            kept.page = self.mini.page;
            if let Some((pos, size)) = place {
                kept.pos = Some(pos);
                kept.size = Some(size);
            }
        });
    }

    /// Runs once a frame, after the main window's own interface.
    pub(crate) fn small_window(&mut self, ctx: &egui::Context) {
        if !self.mini.loaded {
            self.mini.loaded = true;
            let kept: Kept = ctx
                .data_mut(|data| data.get_persisted(kept_id()))
                .unwrap_or_default();
            self.mini.page = kept.page;
            self.mini.opened_at = kept.pos;
            self.mini.opened_size = kept.size;
        }
        let Some(page) = self.mini.page else {
            return;
        };
        if let Page::List(id) = page
            && self.board.quick_list(id).is_none()
        {
            self.mini.page = Some(Page::MyDay);
            ctx.request_repaint();
            return;
        }
        let mut builder = ViewportBuilder::default()
            .with_title(format!("{} – Levha", self.page_name(page)))
            .with_app_id("levha")
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_inner_size(self.mini.opened_size.unwrap_or(SIZE))
            .with_min_inner_size([220.0, 180.0])
            .with_maximize_button(false)
            .with_minimize_button(false);
        if let Some(pos) = self.mini.opened_at {
            builder = builder.with_position(pos);
        }
        let mut asks = Vec::new();
        let mut place = None;
        ctx.show_viewport_immediate(ViewportId(Id::unique("small-window")), builder, |ui, _| {
            let (close, outer, inner) = ui.ctx().input(|input| {
                let window = input.viewport();
                (
                    window.close_requested(),
                    window.outer_rect,
                    window.inner_rect,
                )
            });
            if close {
                asks.push(Ask::Close);
            }
            if let (Some(outer), Some(inner)) = (outer, inner) {
                place = Some((outer.min, inner.size()));
            }
            self.small_page(ui, page, &mut asks);
        });
        if place.is_some() {
            self.keep_small_window(ctx, place);
        }
        for ask in asks {
            self.answer_small_window(ctx, ask);
        }
    }

    fn page_name(&self, page: Page) -> String {
        match page {
            Page::MyDay => t().my_day.to_owned(),
            Page::List(id) => self
                .board
                .quick_list(id)
                .map(|list| list.name.clone())
                .unwrap_or_default(),
        }
    }

    fn small_page(&mut self, ui: &mut egui::Ui, page: Page, asks: &mut Vec<Ask>) {
        let p = self.palette;
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.board)
                    .inner_margin(Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if quiet_icon(ui, icons::EXTERNAL, p)
                            .on_hover_text(t().tray_show)
                            .clicked()
                        {
                            asks.push(Ask::Levha);
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            self.page_menu(ui, page, p, asks);
                        });
                    });
                });
                self.small_focus(ui, p, asks);
                ui.add_space(4.0);
                if let Page::List(id) = page {
                    let field = ui.add(
                        TextEdit::singleline(&mut self.mini.new_item)
                            .id_salt("small-window-item")
                            .hint_text(t().quick_item_hint)
                            .desired_width(f32::INFINITY)
                            .margin(Margin::symmetric(10, 7)),
                    );
                    if field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                        asks.push(Ask::Add(id));
                        field.request_focus();
                    }
                    ui.add_space(4.0);
                }
                let groups = match page {
                    Page::MyDay => self.day_rows(),
                    Page::List(id) => self.list_rows(id),
                };
                ScrollArea::vertical()
                    .id_salt(("small-window-rows", page == Page::MyDay))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        if groups.iter().all(|(_, rows)| rows.is_empty()) {
                            ui.add_space(24.0);
                            let hint = match page {
                                Page::MyDay => t().my_day_hint,
                                Page::List(_) => t().quick_list_empty,
                            };
                            ui.label(RichText::new(hint).color(p.text_secondary));
                        }
                        for (title, rows) in groups {
                            if rows.is_empty() {
                                continue;
                            }
                            if !title.is_empty() {
                                ui.add_space(8.0);
                                overline(ui, title, p);
                                ui.add_space(2.0);
                            }
                            for row in rows {
                                small_row(ui, row, p, asks);
                            }
                        }
                    });
            });
    }

    /// The page's name, which opens a menu of the others.
    fn page_menu(&self, ui: &mut egui::Ui, page: Page, p: Palette, asks: &mut Vec<Ask>) {
        let name = RichText::new(self.page_name(page))
            .font(semibold(15.0))
            .color(p.ink);
        let button = Button::new((name, icon(icons::CHEVRON_DOWN, 12.0, p.text_secondary)))
            .frame_when_inactive(false)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .truncate();
        let response = ui.add(button);
        egui::Popup::menu(&response).show(|ui| {
            ui.set_min_width(170.0);
            let lists = self.board.lists.iter().map(|list| Page::List(list.id));
            for other in std::iter::once(Page::MyDay).chain(lists) {
                if ui
                    .selectable_label(other == page, self.page_name(other))
                    .clicked()
                {
                    asks.push(Ask::Show(other));
                    ui.close();
                }
            }
        });
    }

    /// What is left of the focus time, when one runs.
    fn small_focus(&self, ui: &mut egui::Ui, p: Palette, asks: &mut Vec<Ask>) {
        let Some(focus) = self.focus else {
            return;
        };
        let title = self
            .board
            .card(focus.project, focus.card)
            .map(|card| card.title.clone())
            .unwrap_or_default();
        Frame::new()
            .fill(p.chip)
            .corner_radius(8)
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let font = egui::FontId::proportional(12.0);
                let width = ui.available_width();
                let line = one_line(ui.painter(), &title, font, p.text_secondary, width);
                ui.label(line);
                ui.horizontal(|ui| {
                    let (text, color) = match focus.phase {
                        Phase::Work => (focus.left(now_unix()), p.ink),
                        Phase::Break => (
                            format!("{} {}", t().focus_break, focus.left(now_unix())),
                            p.success,
                        ),
                        Phase::Over => (t().focus_over.to_owned(), p.ink),
                    };
                    ui.label(RichText::new(text).font(semibold(16.0)).color(color));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if quiet_icon(ui, icons::CLOSE, p)
                            .on_hover_text(t().focus_stop)
                            .clicked()
                        {
                            asks.push(Ask::StopFocus);
                        }
                        if focus.phase == Phase::Work {
                            if quiet_button(ui, t().focus_add, p.text_secondary).clicked() {
                                asks.push(Ask::MoreFocus);
                            }
                        } else if quiet_button(ui, t().focus_again, p.ink).clicked() {
                            asks.push(Ask::AgainFocus(focus.project, focus.card));
                        }
                    });
                });
            });
    }

    /// The cards picked for today, then those late or due today.
    fn day_rows(&self) -> Vec<(&'static str, Vec<Row>)> {
        let row = |project: u64, card: &crate::model::Card| {
            let late = card.due.is_some_and(|due| due < self.today) && !card.due_done;
            let note = match (card.due, card.due_time) {
                (Some(due), Some(time)) if due == self.today => time.label(),
                (Some(due), _) if due != self.today => crate::model::format_day(due, self.today),
                _ => String::new(),
            };
            Row {
                id: card.id,
                text: card.title.clone(),
                note,
                done: card.due_done,
                late,
                tick: Ask::Card(project, card.id),
                open: Some(Ask::Open(project, card.id)),
            }
        };
        let mine = self
            .board
            .my_day
            .iter()
            .filter_map(|id| self.board.find_card(*id))
            .map(|(project, card)| row(project, card))
            .collect();
        let due = self
            .due_until(self.today)
            .into_iter()
            .filter(|id| !self.board.my_day.contains(id))
            .filter_map(|id| self.board.find_card(id))
            .map(|(project, card)| row(project, card))
            .collect();
        vec![("", mine), (t().today, due)]
    }

    fn list_rows(&self, id: u64) -> Vec<(&'static str, Vec<Row>)> {
        let Some(list) = self.board.quick_list(id) else {
            return Vec::new();
        };
        let rows = |done: bool| {
            list.items
                .iter()
                .filter(|item| item.done == done)
                .map(|item| Row {
                    id: item.id,
                    text: item.text.clone(),
                    note: String::new(),
                    done,
                    late: false,
                    tick: Ask::Item(id, item.id),
                    open: None,
                })
                .collect()
        };
        vec![("", rows(false)), (t().ticked_items, rows(true))]
    }

    fn answer_small_window(&mut self, ctx: &egui::Context, ask: Ask) {
        let changed = match ask {
            Ask::Show(page) => {
                self.mini.page = Some(page);
                self.mini.new_item.clear();
                self.keep_small_window(ctx, None);
                false
            }
            Ask::Card(project, card) => {
                let Some(mut draft) = self.board.card(project, card).cloned() else {
                    return;
                };
                draft.due_done = !draft.due_done;
                let changed = self.board.save_card(project, &draft);
                // The main window may have the same card open.
                self.refresh_open_card();
                changed
            }
            Ask::Open(project, card) => {
                self.desktop.show_window(ctx);
                // A window open there may hold text that isn't saved yet.
                if matches!(
                    self.dialog,
                    crate::app::Dialog::None | crate::app::Dialog::Card(_)
                ) {
                    self.open_card_in(project, card);
                }
                false
            }
            Ask::Item(list, item) => self.board.tick_quick_item(list, item),
            Ask::Add(list) => {
                let text = std::mem::take(&mut self.mini.new_item);
                let added = self.board.add_quick_items(list, &text) > 0;
                if !added {
                    // The list is full: what was typed stays.
                    self.mini.new_item = text;
                }
                added
            }
            Ask::MoreFocus => {
                self.extend_focus();
                false
            }
            Ask::StopFocus => {
                self.stop_focus();
                false
            }
            Ask::AgainFocus(project, card) => {
                self.start_focus(project, card);
                false
            }
            Ask::Levha => {
                self.desktop.show_window(ctx);
                false
            }
            Ask::Close => {
                self.mini.page = None;
                self.keep_small_window(ctx, None);
                false
            }
        };
        if changed {
            self.touch();
        }
        ctx.request_repaint();
    }
}

fn small_row(ui: &mut egui::Ui, row: Row, p: Palette, asks: &mut Vec<Ask>) {
    let size = vec2(ui.available_width(), ROW);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let tick = egui::Rect::from_min_size(rect.min, vec2(30.0, ROW));
    let tick = ui.interact(
        tick,
        Id::unique(("small-window-tick", row.id)),
        Sense::click(),
    );
    if ui.rect_contains_pointer(rect) {
        ui.painter().rect_filled(rect, 6, p.hover);
    }
    let y = rect.center().y;
    tick_box(ui.painter(), pos2(rect.left() + 15.0, y), row.done, p);
    let mut right = rect.right() - 6.0;
    if !row.note.is_empty() {
        let color = if row.late { p.danger } else { p.text_secondary };
        let note = ui
            .painter()
            .layout_no_wrap(row.note.clone(), medium(11.5), color);
        right -= note.size().x;
        let at = pos2(right, y - note.size().y / 2.0);
        ui.painter().galley(at, note, color);
        right -= 8.0;
    }
    let left = rect.left() + 32.0;
    let color = if row.done { p.text_tertiary } else { p.ink };
    let font = egui::FontId::proportional(13.5);
    let text = one_line(ui.painter(), &row.text, font, color, right - left);
    let end = left + text.size().x;
    ui.painter()
        .galley(pos2(left, y - text.size().y / 2.0), text, color);
    if row.done {
        ui.painter()
            .hline(left..=end, y, Stroke::new(1.0, p.text_tertiary));
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, true, row.done, &row.text)
    });
    if tick.clicked() {
        asks.push(row.tick);
    } else if response.on_hover_text(&row.text).clicked() {
        // Items have nothing to open, so the whole line ticks them.
        asks.push(row.open.unwrap_or(row.tick));
    }
}
