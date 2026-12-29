//! The window around the board: the ribbon on the far left, the sidebar
//! with projects and saved searches, and the status bar.

use super::*;

impl LevhaApp {
    /// The narrow column of icons on the far left.
    pub(super) fn ribbon(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let has_project = self.board.active().is_some();
        egui::Panel::left("ribbon")
            .exact_size(RIBBON_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.line))
                    .inner_margin(Margin::symmetric(6, 12)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.vertical_centered(|ui| {
                    if ribbon_button(
                        ui,
                        icons::SIDEBAR,
                        t().ribbon_sidebar,
                        !self.sidebar_hidden,
                        p,
                    )
                    .clicked()
                    {
                        self.toggle_sidebar();
                    }
                    ui.add_space(8.0);
                    if ribbon_button(
                        ui,
                        icons::BOARD,
                        t().ribbon_board,
                        self.view == View::Board,
                        p,
                    )
                    .clicked()
                    {
                        self.view = View::Board;
                    }
                    if ribbon_button(ui, icons::TODAY, t().today, self.view == View::Today, p)
                        .clicked()
                    {
                        self.show_today();
                    }
                    if ribbon_button(ui, icons::SEARCH, t().search_hint, false, p).clicked() {
                        self.view = View::Board;
                        self.focus_search = true;
                    }
                    if ribbon_button(ui, icons::COMMAND, t().ribbon_palette, false, p).clicked() {
                        self.open_palette();
                    }
                    if has_project
                        && ribbon_button(ui, icons::ARCHIVE, t().archive, false, p).clicked()
                    {
                        self.open_archive();
                    }
                });
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    if ribbon_button(ui, icons::SETTINGS, t().settings_hint, false, p).clicked() {
                        self.open_settings();
                    }
                    if ribbon_button(ui, icons::KEYBOARD, t().shortcuts_title, false, p).clicked() {
                        self.open_shortcuts();
                    }
                });
            });
    }

    /// The thin line at the bottom: counts on the left, save state on the right.
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let overdue = self
            .today_items()
            .iter()
            .filter(|item| item.state == DueState::Overdue)
            .count();
        let project = self.board.active().map(|project| {
            (
                project.name.clone(),
                project.column_order.len(),
                Board::card_count(project),
            )
        });
        let mut next_theme = None;
        let mut next_language = None;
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
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let small =
                        |text: String| RichText::new(text).size(11.5).color(p.text_secondary);
                    if let (View::Board, Some((name, lists, cards))) = (self.view, &project) {
                        crate::widgets::project_swatch(ui, p.text_tertiary, 8.0, 14.0);
                        ui.label(small(name.clone()));
                        ui.label(small(format!(
                            "· {}",
                            fill(t().board_meta, &[lists, cards])
                        )));
                    } else {
                        ui.label(icon(icons::TODAY, 12.0, p.text_tertiary));
                        ui.label(small(format_long(self.today)));
                    }
                    if overdue > 0 {
                        ui.add_space(8.0);
                        ui.label(icon(icons::ALERT, 12.0, p.danger));
                        ui.label(
                            RichText::new(fill(t().status_overdue, &[&overdue]))
                                .size(11.5)
                                .color(p.danger),
                        );
                    }
                    if self.filter.is_active() {
                        ui.add_space(8.0);
                        ui.label(icon(icons::FILTER, 12.0, p.text_tertiary));
                        ui.label(small(t().status_filter.to_owned()));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let language = i18n::current();
                        let button = status_item(ui, icons::LANGUAGES, language.native_name(), p)
                            .on_hover_text(t().language);
                        egui::Popup::from_toggle_button_response(&button)
                            .align(egui::RectAlign::TOP_END)
                            .show(|ui| {
                                ui.set_min_width(170.0);
                                for choice in Lang::ALL {
                                    if ui
                                        .selectable_label(choice == language, choice.native_name())
                                        .clicked()
                                    {
                                        next_language = Some(choice);
                                    }
                                }
                            });
                        let themes = ThemeId::ALL;
                        let index = themes
                            .iter()
                            .position(|t| *t == self.prefs.theme)
                            .unwrap_or(0);
                        let following = themes[(index + 1) % themes.len()];
                        if status_item(ui, icons::APPEARANCE, self.prefs.theme.label(), p)
                            .on_hover_text(fill(t().cmd_theme, &[&following.label()]))
                            .clicked()
                        {
                            next_theme = Some(following);
                        }
                        if let Some(time) = &self.last_saved {
                            ui.label(small(fill(t().status_saved, &[time])));
                            ui.label(icon(icons::SAVED, 12.0, p.success));
                        }
                    });
                });
            });
        if let Some(theme) = next_theme {
            self.set_theme(ui.ctx(), theme);
        }
        if let Some(language) = next_language {
            self.set_language(ui.ctx(), language);
        }
    }

    pub(super) fn side_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let mut expanded = !self.sidebar_hidden;
        egui::Panel::left("projects")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.line))
                    .inner_margin(Margin::symmetric(12, 14)),
            )
            // Slides in and out rather than appearing all at once.
            .show_collapsible(ui, &mut expanded, |ui| self.side_panel_contents(ui));
        self.sidebar_hidden = !expanded;
    }

    pub(super) fn side_panel_contents(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        brand(ui, p);
        ui.add_space(14.0);

        let due_count = self.today_items().len();
        let today_active = self.view == View::Today;
        let today = Frame::new()
            .fill(if today_active {
                p.sidebar_active
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if today_active && !p.dark {
                Stroke::new(1.0, p.line)
            } else {
                Stroke::NONE
            })
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    let width = ui.available_width();
                    let mut button = Button::new((
                        icon(icons::TODAY, 15.0, p.text_secondary),
                        RichText::new(t().today).size(13.0).color(p.ink),
                    ))
                    .frame(false)
                    .min_size(vec2(width, 28.0));
                    if due_count > 0 {
                        button = button.right_text(
                            RichText::new(due_count.to_string())
                                .font(semibold(11.0))
                                .color(p.danger),
                        );
                    }
                    ui.add(button).on_hover_text(t().today_hint).clicked()
                })
                .inner
            });
        if today.inner {
            self.view = View::Today;
            self.selected = None;
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, t().projects, p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // The icon font has no plain "+"; its plus icon is the one.
                if quiet_icon(ui, icons::PLUS, p)
                    .on_hover_text(t().new_project)
                    .clicked()
                {
                    self.dialog = Dialog::NewProject {
                        name: String::new(),
                    };
                }
            });
        });
        ui.add_space(2.0);
        let projects: Vec<(u64, String, usize, bool)> = self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
            .map(|project| {
                (
                    project.id,
                    project.name.clone(),
                    Board::card_count(project),
                    self.view == View::Board && self.board.active_project_id == Some(project.id),
                )
            })
            .collect();
        let footer = 0.0;
        let list_height = (ui.available_height() - footer).max(48.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), list_height),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_min_height(list_height);
                ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if projects.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            ui.label(RichText::new(t().no_projects).color(p.text_secondary));
                        });
                    }
                    for (id, name, count, active) in projects {
                        self.project_row(ui, id, &name, count, active);
                    }
                    // Also at the foot of the list, where people look for it.
                    let add = ui.add(
                        Button::new((
                            icon(icons::PLUS, 13.0, p.text_secondary),
                            RichText::new(t().new_project).color(p.text_secondary),
                        ))
                        .frame_when_inactive(false)
                        .stroke(Stroke::NONE)
                        .min_size(vec2(ui.available_width(), 30.0)),
                    );
                    if add.clicked() {
                        self.open_new_project();
                    }
                    self.template_rows(ui);
                    self.card_template_rows(ui);
                    self.saved_search_rows(ui);
                });
            },
        );
    }

    /// Saved searches under the projects; a click runs the search on the
    /// open project.
    pub(super) fn saved_search_rows(&mut self, ui: &mut egui::Ui) {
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
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            let hovered = response.hovered();
            if active || hovered {
                ui.painter()
                    .rect_filled(rect, 6, if active { p.sidebar_active } else { p.hover });
            }
            ui.painter().text(
                rect.left_center() + vec2(14.0, 0.0),
                egui::Align2::CENTER_CENTER,
                icons::BOOKMARK,
                icons::font(13.0),
                p.text_secondary,
            );
            let name = ui.painter().layout(
                saved.name.clone(),
                egui::FontId::proportional(13.0),
                p.ink,
                rect.width() - 64.0,
            );
            ui.painter()
                .with_clip_rect(rect.shrink2(vec2(30.0, 0.0)))
                .galley(pos2(rect.left() + 30.0, rect.center().y - 9.0), name, p.ink);
            let response = response
                .on_hover_text(&saved.query)
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            // A small remove button on the right while the row is hovered.
            let close =
                Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), vec2(22.0, 22.0));
            let close_response = ui.interact(
                close,
                Id::unique(("saved-search-remove", index)),
                Sense::click(),
            );
            if hovered || close_response.hovered() {
                ui.painter().text(
                    close.center(),
                    egui::Align2::CENTER_CENTER,
                    icons::CLOSE,
                    icons::font(12.0),
                    if close_response.hovered() {
                        p.danger
                    } else {
                        p.text_tertiary
                    },
                );
            }
            if close_response.on_hover_text(t().remove_saved).clicked() {
                remove = Some(index);
            } else if response.clicked() {
                run = Some(saved.query.clone());
            }
        }
        if let Some(index) = remove
            && self.board.remove_saved_search(index)
        {
            self.touch();
        }
        if let Some(query) = run {
            self.view = View::Board;
            self.filter.text = query;
        }
    }

    pub(super) fn project_row(
        &mut self,
        ui: &mut egui::Ui,
        id: u64,
        name: &str,
        count: usize,
        active: bool,
    ) {
        let p = self.palette;
        let color = self
            .board
            .projects
            .get(&id)
            .map(project_color)
            .unwrap_or(p.text_tertiary);
        let hover_id = Id::unique(("project-row-hover", id));
        let hovered = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hover_id))
            .unwrap_or(false);
        let row = Frame::new()
            .fill(if active {
                p.sidebar_active
            } else if hovered {
                p.hover
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if active && !p.dark {
                Stroke::new(1.0, p.line)
            } else {
                Stroke::NONE
            })
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 2));
        let response = row
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    crate::widgets::project_swatch(ui, color, 10.0, 26.0);
                    let name_width = (ui.available_width() - 32.0).max(40.0);
                    let text = if active {
                        RichText::new(name).font(medium(13.0)).color(p.ink)
                    } else {
                        RichText::new(name).size(13.0).color(p.ink)
                    };
                    let button = Button::new(text)
                        .right_text(
                            RichText::new(count.to_string())
                                .size(12.0)
                                .color(p.text_tertiary),
                        )
                        .truncate()
                        .frame(false)
                        .min_size(vec2(name_width, 28.0));
                    let clicked = ui
                        .allocate_ui(vec2(name_width, 28.0), |ui| {
                            ui.set_max_width(name_width);
                            ui.add(button).on_hover_text(name).clicked()
                        })
                        .inner;
                    if clicked {
                        self.open_project(id);
                    }
                    if active || hovered {
                        overflow_menu(ui, p, |ui| {
                            if ui.button(t().project_settings).clicked() {
                                self.open_project_settings(id);
                                ui.close();
                            }
                            if ui.button(t().rename).clicked() {
                                self.dialog = Dialog::RenameProject {
                                    id,
                                    name: name.to_owned(),
                                };
                                ui.close();
                            }
                            if ui.button(t().save_as_template).clicked() {
                                self.dialog = Dialog::SaveTemplate {
                                    id,
                                    name: name.to_owned(),
                                };
                                ui.close();
                            }
                            ui.separator();
                            if danger_menu_item(ui, t().delete_project_menu, p).clicked() {
                                self.dialog = Dialog::DeleteProject { id };
                                ui.close();
                            }
                        });
                    }
                });
            })
            .response;
        let now_hovered = ui.rect_contains_pointer(response.rect);
        ui.ctx().data_mut(|d| d.insert_temp(hover_id, now_hovered));
    }
}

/// A square icon button in the ribbon, filled when its view is showing.
pub(super) fn ribbon_button(
    ui: &mut egui::Ui,
    glyph: &str,
    tooltip: &str,
    active: bool,
    p: Palette,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let fill = if active {
        p.sidebar_active
    } else if response.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 7.0, fill);
    if active && !p.dark {
        ui.painter().rect_stroke(
            rect,
            7.0,
            Stroke::new(1.0, p.line),
            egui::StrokeKind::Inside,
        );
    }
    let color = if active || response.hovered() {
        p.ink
    } else {
        p.text_secondary
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(17.0),
        color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// A clickable bit of the status bar: an icon and a short word.
pub(super) fn status_item(
    ui: &mut egui::Ui,
    glyph: &str,
    text: &str,
    p: Palette,
) -> egui::Response {
    ui.add(
        Button::new((
            icon(glyph, 12.0, p.text_tertiary),
            RichText::new(text).size(11.5).color(p.text_secondary),
        ))
        .frame_when_inactive(false)
        .stroke(Stroke::NONE)
        .corner_radius(4)
        .min_size(vec2(0.0, 20.0)),
    )
}

/// A steady color per project, used for the small dot in the sidebar.
pub(super) fn project_color(project: &crate::model::Project) -> Color32 {
    label_color(project.color_index())
}
