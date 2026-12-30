//! A short list on its own page: a box to type into, items to tick, and the
//! ticked ones below, ready to clear or to use again.

use super::*;
use crate::lists::MAX_ITEM_TEXT;

/// What is being typed on the page.
#[derive(Default)]
pub(super) struct ListTyping {
    /// The list this is typed in.
    pub(super) list: Option<u64>,
    new_item: String,
    /// The item whose text is being changed, and its new text.
    edit: Option<(u64, String)>,
    /// The box takes the keyboard once, when the page opens.
    focus: bool,
    /// The items were just asked for; the edited one takes the keyboard.
    focus_edit: bool,
}

enum Ask {
    Tick(u64),
    Edit(u64, String),
    Save(u64, String),
    Remove(u64),
    /// In front of another item, or last.
    Place(u64, Option<u64>),
    Clear,
    Untick,
}

const ROW: f32 = 36.0;

impl LevhaApp {
    pub(crate) fn show_list(&mut self, id: u64) {
        if self.view != View::List(id) {
            self.end_list_edit();
            self.list_typing = ListTyping {
                list: Some(id),
                focus: true,
                ..Default::default()
            };
        }
        self.view = View::List(id);
        self.selected = None;
        self.picked.clear();
        self.composer = None;
    }

    /// Saves the item whose text is being changed, if there is one.
    pub(super) fn end_list_edit(&mut self) {
        if let Some((item, text)) = self.list_typing.edit.take()
            && let Some(list) = self.list_typing.list
            && self.board.edit_quick_item(list, item, &text)
        {
            self.touch();
        }
    }

    pub(crate) fn open_new_list(&mut self) {
        self.dialog = Dialog::NewQuickList {
            name: String::new(),
        };
    }

    pub(super) fn delete_list(&mut self, ctx: &egui::Context, id: u64) {
        if self.board.remove_quick_list(id) {
            if self.view == View::List(id) {
                self.view = View::Board;
            }
            self.note_undo(ctx, t().quick_list_deleted);
            self.touch();
        }
    }

    /// What can be done with a list: the same in the sidebar and on its page.
    pub(super) fn quick_list_menu(&mut self, ui: &mut egui::Ui, id: u64) {
        let p = self.palette;
        let Some(list) = self.board.quick_list(id) else {
            return;
        };
        let (name, ticked) = (list.name.clone(), list.items.len() - list.open());
        ui.set_min_width(190.0);
        if ui.button(t().rename).clicked() {
            self.dialog = Dialog::RenameQuickList { id, name };
            ui.close();
        }
        if ui.button(t().open_small_window).clicked() {
            self.open_small_window(ui.ctx(), crate::mini::Page::List(id));
            ui.close();
        }
        let some = ticked > 0;
        if ui.add_enabled(some, Button::new(t().untick_all)).clicked() {
            self.board.untick_all(id);
            self.touch();
            ui.close();
        }
        if ui
            .add_enabled(some, Button::new(t().clear_ticked))
            .clicked()
        {
            self.clear_ticked(ui.ctx(), id);
            ui.close();
        }
        ui.separator();
        if danger_menu_item(ui, t().delete_quick_list, p).clicked() {
            self.delete_list(ui.ctx(), id);
            ui.close();
        }
    }

    fn clear_ticked(&mut self, ctx: &egui::Context, id: u64) {
        if self.board.clear_ticked(id) > 0 {
            self.note_undo(ctx, t().ticked_cleared);
            self.touch();
        }
    }

    pub(super) fn list_panel(&mut self, ui: &mut egui::Ui, id: u64) {
        let p = self.palette;
        let ctx = &ui.ctx().clone();
        let Some(list) = self.board.quick_list(id).cloned() else {
            // Undone or deleted on another computer.
            self.view = View::Board;
            ctx.request_repaint();
            return;
        };
        let mut asks = Vec::new();
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.board).inner_margin(Margin {
                left: 24,
                right: 24,
                top: 12,
                bottom: 12,
            }))
            .show(ui, |ui| {
                let width = 560.0_f32.min(ui.available_width());
                let page =
                    Rect::from_min_size(ui.max_rect().min, vec2(width, ui.available_height()));
                let ui = &mut ui.new_child(UiBuilder::new().max_rect(page));
                ui.horizontal(|ui| {
                    ui.set_height(40.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        overflow_menu(ui, p, t().lists, |ui| self.quick_list_menu(ui, id));
                        if outline_icon_button(ui, icons::EXTERNAL, t().small_window, p)
                            .on_hover_text(t().small_window_hint)
                            .clicked()
                        {
                            self.open_small_window(ctx, crate::mini::Page::List(id));
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let title = RichText::new(&list.name).font(semibold(18.0)).color(p.ink);
                            let title = Button::new(title).frame(false).truncate();
                            if ui.add(title).on_hover_text(t().rename_hint).clicked() {
                                self.dialog = Dialog::RenameQuickList {
                                    id,
                                    name: list.name.clone(),
                                };
                            }
                        });
                    });
                });
                ui.add_space(4.0);
                self.new_item_box(ui, id);
                ui.add_space(8.0);
                if list.items.is_empty() {
                    ui.add_space(48.0);
                    ui.vertical_centered(|ui| {
                        let text = RichText::new(t().quick_list_empty);
                        ui.label(text.font(semibold(15.0)).color(p.ink));
                        ui.label(RichText::new(t().quick_list_empty_hint).color(p.text_secondary));
                    });
                    return;
                }
                ScrollArea::vertical()
                    .id_salt(("quick-list", id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(width);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        self.item_rows(ui, &list, &mut asks);
                    });
            });
        self.answer_list(ctx, id, asks);
    }

    fn new_item_box(&mut self, ui: &mut egui::Ui, id: u64) {
        let typing = &mut self.list_typing;
        // Several lines so that a pasted list arrives as it was; Enter adds.
        let field = ui.add(
            TextEdit::multiline(&mut typing.new_item)
                .id_salt(("new-quick-item", id))
                .hint_text(t().quick_item_hint)
                .desired_rows(1)
                .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(12, 9)),
        );
        if std::mem::take(&mut typing.focus) {
            field.request_focus();
        }
        let enter = field.has_focus()
            && ui.input(|input| input.key_pressed(Key::Enter) && !input.modifiers.shift);
        if enter && !typing.new_item.trim().is_empty() {
            let text = std::mem::take(&mut typing.new_item);
            let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
            let added = self.board.add_quick_items(id, &text);
            if added > 0 {
                self.touch();
            }
            if added < lines.len() {
                // The list is full: what didn't fit stays in the box.
                self.list_typing.new_item = lines[added..].join("\n");
                self.note(ui.ctx(), t().limit_reached);
            }
        }
    }

    fn item_rows(
        &mut self,
        ui: &mut egui::Ui,
        list: &crate::lists::QuickList,
        asks: &mut Vec<Ask>,
    ) {
        let p = self.palette;
        let mut rows: Vec<(u64, Rect)> = Vec::new();
        let mut dragged = None;
        for item in list.items.iter().filter(|item| !item.done) {
            let (rect, drag) = self.item_row(ui, item, asks);
            rows.push((item.id, rect));
            dragged = drag.or(dragged);
        }
        if let Some((item, dropped)) = dragged {
            drop_line(ui, &rows, item, dropped, asks, p);
        }
        let ticked: Vec<_> = list.items.iter().filter(|item| item.done).collect();
        if ticked.is_empty() {
            return;
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            overline(ui, t().ticked_items, p);
            count_pill(ui, &ticked.len().to_string(), p.text_secondary, p.chip);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if quiet_button(ui, t().clear_ticked, p.text_secondary).clicked() {
                    asks.push(Ask::Clear);
                }
                if quiet_button(ui, t().untick_all, p.text_secondary).clicked() {
                    asks.push(Ask::Untick);
                }
            });
        });
        ui.add_space(2.0);
        for item in ticked {
            self.item_row(ui, item, asks);
        }
    }

    /// One item. Returns where it is, and the item while it is being dragged
    /// with whether it was just let go.
    fn item_row(
        &mut self,
        ui: &mut egui::Ui,
        item: &crate::lists::QuickItem,
        asks: &mut Vec<Ask>,
    ) -> (Rect, Option<(u64, bool)>) {
        let p = self.palette;
        if let Some((_, text)) = self
            .list_typing
            .edit
            .as_mut()
            .filter(|(id, _)| *id == item.id)
        {
            let field = ui.add(
                TextEdit::singleline(text)
                    .id_salt(("quick-item-edit", item.id))
                    .char_limit(MAX_ITEM_TEXT)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(12, 8)),
            );
            if std::mem::take(&mut self.list_typing.focus_edit) {
                field.request_focus();
            } else if !field.has_focus() {
                // Escape leaves the text as it was.
                let kept = ui.input(|input| input.key_pressed(Key::Escape));
                let text = if kept {
                    item.text.clone()
                } else {
                    text.clone()
                };
                asks.push(Ask::Save(item.id, text));
            }
            return (field.rect, None);
        }
        let font = egui::FontId::proportional(14.0);
        let color = if item.done { p.text_tertiary } else { p.ink };
        let left = 42.0;
        let mut job = egui::text::LayoutJob::simple(
            item.text.clone(),
            font.clone(),
            color,
            ui.available_width() - left - 64.0,
        );
        if item.done {
            job.sections[0].format.strikethrough = Stroke::new(1.0, p.text_tertiary);
        }
        let words = ui.painter().layout_job(job);
        let height = (words.size().y + 16.0).max(ROW);
        let sense = if item.done {
            Sense::click()
        } else {
            Sense::click_and_drag()
        };
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let row = ui.interact(rect, Id::unique(("quick-item", item.id)), sense);
        let hovered = ui.rect_contains_pointer(rect);
        if hovered || row.dragged() {
            ui.painter().rect_filled(rect, 6, p.hover);
        }
        tick_box(
            ui.painter(),
            pos2(rect.left() + 21.0, rect.top() + ROW / 2.0),
            item.done,
            p,
        );
        ui.painter().galley(
            pos2(rect.left() + left, rect.center().y - words.size().y / 2.0),
            words,
            color,
        );
        row.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::CheckBox, true, item.done, &item.text)
        });
        let mut taken = false;
        if hovered {
            let close = row_close(ui, rect, ("quick-item-remove", item.id), p)
                .on_hover_text(t().delete_item);
            let spot =
                Rect::from_center_size(rect.right_center() - vec2(42.0, 0.0), vec2(22.0, 22.0));
            let edit = ui.interact(
                spot,
                Id::unique(("quick-item-pencil", item.id)),
                Sense::click(),
            );
            ui.painter().text(
                spot.center(),
                egui::Align2::CENTER_CENTER,
                icons::PENCIL,
                icons::font(12.0),
                if edit.hovered() {
                    p.ink
                } else {
                    p.text_tertiary
                },
            );
            if close.clicked() {
                asks.push(Ask::Remove(item.id));
                taken = true;
            } else if edit.on_hover_text(t().edit_item).clicked() {
                asks.push(Ask::Edit(item.id, item.text.clone()));
                taken = true;
            }
        }
        row.context_menu(|ui| {
            if ui.button(t().edit_item).clicked() {
                asks.push(Ask::Edit(item.id, item.text.clone()));
                ui.close();
            }
            if danger_menu_item(ui, t().delete_item, p).clicked() {
                asks.push(Ask::Remove(item.id));
                ui.close();
            }
        });
        let row = row.on_hover_cursor(egui::CursorIcon::PointingHand);
        if row.clicked() && !taken {
            asks.push(Ask::Tick(item.id));
        }
        let drag = (row.dragged() || row.drag_stopped()).then(|| (item.id, row.drag_stopped()));
        (rect, drag)
    }

    fn answer_list(&mut self, ctx: &egui::Context, id: u64, asks: Vec<Ask>) {
        for ask in asks {
            let changed = match ask {
                Ask::Tick(item) => self.board.tick_quick_item(id, item),
                Ask::Edit(item, text) => {
                    self.list_typing.edit = Some((item, text));
                    self.list_typing.focus_edit = true;
                    false
                }
                Ask::Save(item, text) => {
                    self.list_typing.edit = None;
                    self.board.edit_quick_item(id, item, &text)
                }
                Ask::Remove(item) => {
                    let gone = self.board.remove_quick_item(id, item);
                    if gone {
                        self.note_undo(ctx, t().item_deleted);
                    }
                    gone
                }
                Ask::Place(item, before) => self.board.place_quick_item(id, item, before),
                Ask::Clear => {
                    self.clear_ticked(ctx, id);
                    false
                }
                Ask::Untick => self.board.untick_all(id),
            };
            if changed {
                self.touch();
            }
        }
    }
}

/// A line where a dragged row would land; letting go puts it there.
fn drop_line(
    ui: &egui::Ui,
    rows: &[(u64, Rect)],
    item: u64,
    dropped: bool,
    asks: &mut Vec<Ask>,
    p: Palette,
) {
    let Some(pointer) = ui.ctx().pointer_interact_pos() else {
        return;
    };
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    let others: Vec<&(u64, Rect)> = rows.iter().filter(|(id, _)| *id != item).collect();
    let next = others.iter().find(|(_, rect)| rect.center().y > pointer.y);
    if dropped {
        asks.push(Ask::Place(item, next.map(|(id, _)| *id)));
        return;
    }
    let Some(y) = next
        .map(|(_, rect)| rect.top() - 1.0)
        .or_else(|| others.last().map(|(_, rect)| rect.bottom() + 1.0))
    else {
        return;
    };
    let across = ui.max_rect().x_range().shrink(6.0);
    ui.painter().hline(across, y, Stroke::new(2.0, p.focus));
}

/// The box in front of something to tick.
pub(crate) fn tick_box(painter: &egui::Painter, center: Pos2, done: bool, p: Palette) {
    let rect = Rect::from_center_size(center, vec2(16.0, 16.0));
    if done {
        painter.rect_filled(rect, 4, p.success);
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            icons::CHECK,
            icons::font(11.0),
            p.card,
        );
    } else {
        let line = Stroke::new(1.5, p.text_tertiary);
        painter.rect_stroke(rect, 4, line, egui::StrokeKind::Inside);
    }
}
