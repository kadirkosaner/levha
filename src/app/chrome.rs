//! The window around the board: the sidebar with search, Today, projects
//! and saved searches, its narrow form, the status bar and short notices.

use super::*;
use crate::widgets::one_line;

/// What stands at the left of a sidebar row.
enum Mark {
    Glyph(&'static str),
    Swatch(Color32),
}

/// A number or a key at the right end of a sidebar row.
struct Trailing {
    text: String,
    color: Color32,
}

impl LevhaApp {
    /// The thin line at the bottom: what needs attention on the left, the
    /// save state on the right.
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let overdue = self
            .today_items()
            .iter()
            .filter(|item| item.state == DueState::Overdue)
            .count();
        // The filter only acts on a project, and the summary ignores it.
        let filtering = self.view == View::Board
            && self.board_mode != BoardMode::Summary
            && self.filter.is_active();
        let meta = match (self.view, self.board.active()) {
            (View::Board, Some(project)) => fill(
                t().board_meta,
                &[&project.column_order.len(), &Board::card_count(project)],
            ),
            _ => format_long(self.today),
        };
        egui::Panel::bottom("status")
            .exact_size(26.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.line))
                    .inner_margin(Margin::symmetric(12, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let small =
                        |text: String| RichText::new(text).size(11.5).color(p.text_secondary);
                    ui.label(small(meta));
                    if overdue > 0
                        && status_item(
                            ui,
                            icons::ALERT,
                            &fill(t().status_overdue, &[&overdue]),
                            p.danger,
                        )
                        .on_hover_text(t().today_hint)
                        .clicked()
                    {
                        self.show_today();
                    }
                    let focus = self
                        .focus
                        .filter(|focus| focus.phase != crate::focus::Phase::Over);
                    if let Some(focus) = focus
                        && let Some(on) = self.board.card(focus.project, focus.card)
                    {
                        let name: String = on.title.chars().take(40).collect();
                        let what = if focus.phase == crate::focus::Phase::Work {
                            t().focus
                        } else {
                            t().focus_break
                        };
                        let text = format!("{what} {} · {name}", focus.left(now_unix()));
                        if status_item(ui, icons::TIMER, &text, p.ink).clicked() {
                            self.open_card_in(focus.project, focus.card);
                        }
                    } else if let Some((project, card)) = self.board.running_timer()
                        && let Some(on) = self.board.card(project, card)
                    {
                        let name: String = on.title.chars().take(40).collect();
                        if status_item(
                            ui,
                            icons::TIMER,
                            &fill(t().timer_running, &[&name]),
                            p.text_secondary,
                        )
                        .clicked()
                        {
                            self.open_card_in(project, card);
                        }
                    }
                    if filtering {
                        ui.label(small(fill(t().matches, &[&self.matching_cards()])));
                        if status_item(ui, icons::CLOSE, t().clear_filter, p.text_secondary)
                            .clicked()
                        {
                            self.filter.clear();
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if let Some(time) = &self.last_saved {
                            ui.label(small(fill(t().status_saved, &[time])));
                            ui.label(icon(icons::SAVED, 12.0, p.success));
                        }
                    });
                });
            });
    }

    fn matching_cards(&self) -> usize {
        let Some(project) = self.board.active() else {
            return 0;
        };
        project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .flat_map(|column| column.card_ids.iter().map(move |id| (column, id)))
            .filter_map(|(column, id)| Some((column, project.cards.get(id)?)))
            .filter(|(column, card)| {
                let context = crate::filter::Context {
                    labels: &project.labels,
                    list: &column.title,
                };
                self.filter.matches(card, self.today, context)
            })
            .count()
    }

    /// The sidebar, or a strip of its icons when it is collapsed.
    pub(super) fn side_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let hidden = self.sidebar_hidden;
        let margin = if hidden { 6 } else { 10 };
        egui::Panel::left("projects")
            .exact_size(if hidden { RAIL_WIDTH } else { SIDEBAR_WIDTH })
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.line))
                    .inner_margin(Margin {
                        left: margin,
                        right: margin,
                        top: 12,
                        bottom: 8,
                    }),
            )
            .show(ui, |ui| {
                if hidden {
                    self.rail_contents(ui);
                } else {
                    self.side_panel_contents(ui);
                }
            });
    }

    /// The collapsed sidebar: the same places, as icons.
    fn rail_contents(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let due = self.today_items().len();
        ui.spacing_mut().item_spacing.y = 4.0;
        if rail_button(ui, Mark::Glyph(icons::SIDEBAR), t().show_sidebar, false, p).clicked() {
            self.sidebar_hidden = false;
        }
        if rail_button(
            ui,
            Mark::Glyph(icons::SEARCH),
            t().search_everything_hint,
            false,
            p,
        )
        .clicked()
        {
            self.open_palette();
        }
        let today_name = if due > 0 {
            format!("{} ({due})", t().today)
        } else {
            t().today.to_owned()
        };
        if rail_button(
            ui,
            Mark::Glyph(icons::TODAY),
            &today_name,
            self.view == View::Today,
            p,
        )
        .clicked()
        {
            self.show_today();
        }
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        let projects: Vec<(u64, String, Color32)> = self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
            .map(|project| (project.id, project.name.clone(), project_color(project)))
            .collect();
        let room = (ui.available_height() - 44.0).max(40.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), room),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_min_height(room);
                ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        for (id, name, color) in projects {
                            let active = self.view == View::Board
                                && self.board.active_project_id == Some(id);
                            let row = rail_button(ui, Mark::Swatch(color), &name, active, p);
                            row.context_menu(|ui| self.project_menu(ui, id, true));
                            if row.clicked() {
                                self.open_project(id);
                            }
                        }
                        let lists: Vec<(u64, String)> = self
                            .board
                            .lists
                            .iter()
                            .map(|list| (list.id, format!("{} ({})", list.name, list.open())))
                            .collect();
                        for (id, name) in lists {
                            let active = self.view == View::List(id);
                            let mark = Mark::Glyph(icons::LIST_TODO);
                            let row = rail_button(ui, mark, &name, active, p);
                            row.context_menu(|ui| self.quick_list_menu(ui, id));
                            if row.clicked() {
                                self.show_list(id);
                            }
                        }
                    });
            },
        );
        if rail_button(
            ui,
            Mark::Glyph(icons::SETTINGS),
            t().settings_hint,
            false,
            p,
        )
        .clicked()
        {
            self.open_settings();
        }
    }

    fn side_panel_contents(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.horizontal(|ui| {
            brand(ui, p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if quiet_icon(ui, icons::SIDEBAR, p)
                    .on_hover_text(t().hide_sidebar)
                    .clicked()
                {
                    self.sidebar_hidden = true;
                }
            });
        });
        ui.add_space(12.0);
        let shortcut = Trailing {
            text: "Ctrl+P".to_owned(),
            color: p.text_tertiary,
        };
        if nav_row(
            ui,
            Mark::Glyph(icons::SEARCH),
            t().search_everything,
            Some(shortcut),
            false,
            p,
        )
        .on_hover_text(t().search_everything_hint)
        .clicked()
        {
            self.open_palette();
        }
        let items = self.today_items();
        let late = items.iter().any(|item| item.state == DueState::Overdue);
        let due = (!items.is_empty()).then(|| Trailing {
            text: items.len().to_string(),
            color: if late { p.danger } else { p.text_secondary },
        });
        if nav_row(
            ui,
            Mark::Glyph(icons::TODAY),
            t().today,
            due,
            self.view == View::Today,
            p,
        )
        .on_hover_text(t().today_hint)
        .clicked()
        {
            self.show_today();
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, t().projects, p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(2.0);
                // The icon font has no plain "+"; its plus icon is the one.
                if quiet_icon(ui, icons::PLUS, p)
                    .on_hover_text(t().new_project)
                    .clicked()
                {
                    self.open_new_project();
                }
            });
        });
        let footer = 44.0;
        let list_height = (ui.available_height() - footer).max(48.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), list_height),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_min_height(list_height);
                ScrollArea::vertical()
                    // Full-width rows; the bar shows over them while scrolling.
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        self.project_rows(ui);
                        self.quick_list_rows(ui);
                        self.saved_search_rows(ui);
                    });
            },
        );
        ui.add_space(4.0);
        ui.separator();
        ui.horizontal(|ui| {
            let width = ui.available_width() - 34.0;
            let settings = ui
                .allocate_ui(vec2(width, NAV_ROW), |ui| {
                    nav_row(
                        ui,
                        Mark::Glyph(icons::SETTINGS),
                        t().settings,
                        None,
                        false,
                        p,
                    )
                })
                .inner;
            if settings.on_hover_text(t().settings_hint).clicked() {
                self.open_settings();
            }
            if quiet_icon(ui, icons::KEYBOARD, p)
                .on_hover_text(t().shortcuts_menu)
                .clicked()
            {
                self.open_shortcuts();
            }
        });
    }

    /// The projects: a click opens one, dragging puts them in order.
    fn project_rows(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let projects: Vec<(u64, String, usize, Color32)> = self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
            .map(|project| {
                (
                    project.id,
                    project.name.clone(),
                    Board::card_count(project),
                    project_color(project),
                )
            })
            .collect();
        if projects.is_empty() {
            let add = nav_row(
                ui,
                Mark::Glyph(icons::PLUS),
                t().new_project,
                None,
                false,
                p,
            );
            if add.clicked() {
                self.open_new_project();
            }
            return;
        }
        let mut rows: Vec<(u64, Rect)> = Vec::new();
        let mut dragged = None;
        let mut dropped = false;
        for (id, name, count, color) in projects {
            let active = self.view == View::Board && self.board.active_project_id == Some(id);
            let menu_open = Id::unique(("project-menu-open", id));
            let was_open = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(menu_open))
                .unwrap_or(false);
            let row_rect =
                Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), NAV_ROW));
            let show_menu = was_open || ui.rect_contains_pointer(row_rect);
            let trailing = (!show_menu).then(|| Trailing {
                text: count.to_string(),
                color: p.text_tertiary,
            });
            let row = nav_row(ui, Mark::Swatch(color), &name, trailing, active, p);
            rows.push((id, row.rect));
            if row.dragged() {
                dragged = Some(id);
            }
            if row.drag_stopped() {
                dragged = Some(id);
                dropped = true;
            }
            if show_menu {
                let spot = Rect::from_center_size(
                    row.rect.right_center() - vec2(18.0, 0.0),
                    vec2(26.0, 24.0),
                );
                let mut child = ui.new_child(UiBuilder::new().max_rect(spot));
                let open = overflow_menu(&mut child, p, t().project_menu, |ui| {
                    self.project_menu(ui, id, true);
                });
                ui.ctx().data_mut(|d| d.insert_temp(menu_open, open));
            }
            row.context_menu(|ui| self.project_menu(ui, id, true));
            // Only a name that doesn't fit needs a tooltip.
            let row = if row.rect.width() - 74.0 < name.chars().count() as f32 * 6.5 {
                row.on_hover_text(&name)
            } else {
                row
            };
            if row.clicked() {
                self.open_project(id);
            }
        }
        let Some(id) = dragged else {
            return;
        };
        let Some(pointer) = ui.ctx().pointer_interact_pos() else {
            return;
        };
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let others: Vec<Rect> = rows
            .iter()
            .filter(|(row, _)| *row != id)
            .map(|(_, rect)| *rect)
            .collect();
        let index = others
            .iter()
            .filter(|rect| rect.center().y < pointer.y)
            .count();
        if dropped {
            if self.board.move_project(id, index) {
                self.touch();
            }
            return;
        }
        // A line where the project would land.
        let y = match (
            index.checked_sub(1).and_then(|i| others.get(i)),
            others.first(),
        ) {
            (Some(above), _) => above.bottom() + 1.0,
            (None, Some(first)) => first.top() - 1.0,
            _ => return,
        };
        ui.painter().hline(
            ui.max_rect().x_range().shrink(6.0),
            y,
            Stroke::new(2.0, p.focus),
        );
    }

    /// What can be done with a project: the same menu in the sidebar and in
    /// the open project's header.
    pub(super) fn project_menu(&mut self, ui: &mut egui::Ui, id: u64, in_sidebar: bool) {
        let p = self.palette;
        let Some(project) = self.board.projects.get(&id) else {
            return;
        };
        let name = project.name.clone();
        let archived = project.archived.len();
        ui.set_min_width(190.0);
        if ui.button(t().project_settings).clicked() {
            self.open_project_settings(id);
            ui.close();
        }
        if ui.button(t().rename).clicked() {
            self.dialog = Dialog::RenameProject {
                id,
                name: name.clone(),
            };
            ui.close();
        }
        if ui.button(fill(t().archive_count, &[&archived])).clicked() {
            self.open_project_section(id, project_settings::ProjectSection::Archive);
            ui.close();
        }
        ui.separator();
        if ui.button(t().save_as_template).clicked() {
            self.dialog = Dialog::SaveTemplate { id, name };
            ui.close();
        }
        if ui.button(t().csv_button).clicked() {
            self.open_project(id);
            ui.close();
            self.start_csv_export(ui.ctx());
        }
        if ui.button(t().print).clicked() {
            self.print_project(ui.ctx(), id);
            ui.close();
        }
        let place = self
            .board
            .project_order
            .iter()
            .position(|other| *other == id);
        if let (true, Some(place)) = (in_sidebar, place) {
            let last = self.board.project_order.len() - 1;
            if last > 0 {
                ui.separator();
            }
            if place > 0 && ui.button(t().move_up).clicked() {
                self.board.move_project(id, place - 1);
                self.touch();
                ui.close();
            }
            if place < last && ui.button(t().move_down).clicked() {
                self.board.move_project(id, place + 1);
                self.touch();
                ui.close();
            }
        }
        ui.separator();
        if danger_menu_item(ui, t().delete_project_menu, p).clicked() {
            self.dialog = Dialog::DeleteProject { id };
            ui.close();
        }
    }

    /// The short lists, each with how much is left on it.
    fn quick_list_rows(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, t().lists, p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(2.0);
                if quiet_icon(ui, icons::PLUS, p)
                    .on_hover_text(t().new_quick_list)
                    .clicked()
                {
                    self.open_new_list();
                }
            });
        });
        let lists: Vec<(u64, String, usize)> = self
            .board
            .lists
            .iter()
            .map(|list| (list.id, list.name.clone(), list.open()))
            .collect();
        for (id, name, open) in lists {
            let count = (open > 0).then(|| Trailing {
                text: open.to_string(),
                color: p.text_tertiary,
            });
            let active = self.view == View::List(id);
            let row = nav_row(ui, Mark::Glyph(icons::LIST_TODO), &name, count, active, p);
            row.context_menu(|ui| self.quick_list_menu(ui, id));
            if row.clicked() {
                self.show_list(id);
            }
        }
    }

    /// Saved searches under the projects; a click runs the search on the
    /// open project, another click clears it.
    fn saved_search_rows(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        if self.board.saved_searches.is_empty() {
            return;
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, t().saved_searches, p);
        });
        ui.add_space(2.0);
        let mut run = None;
        let mut remove = None;
        for (index, saved) in self.board.saved_searches.iter().enumerate() {
            let active = self.view == View::Board && self.filter.text.trim() == saved.query;
            let row = nav_row(
                ui,
                Mark::Glyph(icons::BOOKMARK),
                &saved.name,
                None,
                active,
                p,
            );
            // A small remove button on the right while the row is hovered.
            if ui.rect_contains_pointer(row.rect)
                && row_close(ui, row.rect, ("saved-search-remove", index), p)
                    .on_hover_text(t().remove_saved)
                    .clicked()
            {
                remove = Some(index);
            } else if row.on_hover_text(&saved.query).clicked() {
                run = Some(if active {
                    String::new()
                } else {
                    saved.query.clone()
                });
            }
        }
        if let Some(index) = remove
            && self.board.remove_saved_search(index)
        {
            self.touch();
        }
        if let Some(query) = run {
            self.view = View::Board;
            if self.board_mode == BoardMode::Summary {
                self.board_mode = BoardMode::Lists;
            }
            self.filter.clear();
            self.filter.text = query;
        }
    }

    /// A short message near the bottom, over the board so nothing moves.
    pub(super) fn toast(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let Some(notice) = &self.notice else {
            return;
        };
        // Above the bar of picked cards when that is showing.
        let lift = if self.picked.is_empty() { 44.0 } else { 104.0 };
        let mut undo = false;
        let mut close = false;
        egui::Area::new(Id::unique("toast"))
            .order(egui::Order::Tooltip)
            .anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -lift))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.ink)
                    .corner_radius(8)
                    .inner_margin(Margin::symmetric(14, 8))
                    .shadow(egui::Shadow {
                        offset: [0, 4],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(60),
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            let paper = p.background(0);
                            let text = RichText::new(&notice.text).size(13.0).color(paper);
                            ui.scope(|ui| {
                                ui.set_max_width(520.0);
                                ui.label(text);
                            });
                            if notice.undo {
                                undo = ui
                                    .add(
                                        Button::new(
                                            RichText::new(t().undo_action)
                                                .font(semibold(13.0))
                                                .underline()
                                                .color(paper),
                                        )
                                        .frame(false),
                                    )
                                    .clicked();
                            }
                            close = ui
                                .add(Button::new(icon(icons::CLOSE, 13.0, paper)).frame(false))
                                .clicked();
                        });
                    });
            });
        if undo {
            self.notice = None;
            self.undo(ctx);
            // An open card shows what came back.
            if let Dialog::Card(editor) = &mut self.dialog
                && let Some(project) = self.board.active()
                && let Some(card) = project.cards.get(&editor.id)
            {
                editor.draft = card.clone();
            }
        } else if close {
            self.notice = None;
        }
    }
}

const NAV_ROW: f32 = 32.0;

/// A full-width sidebar row: a mark, one line of text and an optional number
/// at the right.
fn nav_row(
    ui: &mut egui::Ui,
    mark: Mark,
    text: &str,
    trailing: Option<Trailing>,
    active: bool,
    p: Palette,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), NAV_ROW), Sense::click_and_drag());
    row_ground(ui, rect, active, response.hovered(), p);
    let painter = ui.painter();
    let mark_center = pos2(rect.left() + 17.0, rect.center().y);
    paint_mark(painter, mark, mark_center, p);
    let mut right = rect.right() - 10.0;
    if let Some(trailing) = trailing {
        let galley = painter.layout_no_wrap(
            trailing.text,
            egui::FontId::proportional(11.5),
            trailing.color,
        );
        right -= galley.size().x;
        let at = pos2(right, rect.center().y - galley.size().y / 2.0);
        painter.galley(at, galley, trailing.color);
        right -= 8.0;
    } else {
        // Room for the button that shows up here.
        right -= 24.0;
    }
    let left = rect.left() + 34.0;
    let font = if active {
        medium(13.0)
    } else {
        egui::FontId::proportional(13.0)
    };
    let galley = one_line(painter, text, font, p.ink, right - left);
    painter.galley(
        pos2(left, rect.center().y - galley.size().y / 2.0),
        galley,
        p.ink,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A square button in the collapsed sidebar.
fn rail_button(
    ui: &mut egui::Ui,
    mark: Mark,
    tooltip: &str,
    active: bool,
    p: Palette,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    row_ground(ui, rect, active, response.hovered(), p);
    paint_mark(ui.painter(), mark, rect.center(), p);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tooltip));
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

fn row_ground(ui: &egui::Ui, rect: Rect, active: bool, hovered: bool, p: Palette) {
    if active {
        ui.painter().rect_filled(rect, 6, p.sidebar_active);
        if !p.dark {
            ui.painter()
                .rect_stroke(rect, 6, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
        }
    } else if hovered {
        ui.painter().rect_filled(rect, 6, p.hover);
    }
}

fn paint_mark(painter: &egui::Painter, mark: Mark, center: Pos2, p: Palette) {
    match mark {
        Mark::Glyph(glyph) => {
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(15.0),
                p.text_secondary,
            );
        }
        Mark::Swatch(color) => {
            painter.rect_filled(Rect::from_center_size(center, vec2(11.0, 11.0)), 3, color);
        }
    }
}

/// The ✕ at the right end of a row.
pub(crate) fn row_close(
    ui: &mut egui::Ui,
    row: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    p: Palette,
) -> egui::Response {
    let rect = Rect::from_center_size(row.right_center() - vec2(16.0, 0.0), vec2(22.0, 22.0));
    let response = ui.interact(rect, Id::unique(id), Sense::click());
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        icons::CLOSE,
        icons::font(12.0),
        if response.hovered() {
            p.danger
        } else {
            p.text_tertiary
        },
    );
    response
}

/// A clickable bit of the status bar: an icon and a few words.
fn status_item(ui: &mut egui::Ui, glyph: &str, text: &str, color: Color32) -> egui::Response {
    ui.add(
        Button::new((
            icon(glyph, 12.0, color),
            RichText::new(text).size(11.5).color(color),
        ))
        .frame_when_inactive(false)
        .stroke(Stroke::NONE)
        .corner_radius(4)
        .min_size(vec2(0.0, 20.0)),
    )
}

/// A steady color per project, used for the small square beside its name.
pub(super) fn project_color(project: &crate::model::Project) -> Color32 {
    label_color(project.color_index())
}
