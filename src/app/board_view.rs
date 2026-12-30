//! The open project as lists of cards: the header with its tabs, search
//! and menus, the lists, the cards, and dragging cards between them.

use super::chrome::project_color;
use super::list_view::tick_box;
use super::*;

impl LevhaApp {
    pub(super) fn board_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let ground = self
            .board
            .active()
            .map(|project| project.ground)
            .unwrap_or(0);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.background(ground))
                    .inner_margin(Margin {
                        left: 24,
                        right: 0,
                        top: 12,
                        bottom: 12,
                    }),
            )
            .show(ui, |ui| {
                let Some(project_id) = self.board.active_project_id else {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                };
                if !self.board.projects.contains_key(&project_id) {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                }
                self.project_header(ui, project_id);
                // Undo in the header may have taken the project away; the
                // next frame shows the one open now.
                if !self.board.projects.contains_key(&project_id) {
                    ui.ctx().request_repaint();
                    return;
                }
                match self.board_mode {
                    BoardMode::Lists => self.columns(ui, project_id),
                    BoardMode::Calendar => self.calendar(ui, project_id),
                    BoardMode::Timeline => self.timeline(ui, project_id),
                    BoardMode::Table => self.table(ui, project_id),
                    BoardMode::Summary => self.summary(ui, project_id),
                }
            });
    }

    /// Two rows: which project and what to do with it, then how it is shown
    /// and what to look for in it.
    pub(super) fn project_header(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let name = project.name.clone();
        let sample = project.sample;
        let color = project_color(project);
        // Done once the header is drawn: it needs the project until then.
        let (mut undo, mut redo) = (false, false);
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            crate::widgets::project_swatch(ui, color, 13.0, 32.0);
            // The buttons go first, so the name gets exactly what is left.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.add_space(24.0);
                overflow_menu(ui, p, t().project_menu, |ui| {
                    self.project_menu(ui, project_id, false);
                });
                let can_redo = self.history.can_redo();
                let can_undo = self.history.can_undo();
                if ui
                    .add_enabled_ui(can_redo, |ui| quiet_icon(ui, icons::REDO, p))
                    .inner
                    .on_hover_text(t().redo_menu)
                    .clicked()
                {
                    redo = true;
                }
                if ui
                    .add_enabled_ui(can_undo, |ui| quiet_icon(ui, icons::UNDO, p))
                    .inner
                    .on_hover_text(t().undo_menu)
                    .clicked()
                {
                    undo = true;
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let title = Button::new(RichText::new(&name).font(semibold(17.0)).color(p.ink))
                        .frame(false)
                        .truncate();
                    if ui.add(title).on_hover_text(t().rename_hint).clicked() {
                        self.dialog = Dialog::RenameProject {
                            id: project_id,
                            name: name.clone(),
                        };
                    }
                });
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            self.view_tabs(ui);
            // The summary counts the whole project, so nothing to search there.
            if self.board_mode != BoardMode::Summary {
                self.search_and_filter(ui, project_id);
            }
        });
        if sample {
            ui.add_space(6.0);
            let mut dismiss = false;
            Frame::new()
                .fill(p.chip)
                .corner_radius(6)
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(t().sample_tip)
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        dismiss = ui
                            .add(
                                Button::new(
                                    RichText::new(t().got_it)
                                        .font(medium(12.0))
                                        .underline()
                                        .color(p.ink),
                                )
                                .frame(false),
                            )
                            .clicked();
                    });
                });
            if dismiss && self.board.dismiss_sample(project_id) {
                self.touch();
            }
        }
        ui.add_space(12.0);
        if undo {
            self.undo(ui.ctx());
        } else if redo {
            self.redo(ui.ctx());
        }
    }

    /// Board, Calendar, Table and Summary, in words where they fit.
    fn view_tabs(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let tabs = [
            (BoardMode::Lists, icons::BOARD, t().ribbon_board),
            (BoardMode::Calendar, icons::CALENDAR, t().calendar),
            (BoardMode::Timeline, icons::TIMELINE, t().timeline),
            (BoardMode::Table, icons::TABLE, t().table),
            (BoardMode::Summary, icons::CHART, t().summary),
        ];
        let words: f32 = tabs
            .iter()
            .map(|(_, _, text)| {
                let font = medium(13.0);
                let galley = ui.painter().layout_no_wrap((*text).to_owned(), font, p.ink);
                galley.size().x + 44.0
            })
            .sum();
        // Beside them stand the search box and the filter button.
        let icons_only = words + 350.0 > ui.available_width();
        for (mode, glyph, text) in tabs {
            let on = self.board_mode == mode;
            let color = if on { p.ink } else { p.text_secondary };
            let button = if icons_only {
                Button::new(icon(glyph, 15.0, color))
            } else {
                Button::new((
                    icon(glyph, 14.0, color),
                    RichText::new(text).font(medium(13.0)).color(color),
                ))
            };
            let button = button
                .corner_radius(6)
                .stroke(if on {
                    Stroke::new(1.0, p.line_strong)
                } else {
                    Stroke::NONE
                })
                .frame_when_inactive(on)
                .fill(if on { p.card } else { Color32::TRANSPARENT })
                .min_size(vec2(32.0, 30.0));
            let mut tab = ui.add(button);
            if icons_only {
                tab = tab.on_hover_text(text);
            }
            if tab.clicked() && !on {
                self.board_mode = mode;
                // Picks act on the lists; elsewhere they'd be invisible.
                self.picked.clear();
            }
        }
    }

    fn search_and_filter(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let labels = self.board.projects[&project_id].labels.clone();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_space(20.0);
            let choices = self.filter.choice_count();
            let filter_text = if choices > 0 {
                fill(t().filter_count, &[&choices])
            } else {
                t().filter.to_owned()
            };
            let filter_button = outline_icon_button(ui, icons::FILTER, &filter_text, p);
            egui::Popup::from_toggle_button_response(&filter_button)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .align(egui::RectAlign::BOTTOM_END)
                .width(240.0)
                .show(|ui| self.filter_popup(ui, &labels));

            // One box of a fixed width: nothing moves while typing.
            let width = (ui.available_width() - 8.0).clamp(120.0, 260.0);
            let active = self.filter.is_active();
            let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
            let box_id = ui.scope_id().with("board-search-box");
            let focused = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(box_id))
                .unwrap_or(false);
            ui.painter().rect(
                rect,
                6,
                p.field,
                if focused {
                    Stroke::new(1.5, p.focus)
                } else {
                    Stroke::new(1.0, p.line_strong)
                },
                egui::StrokeKind::Inside,
            );
            let mut inner = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect.shrink2(vec2(8.0, 0.0)))
                    .layout(Layout::left_to_right(Align::Center)),
            );
            inner.spacing_mut().item_spacing.x = 4.0;
            inner.label(icon(icons::SEARCH, 14.0, p.text_tertiary));
            let buttons = if active { 56.0 } else { 0.0 };
            // Recognised terms such as "label:urgent" are coloured as typed.
            let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _wrap: f32| {
                let job = search_job(text.as_str(), p);
                ui.fonts_mut(|fonts| fonts.layout_job(job))
            };
            let search = inner
                .add(
                    TextEdit::singleline(&mut self.filter.text)
                        .id_salt("board-search")
                        .hint_text(t().search_hint)
                        .desired_width(inner.available_width() - buttons)
                        .clip_text(true)
                        .min_size(vec2(0.0, 30.0))
                        .align(egui::Align2::LEFT_CENTER)
                        .frame(Frame::NONE)
                        .layouter(&mut layouter),
                )
                .on_hover_text(t().search_help);
            if self.focus_search {
                search.request_focus();
                self.focus_search = false;
            }
            let has_focus = search.has_focus();
            ui.ctx().data_mut(|d| d.insert_temp(box_id, has_focus));
            // Escape empties the box as it leaves it.
            if search.lost_focus() && ui.input(|input| input.key_pressed(Key::Escape)) {
                self.filter.text.clear();
            }
            if active {
                inner.spacing_mut().item_spacing.x = 0.0;
                if small_icon(&mut inner, icons::BOOKMARK_ADD, p)
                    .on_hover_text(t().save_search)
                    .clicked()
                {
                    let query = self.filter.as_query(&labels);
                    self.dialog = Dialog::SaveSearch {
                        name: query.clone(),
                        query,
                    };
                }
                if small_icon(&mut inner, icons::CLOSE, p)
                    .on_hover_text(t().clear_search)
                    .clicked()
                {
                    self.filter.clear();
                }
            }
        });
    }

    pub(super) fn filter_popup(&mut self, ui: &mut egui::Ui, labels: &[Label]) {
        let p = self.palette;
        ui.set_width(240.0);
        ui.horizontal(|ui| {
            overline(ui, t().due_date, p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let on = self.filter.choice_count() > 0;
                let clear = Button::new(
                    RichText::new(t().clear_filter)
                        .size(12.0)
                        .color(p.text_secondary),
                )
                .frame(false);
                if on && ui.add(clear).clicked() {
                    let text = std::mem::take(&mut self.filter.text);
                    self.filter.clear();
                    self.filter.text = text;
                }
            });
        });
        let filter = &mut self.filter;
        for (due, undated, text) in [
            (None, false, t().all),
            (Some(DueState::Overdue), false, t().overdue_cards),
            (Some(DueState::Soon), false, t().due_today_or_tomorrow),
            (Some(DueState::Done), false, t().done_cards),
            (None, true, t().filter_no_date),
        ] {
            let on = filter.due == due && filter.undated == undated;
            if ui.radio(on, text).clicked() {
                filter.due = due;
                filter.undated = undated;
            }
        }
        ui.add_space(6.0);
        overline(ui, t().label, p);
        // Clear of the window's bottom edge, however many labels there are.
        ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for label in labels {
                let on = filter.labels.contains(&label.id);
                if label_row(ui, label, Some(on), p).clicked() {
                    filter.unlabelled = false;
                    if on {
                        filter.labels.retain(|id| *id != label.id);
                    } else {
                        filter.labels.push(label.id);
                    }
                }
            }
            let none = Label {
                id: 0,
                name: t().filter_no_label.to_owned(),
                color: 9,
            };
            if label_row(ui, &none, Some(filter.unlabelled), p).clicked() {
                filter.unlabelled = !filter.unlabelled;
                filter.labels.clear();
            }
        });
    }

    pub(super) fn columns(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let labels = project.labels.clone();
        let order = project.column_order.clone();
        let filtering = self.filter.is_active();
        let lists: Vec<(u64, String)> = order
            .iter()
            .filter_map(|id| project.columns.get(id).map(|c| (c.id, c.title.clone())))
            .collect();
        let views: Vec<ColumnView> = order
            .iter()
            .enumerate()
            .filter_map(|(index, column_id)| {
                let column = project.columns.get(column_id)?;
                let context = crate::filter::Context {
                    labels: &project.labels,
                    list: &column.title,
                };
                let cards = column
                    .card_ids
                    .iter()
                    .filter_map(|card_id| project.cards.get(card_id))
                    .filter(|card| !filtering || self.filter.matches(card, self.today, context))
                    .cloned()
                    .collect();
                Some(ColumnView {
                    id: column.id,
                    title: column.title.clone(),
                    total: column.card_ids.len(),
                    index,
                    cards,
                    collapsed: column.collapsed,
                    limit: column.limit,
                    over_limit: column.over_limit(),
                    can_move_left: index > 0,
                    can_move_right: index + 1 < order.len(),
                    can_delete: order.len() > 1,
                })
            })
            .collect();

        let slot_id = Id::unique("drop-slot");
        let dragging =
            egui::DragAndDrop::payload::<CardDrag>(ui.ctx()).map(|payload| payload.card_id);
        let slot: Option<DropSlot> = if dragging.is_some() {
            ui.ctx().data(|d| d.get_temp(slot_id)).flatten()
        } else {
            None
        };
        let mut next_slot = None;
        let mut actions = Vec::new();
        let height = ui.available_height().max(240.0);
        // Off the lists, the wheel moves the board sideways.
        let lists_id = Id::unique("list-areas");
        let areas: Vec<Rect> = ui.ctx().data(|d| d.get_temp(lists_id)).unwrap_or_default();
        let on_list = ui
            .ctx()
            .pointer_hover_pos()
            .is_some_and(|pos| areas.iter().any(|area| area.contains(pos)));
        let mut areas = Vec::new();
        // Where each list stands, for a list dragged by its header.
        let mut stands: Vec<(u64, Rect)> = Vec::new();
        let carried = egui::DragAndDrop::payload::<ListDrag>(ui.ctx()).map(|payload| payload.0);
        ui.style_mut().always_scroll_the_only_direction = !on_list;
        ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if dragging.is_some() || carried.is_some() {
                    edge_scroll(ui, true);
                }
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    for column in &views {
                        let left = ui.cursor().left();
                        if column.collapsed {
                            self.collapsed_column_ui(ui, column, &mut actions);
                        } else {
                            let drag = DragState {
                                dragging,
                                slot: slot.filter(|slot| slot.column_id == column.id),
                            };
                            let area = self.column_ui(
                                ui,
                                column,
                                (&labels, &lists),
                                height,
                                drag,
                                &mut next_slot,
                                &mut actions,
                            );
                            areas.push(area);
                        }
                        let right = ui.cursor().left() - ui.spacing().item_spacing.x;
                        let stand = Rect::from_x_y_ranges(left..=right, ui.max_rect().y_range());
                        stands.push((column.id, stand));
                    }
                    self.add_list_ui(ui, project_id, views.len());
                    ui.add_space(8.0);
                });
                let Some(list) = carried else {
                    return;
                };
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                let Some(pointer) = ui.ctx().pointer_interact_pos() else {
                    return;
                };
                let gap = stands
                    .iter()
                    .position(|(_, stand)| pointer.x < stand.center().x)
                    .unwrap_or(stands.len());
                let from = stands.iter().position(|(id, _)| *id == list);
                if let Some((_, stand)) = from.map(|from| &stands[from]) {
                    ui.painter()
                        .rect_filled(*stand, 12, p.board.gamma_multiply(0.55));
                }
                let x = match stands.get(gap) {
                    Some((_, stand)) => stand.left() - 8.0,
                    None => stands.last().map_or(0.0, |(_, stand)| stand.right() + 8.0),
                };
                let line = Stroke::new(3.0, p.focus);
                ui.painter().vline(x, ui.max_rect().y_range(), line);
                if ui.input(|input| input.pointer.any_released()) {
                    egui::DragAndDrop::clear_payload(ui.ctx());
                    if let Some(from) = from {
                        let to = gap - usize::from(from < gap);
                        actions.push(BoardAction::PlaceColumn(list, to));
                    }
                }
            });
        ui.ctx().data_mut(|d| {
            d.insert_temp::<Option<DropSlot>>(slot_id, next_slot);
            d.insert_temp(lists_id, areas);
        });

        for action in actions {
            match action {
                BoardAction::InsertColumn(index) => {
                    if order.len() >= MAX_COLUMNS {
                        self.note(ui.ctx(), t().too_many_lists);
                    } else {
                        self.dialog = Dialog::NewColumn {
                            index,
                            name: String::new(),
                        };
                    }
                }
                BoardAction::RenameColumn(id, name) => {
                    self.dialog = Dialog::RenameColumn { id, name };
                }
                BoardAction::DeleteColumn(id) => self.dialog = Dialog::DeleteColumn { id },
                BoardAction::ShiftColumn(id, direction) => {
                    if self.board.shift_column(project_id, id, direction) {
                        self.touch();
                    }
                }
                BoardAction::PlaceColumn(id, index) => {
                    if self.board.place_column(project_id, id, index) {
                        self.touch();
                    }
                }
                BoardAction::SortColumn(id, by) => {
                    if self.board.sort_column(project_id, id, by) {
                        self.touch();
                        self.note_undo(ui.ctx(), t().list_sorted);
                    }
                }
                BoardAction::Collapse(id, collapsed) => {
                    if self.board.set_collapsed(project_id, id, collapsed) {
                        self.touch();
                    }
                }
                BoardAction::Limit(id) => {
                    let current = self.board.projects[&project_id]
                        .columns
                        .get(&id)
                        .and_then(|column| column.limit)
                        .map(|limit| limit.to_string())
                        .unwrap_or_default();
                    self.dialog = Dialog::ListLimit { id, value: current };
                }
                BoardAction::ArchiveAll(id) => {
                    let count = self.board.archive_column_cards(project_id, id);
                    if count > 0 {
                        self.touch();
                        self.note_undo(ui.ctx(), fill(t().cards_archived, &[&count]));
                    }
                }
                BoardAction::PlaceCard(card_id, to_column, index) => {
                    // The place was counted among the cards showing.
                    let index = views
                        .iter()
                        .find(|view| view.id == to_column && filtering)
                        .and_then(|view| {
                            let shown: Vec<u64> = view.cards.iter().map(|card| card.id).collect();
                            self.place_among_shown(to_column, card_id, &shown, index)
                        })
                        .unwrap_or(if filtering { usize::MAX } else { index });
                    if self.picked.len() > 1 && self.picked.contains(&card_id) {
                        // Dragging one picked card takes the others along.
                        let ids: Vec<u64> = self.picked.iter().copied().collect();
                        if self
                            .board
                            .move_cards(project_id, &ids, card_id, to_column, index)
                            > 0
                        {
                            self.touch();
                        }
                    } else if self.board.place_card(project_id, card_id, to_column, index) {
                        self.touch();
                    }
                    self.selected = Some(card_id);
                }
                BoardAction::OpenCard(card_id) => {
                    self.picked.clear();
                    self.open_card(card_id);
                }
                BoardAction::Card(card_id, command) => {
                    self.run_card_command(ui.ctx(), project_id, card_id, command);
                }
                BoardAction::NewCard(column_id) => self.open_composer(column_id),
                BoardAction::FromTemplate(column_id, index) => {
                    self.apply_card_template(ui.ctx(), index, Some(column_id));
                }
                BoardAction::TogglePick(card_id) => self.toggle_pick(card_id),
                BoardAction::PickRange(card_id) => self.pick_range(project_id, card_id),
            }
        }
    }

    /// A folded list: a narrow strip with the title on its side.
    /// Clicking opens it again; a card dropped on it goes to the end.
    pub(super) fn collapsed_column_ui(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        let height = ui.available_height().min(320.0);
        let (rect, response) =
            ui.allocate_exact_size(vec2(COLLAPSED_WIDTH, height), Sense::click());
        let dropping = response.dnd_hover_payload::<CardDrag>().is_some();
        let fill = if response.hovered() || dropping {
            mix(p.column, p.ink, 0.05)
        } else {
            p.column
        };
        ui.painter().rect_filled(rect, 12.0, fill);
        if dropping {
            ui.painter().rect_stroke(
                rect,
                12.0,
                Stroke::new(1.5, p.line_strong),
                egui::StrokeKind::Inside,
            );
        }
        let count = column.total.to_string();
        let count_galley = ui
            .painter()
            .layout_no_wrap(count, semibold(11.0), p.text_secondary);
        ui.painter().galley(
            pos2(
                rect.center().x - count_galley.size().x / 2.0,
                rect.top() + 12.0,
            ),
            count_galley,
            p.text_secondary,
        );
        let title = ui
            .painter()
            .layout_no_wrap(column.title.clone(), semibold(13.0), p.ink);
        // A quarter turn clockwise; the text then grows to the left of `pos`.
        let pos = pos2(rect.center().x + title.size().y / 2.0, rect.top() + 34.0);
        ui.painter().add(
            egui::epaint::TextShape::new(pos, title, p.ink).with_angle(std::f32::consts::FRAC_PI_2),
        );
        if let Some(payload) = response.dnd_release_payload::<CardDrag>() {
            actions.push(BoardAction::PlaceCard(
                payload.card_id,
                column.id,
                usize::MAX,
            ));
        }
        response.context_menu(|ui| self.list_menu(ui, column, actions));
        if response.on_hover_text(t().expand_list).clicked() {
            actions.push(BoardAction::Collapse(column.id, false));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn column_ui(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        (labels, lists): (&[Label], &[(u64, String)]),
        height: f32,
        drag: DragState,
        next_slot: &mut Option<DropSlot>,
        actions: &mut Vec<BoardAction>,
    ) -> Rect {
        let p = self.palette;
        let frame = Frame::new()
            .fill(p.column)
            .corner_radius(12)
            .inner_margin(Margin {
                left: 8,
                right: 8,
                top: 4,
                bottom: 6,
            });
        // Card middles with the drop slot taken out, to place the next slot.
        let mut middles: Vec<f32> = Vec::new();
        ui.allocate_ui_with_layout(
            vec2(self.prefs.list_width(), height),
            Layout::top_down(Align::Min),
            |ui| {
                let list = frame.show(ui, |ui| {
                    ui.set_width(self.prefs.list_width() - 16.0);
                    self.column_header(ui, column, actions);
                    let composer_open = self
                        .composer
                        .as_ref()
                        .is_some_and(|composer| composer.column_id == column.id);
                    let footer = if composer_open { 112.0 } else { 40.0 };
                    let list_max = (ui.available_height() - footer).max(60.0);
                    ui.scope(|ui| {
                        ui.set_width(self.prefs.list_width() - 16.0);
                        ui.set_min_height(if column.cards.is_empty() { 24.0 } else { 2.0 });
                        ScrollArea::vertical()
                            .id_salt(("cards", column.id))
                            .max_height(list_max)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                if drag.dragging.is_some() {
                                    edge_scroll(ui, false);
                                }
                                let spacing = 8.0;
                                ui.spacing_mut().item_spacing.y = spacing;
                                ui.add_space(2.0);
                                let mut shift = 0.0;
                                let mut visible = 0;
                                for card in &column.cards {
                                    if drag.dragging == Some(card.id) {
                                        // Drawn off the layout, so its old place closes up.
                                        self.card_ui(
                                            ui, card, labels, lists, column.id, true, actions,
                                        );
                                        continue;
                                    }
                                    if let Some(slot) = drag.slot
                                        && slot.index == visible
                                    {
                                        drop_slot(ui, slot.height, p);
                                        shift = slot.height + spacing;
                                    }
                                    // A card well outside the visible part of the list
                                    // only takes up its height from last time, so a
                                    // list of thousands costs no more than a screenful.
                                    let known = ui.ctx().data(|d| {
                                        d.get_temp::<f32>(Id::unique(("card-height", card.id)))
                                    });
                                    if let Some(height) = known
                                        && self.selected != Some(card.id)
                                    {
                                        let top = ui.cursor().top();
                                        let view = ui.clip_rect().expand(OFFSCREEN_MARGIN);
                                        if top > view.bottom() || top + height < view.top() {
                                            let (rect, _) = ui.allocate_exact_size(
                                                vec2(ui.available_width(), height),
                                                Sense::hover(),
                                            );
                                            middles.push(rect.center().y - shift);
                                            visible += 1;
                                            continue;
                                        }
                                    }
                                    // Picked cards that travel with the dragged one.
                                    let along =
                                        drag.dragging.is_some_and(|id| self.picked.contains(&id))
                                            && self.picked.contains(&card.id);
                                    let rect = ui
                                        .scope(|ui| {
                                            if along {
                                                ui.multiply_opacity(0.4);
                                            }
                                            self.card_ui(
                                                ui, card, labels, lists, column.id, false, actions,
                                            )
                                        })
                                        .inner;
                                    middles.push(rect.center().y - shift);
                                    visible += 1;
                                }
                                if let Some(slot) = drag.slot
                                    && slot.index >= visible
                                {
                                    drop_slot(ui, slot.height, p);
                                } else if column.cards.is_empty() {
                                    // An empty list says so, instead of a blank gap.
                                    ui.add_space(4.0);
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            RichText::new(if column.total > 0 {
                                                t().no_match_in_list
                                            } else {
                                                t().empty_list
                                            })
                                            .size(12.0)
                                            .color(p.text_tertiary),
                                        );
                                    });
                                    ui.add_space(4.0);
                                }
                            });
                    });
                    ui.add_space(2.0);
                    self.composer_ui(ui, column.id);
                });
                // The whole height below the list takes a dropped card too.
                let area = list.response.rect;
                let zone = Rect::from_min_size(area.min, vec2(area.width(), height))
                    // Not the part scrolled away under the sidebar.
                    .intersect(ui.clip_rect());
                if let Some(card_id) = drag.dragging {
                    let pointer = ui.ctx().pointer_hover_pos();
                    if let Some(pos) = pointer
                        && zone.contains(pos)
                    {
                        let index = middles.iter().filter(|middle| **middle < pos.y).count();
                        let height = ui
                            .ctx()
                            .data(|d| d.get_temp::<f32>(Id::unique(("card-height", card_id))))
                            .unwrap_or(60.0);
                        *next_slot = Some(DropSlot {
                            column_id: column.id,
                            index,
                            height,
                        });
                    }
                }
                let released = ui.input(|input| {
                    input.pointer.any_released()
                        && input
                            .pointer
                            .interact_pos()
                            .is_some_and(|pos| zone.contains(pos))
                });
                if released
                    && let Some(payload) = egui::DragAndDrop::take_payload::<CardDrag>(ui.ctx())
                {
                    let index = next_slot
                        .filter(|slot| slot.column_id == column.id)
                        .map(|slot| slot.index)
                        .unwrap_or(usize::MAX);
                    actions.push(BoardAction::PlaceCard(payload.card_id, column.id, index));
                }
                area
            },
        )
        .inner
    }

    pub(super) fn column_header(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        let shown = column.cards.len();
        let count = match column.limit {
            // While searching, how many of the cards are showing.
            _ if shown != column.total => format!("{shown} · {}", column.total),
            Some(limit) => format!("{} / {limit}", column.total),
            None => column.total.to_string(),
        };
        let width = self.prefs.list_width() - 16.0;
        let header = ui.allocate_ui_with_layout(
            vec2(width, 36.0),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.set_min_size(vec2(width, 36.0));
                overflow_menu(ui, p, t().list_menu, |ui| {
                    self.list_menu(ui, column, actions);
                });
                if column.over_limit {
                    count_pill(ui, &count, p.danger, p.danger_bg);
                } else {
                    count_pill(ui, &count, p.text_secondary, mix(p.column, p.ink, 0.07));
                }
                // The title gets what is left.
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space(4.0);
                    let title = Button::new(
                        RichText::new(&column.title)
                            .font(semibold(13.0))
                            .color(p.ink),
                    )
                    .frame(false)
                    .truncate();
                    let hint = format!("{}\n{}", column.title, t().rename_hint);
                    if ui.add(title).on_hover_text(hint).clicked() {
                        actions.push(BoardAction::RenameColumn(column.id, column.title.clone()));
                    }
                });
            },
        );
        let header = header.response.interact(Sense::click_and_drag());
        header.dnd_set_drag_payload(ListDrag(column.id));
        header.context_menu(|ui| self.list_menu(ui, column, actions));
    }

    /// What can be done with a list, from its ⋯ or a right-click.
    fn list_menu(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        ui.set_min_width(200.0);
        let mut row = |ui: &mut egui::Ui, on: bool, text: &str, action: BoardAction| {
            if ui.add_enabled(on, Button::new(text)).clicked() {
                actions.push(action);
                ui.close();
            }
        };
        if column.collapsed {
            let open = BoardAction::Collapse(column.id, false);
            row(ui, true, t().expand_list, open);
        } else {
            row(ui, true, t().add_card, BoardAction::NewCard(column.id));
        }
        if !self.board.card_templates.is_empty() {
            let chosen = ui
                .menu_button(t().add_from_template, |ui| self.card_template_menu(ui))
                .inner
                .flatten();
            if let Some(index) = chosen {
                actions.push(BoardAction::FromTemplate(column.id, index));
                ui.close();
            }
        }
        let mut row = |ui: &mut egui::Ui, on: bool, text: &str, action: BoardAction| {
            if ui.add_enabled(on, Button::new(text)).clicked() {
                actions.push(action);
                ui.close();
            }
        };
        ui.separator();
        let rename = BoardAction::RenameColumn(column.id, column.title.clone());
        row(ui, true, t().rename, rename);
        row(ui, true, t().card_limit_menu, BoardAction::Limit(column.id));
        if !column.collapsed {
            let fold = BoardAction::Collapse(column.id, true);
            row(ui, true, t().collapse_list, fold);
        }
        ui.separator();
        let (left, right) = (column.can_move_left, column.can_move_right);
        row(
            ui,
            left,
            t().move_left,
            BoardAction::ShiftColumn(column.id, -1),
        );
        row(
            ui,
            right,
            t().move_right,
            BoardAction::ShiftColumn(column.id, 1),
        );
        ui.add_enabled_ui(column.total > 1, |ui| {
            ui.menu_button(t().sort_list, |ui| {
                ui.set_min_width(170.0);
                for (text, order) in t().sort_choices.iter().zip(CardOrder::ALL) {
                    if ui.button(*text).clicked() {
                        actions.push(BoardAction::SortColumn(column.id, order));
                        ui.close();
                    }
                }
            });
        });
        let mut row = |ui: &mut egui::Ui, on: bool, text: &str, action: BoardAction| {
            if ui.add_enabled(on, Button::new(text)).clicked() {
                actions.push(action);
                ui.close();
            }
        };
        let insert = BoardAction::InsertColumn(column.index + 1);
        row(ui, true, t().add_list_right, insert);
        ui.separator();
        let all = BoardAction::ArchiveAll(column.id);
        row(ui, column.total > 0, t().archive_all, all);
        if column.can_delete && danger_menu_item(ui, t().delete_list_menu, p).clicked() {
            actions.push(BoardAction::DeleteColumn(column.id));
            ui.close();
        }
    }

    /// Draws one card and returns its rectangle. A card being dragged is drawn
    /// off the layout, so the list closes up behind it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn card_ui(
        &self,
        ui: &mut egui::Ui,
        card: &Card,
        labels: &[Label],
        lists: &[(u64, String)],
        list: u64,
        lifted: bool,
        actions: &mut Vec<BoardAction>,
    ) -> Rect {
        let p = self.palette;
        let drag_id = Id::unique(("card", card.id));
        let hover_id = drag_id.with("hover");
        let hovered = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hover_id))
            .unwrap_or(false);
        let selected = self.selected == Some(card.id) || self.picked.contains(&card.id);
        let (offset, blur, alpha) = match (lifted, hovered) {
            (true, _) => (10, 28, if p.dark { 160 } else { 46 }),
            (false, true) => (2, 6, if p.dark { 110 } else { 18 }),
            _ => (1, 2, if p.dark { 90 } else { 10 }),
        };
        let stroke = if hovered {
            Stroke::new(1.0, p.line_strong)
        } else {
            Stroke::new(1.0, p.line)
        };
        let (margin_x, margin_y) = if self.prefs.compact {
            (10, 6)
        } else {
            (12, 10)
        };
        let frame = Frame::new()
            .fill(p.card)
            .stroke(stroke)
            .corner_radius(8)
            .inner_margin(Margin::symmetric(margin_x, margin_y))
            .shadow(egui::Shadow {
                offset: [0, offset],
                blur,
                spread: 0,
                color: Color32::from_black_alpha(alpha),
            });
        let compact = self.prefs.compact;
        let label_dots = compact || !self.prefs.label_names;
        let today = self.today;
        let along = if lifted && self.picked.contains(&card.id) {
            self.picked.len()
        } else {
            0
        };
        let mut boxes: Vec<Rect> = Vec::new();
        let mut draw = |ui: &mut egui::Ui| {
            crate::widgets::drag_source(
                ui,
                drag_id,
                CardDrag {
                    held: None,
                    card_id: card.id,
                    day: None,
                },
                |ui| {
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = if compact { 4.0 } else { 6.0 };
                        let cover_image = card
                            .cover_attachment()
                            .and_then(|a| store::attachment_path(&self.path, &a.file))
                            .filter(|path| path.is_file());
                        if let Some(path) = cover_image {
                            let height = if compact { 48.0 } else { 120.0 };
                            let (rect, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), height - margin_y as f32),
                                Sense::hover(),
                            );
                            let band = Rect::from_min_max(
                                pos2(rect.min.x - margin_x as f32, rect.min.y - margin_y as f32),
                                pos2(rect.max.x + margin_x as f32, rect.max.y),
                            );
                            crate::widgets::image_cover(
                                ui,
                                band,
                                &crate::widgets::file_uri(&path),
                                top_rounded(8),
                                p,
                            );
                        } else if let Some(color) = card.cover {
                            let band_height = if compact { 6.0 } else { 18.0 };
                            let (rect, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), band_height),
                                Sense::hover(),
                            );
                            let band = Rect::from_min_max(
                                pos2(rect.min.x - margin_x as f32, rect.min.y - margin_y as f32),
                                pos2(rect.max.x + margin_x as f32, rect.max.y),
                            );
                            ui.painter()
                                .rect_filled(band, top_rounded(8), p.cover(color));
                        }
                        let worn: Vec<&Label> = card
                            .labels
                            .iter()
                            .filter_map(|id| labels.iter().find(|label| label.id == *id))
                            .collect();
                        if !worn.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                                for label in worn {
                                    if label_dots {
                                        let (dot, _) =
                                            ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                                        ui.painter().circle_filled(
                                            dot.center(),
                                            4.0,
                                            label_color(label.color),
                                        );
                                    } else {
                                        label_chip(ui, label, p, false, None, Sense::hover());
                                    }
                                }
                            });
                        }
                        let size = if compact { 13.0 } else { 14.0 };
                        ui.label(RichText::new(&card.title).size(size).color(p.ink));
                        if along > 1 {
                            count_pill(
                                ui,
                                &fill(t().selected_count, &[&along]),
                                Color32::WHITE,
                                p.focus,
                            );
                        }
                        let around = self.around(card);
                        if has_badges(card, &around) {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(10.0, 4.0);
                                card_badges(ui, card, &around, today, p);
                            });
                        }
                        if card.checklist_open {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for item in &card.checklist {
                                boxes.push(check_line(ui, item, p));
                            }
                        }
                    });
                },
            )
            .response
        };
        let response = if lifted {
            let area = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 400.0));
            let mut child = ui.new_child(UiBuilder::new().max_rect(area));
            draw(&mut child)
        } else {
            draw(ui)
        };
        // Over the card, so a click on an item ticks it instead of opening.
        for (index, rect) in boxes.into_iter().enumerate().filter(|_| !lifted) {
            let id = drag_id.with(("check", index));
            let line = ui
                .interact(rect, id, Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if line.clicked() {
                actions.push(BoardAction::Card(card.id, CardCommand::TickItem(index)));
            }
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(hover_id, response.hovered());
            if !lifted {
                d.insert_temp(Id::unique(("card-height", card.id)), response.rect.height());
            }
        });
        if selected {
            // Over the card, so choosing it doesn't change its size.
            ui.painter().rect_stroke(
                response.rect,
                8,
                Stroke::new(2.0, p.focus),
                egui::StrokeKind::Inside,
            );
        }
        response.context_menu(|ui| {
            let menu = CardMenu {
                card,
                board: &self.board,
                project: self.board.active_project_id.unwrap_or(0),
                labels,
                lists,
                list,
                today: self.today,
                can_select: true,
            };
            if let Some(command) = menu.show(ui, p) {
                actions.push(BoardAction::Card(card.id, command));
            }
        });
        if response.clicked() {
            let modifiers = ui.input(|input| input.modifiers);
            actions.push(if modifiers.command {
                BoardAction::TogglePick(card.id)
            } else if modifiers.shift {
                BoardAction::PickRange(card.id)
            } else {
                BoardAction::OpenCard(card.id)
            });
        }
        if self.picked.contains(&card.id) {
            // A check in the corner of a picked card.
            let center = response.rect.right_top() + vec2(-12.0, 12.0);
            ui.painter().circle_filled(center, 8.0, p.focus);
            ui.painter().text(
                center,
                egui::Align2::CENTER_CENTER,
                icons::CHECK,
                icons::font(10.0),
                Color32::WHITE,
            );
        }
        response.rect
    }

    /// What a card's badges say about other cards. Most cards have no links,
    /// and those cost nothing here.
    fn around(&self, card: &Card) -> crate::widgets::Around {
        crate::widgets::Around {
            waiting: self
                .board
                .waiting_for(card)
                .into_iter()
                .filter_map(|id| Some(self.board.find_card(id)?.1.title.clone()))
                .collect(),
            parts: self
                .with_parts
                .contains(&card.id)
                .then(|| self.board.parts_progress(card.id))
                .flatten(),
        }
    }

    pub(super) fn composer_ui(&mut self, ui: &mut egui::Ui, column_id: u64) {
        let p = self.palette;
        let open = self
            .composer
            .as_ref()
            .is_some_and(|composer| composer.column_id == column_id);
        if !open {
            let add = Button::new((
                icon(icons::PLUS, 14.0, p.text_secondary),
                RichText::new(t().add_card_button.trim_start_matches("+  "))
                    .color(p.text_secondary),
            ))
            .frame_when_inactive(false)
            .stroke(Stroke::NONE)
            .min_size(vec2(ui.available_width(), 32.0))
            .corner_radius(6);
            if ui.add(add).clicked() {
                self.open_composer(column_id);
            }
            return;
        }
        let mut submit = false;
        let mut cancel = false;
        let labels = self
            .board
            .active()
            .map(|project| project.labels.clone())
            .unwrap_or_default();
        let today = self.today;
        if let Some(composer) = &mut self.composer {
            // Enter adds; Shift+Enter starts a new line. Several lines make several cards.
            let edit = TextEdit::multiline(&mut composer.title)
                .id_salt(("composer", column_id))
                .hint_text(t().card_title_hint)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))
                .margin(Margin::symmetric(10, 8));
            let response = ui.add(edit);
            if std::mem::take(&mut composer.focus) {
                response.request_focus();
            }
            if response.has_focus()
                && ui.input(|input| input.key_pressed(Key::Enter) && !input.modifiers.shift)
            {
                submit = true;
            }
            if !composer.plain {
                // What the last line with a date or label in it means.
                let line = composer.title.lines().rev().find_map(|line| {
                    let typed = crate::quick_parse::read(line, &labels, today);
                    typed.found().then_some(typed)
                });
                if let Some(typed) = line {
                    composer.plain = typed_note(ui, &typed.summary(&labels, today), p);
                }
            }
            ui.horizontal(|ui| {
                submit |= accent_button(ui, t().add_card, p).clicked();
                cancel = quiet_button(ui, t().cancel, p.text_secondary).clicked();
                if composer
                    .title
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                    .count()
                    > 1
                {
                    ui.label(
                        RichText::new(t().one_card_per_line)
                            .size(11.0)
                            .color(p.text_tertiary),
                    );
                }
            });
        }
        if cancel {
            self.composer = None;
        } else if submit {
            let text = self
                .composer
                .as_ref()
                .map(|composer| composer.title.clone())
                .unwrap_or_default();
            let Some(project_id) = self.board.active_project_id else {
                return;
            };
            let plain = self
                .composer
                .as_ref()
                .is_some_and(|composer| composer.plain);
            let mut added = 0;
            for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
                let typed = typed_title(line, plain, &labels, today);
                if self
                    .board
                    .add_typed_card(project_id, column_id, &typed, now_unix())
                    .is_some()
                {
                    added += 1;
                }
            }
            if added > 0 {
                self.touch();
            }
            if let Some(composer) = &mut self.composer {
                composer.title.clear();
                composer.focus = true;
                composer.plain = false;
            }
        }
    }

    /// The outlined box after the last list.
    pub(super) fn add_list_ui(&mut self, ui: &mut egui::Ui, project_id: u64, count: usize) {
        let p = self.palette;
        let open = self.list_composer.is_some();
        let mut submit = false;
        let mut cancel = false;
        ui.allocate_ui_with_layout(
            vec2(self.prefs.list_width(), 120.0),
            Layout::top_down(Align::Min),
            |ui| {
                Frame::new()
                    .fill(if open { p.column } else { Color32::TRANSPARENT })
                    .stroke(if open {
                        Stroke::NONE
                    } else {
                        Stroke::new(1.0, p.line_strong)
                    })
                    .corner_radius(12)
                    .inner_margin(Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width(self.prefs.list_width() - 12.0);
                        match &mut self.list_composer {
                            None => {
                                let button = Button::new((
                                    icon(icons::PLUS, 14.0, p.text_secondary),
                                    RichText::new(t().add_list_button.trim_start_matches("+  "))
                                        .color(p.text_secondary),
                                ))
                                .frame_when_inactive(false)
                                .stroke(Stroke::NONE)
                                .corner_radius(8)
                                .min_size(vec2(self.prefs.list_width() - 12.0, 32.0));
                                if ui.add(button).clicked() {
                                    self.composer = None;
                                    self.list_composer = Some(String::new());
                                }
                            }
                            Some(name) => {
                                let response = ui.add(
                                    TextEdit::singleline(name)
                                        .id_salt("list-composer")
                                        .hint_text(t().list_name)
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(10, 8)),
                                );
                                if response.lost_focus()
                                    && ui.input(|input| input.key_pressed(Key::Enter))
                                {
                                    submit = true;
                                }
                                // Takes the keyboard once, and again after each list.
                                let fresh = ui.scope_id().with("list-composer-focus");
                                let seen = ui.ctx().cumulative_pass_nr();
                                let last = ui.ctx().data(|d| d.get_temp::<u64>(fresh));
                                if submit || last.is_none_or(|pass| pass + 3 < seen) {
                                    response.request_focus();
                                }
                                ui.ctx().data_mut(|d| d.insert_temp(fresh, seen));
                                ui.horizontal(|ui| {
                                    submit |= accent_button(ui, t().add_list, p).clicked();
                                    cancel =
                                        quiet_button(ui, t().cancel, p.text_secondary).clicked();
                                });
                            }
                        }
                    });
            },
        );
        if cancel {
            self.list_composer = None;
        } else if submit {
            let name = self.list_composer.clone().unwrap_or_default();
            if name.trim().is_empty() {
                return;
            }
            if count >= MAX_COLUMNS {
                self.note(ui.ctx(), t().too_many_lists);
            } else if self.board.insert_column(project_id, count, &name).is_some() {
                self.touch();
                self.list_composer = Some(String::new());
            }
        }
    }
}

/// A list being carried by its header.
struct ListDrag(u64);

/// What a title was understood as, under its box. Returns true when it was
/// clicked: the words are to stay in the title.
pub(super) fn typed_note(ui: &mut egui::Ui, text: &str, p: Palette) -> bool {
    ui.add(
        Button::new((
            icon(icons::WAND, 12.0, p.focus),
            RichText::new(text).size(12.0).color(p.ink),
            icon(icons::CLOSE, 11.0, p.text_tertiary),
        ))
        .frame_when_inactive(false)
        .stroke(Stroke::NONE)
        .corner_radius(6),
    )
    .on_hover_text(t().typed_words_hint)
    .clicked()
}

pub(super) fn typed_title(
    text: &str,
    plain: bool,
    labels: &[Label],
    today: NaiveDate,
) -> crate::quick_parse::Typed {
    if plain {
        crate::quick_parse::Typed {
            title: text.trim().to_owned(),
            ..Default::default()
        }
    } else {
        crate::quick_parse::read(text, labels, today)
    }
}

pub(super) struct ColumnView {
    id: u64,
    title: String,
    /// All its cards; `cards` has only those the search and filter let through.
    total: usize,
    index: usize,
    cards: Vec<Card>,
    collapsed: bool,
    limit: Option<u32>,
    over_limit: bool,
    can_move_left: bool,
    can_move_right: bool,
    can_delete: bool,
}

#[derive(Clone, Copy)]
pub(super) struct DragState {
    /// The card being dragged, if any.
    dragging: Option<u64>,
    /// Where it would land in this list, from the previous frame.
    slot: Option<DropSlot>,
}

/// The opening a dragged card would fill: a dashed outline the card's height.
pub(super) fn drop_slot(ui: &mut egui::Ui, height: f32, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, p.hover);
    let r = rect.shrink(1.0);
    let points: Vec<Pos2> = vec![
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    ui.painter().extend(Shape::dashed_line(
        &points,
        Stroke::new(1.5, p.line_strong),
        6.0,
        4.0,
    ));
}

/// The search box text, with recognised terms such as "label:urgent" in the
/// focus color and the rest in ink.
pub(super) fn search_job(text: &str, p: Palette) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::FontId::proportional(13.0);
    let mut at = 0;
    for span in crate::filter::recognised_spans(text) {
        if span.start > at {
            job.append(
                &text[at..span.start],
                0.0,
                egui::TextFormat::simple(font.clone(), p.ink),
            );
        }
        job.append(
            &text[span.clone()],
            0.0,
            egui::TextFormat {
                font_id: medium(13.0),
                color: p.focus,
                ..Default::default()
            },
        );
        at = span.end;
    }
    if at < text.len() {
        job.append(&text[at..], 0.0, egui::TextFormat::simple(font, p.ink));
    }
    // One line that scrolls sideways, never wraps.
    job.wrap.max_width = f32::INFINITY;
    job
}

/// While a card is dragged near an edge of a scroll area, scrolls that way,
/// faster the closer it gets, so a card can reach lists or places that are
/// out of view. `sideways` picks the board's left and right edges; otherwise
/// a list's top and bottom.
pub(super) fn edge_scroll(ui: &mut egui::Ui, sideways: bool) {
    const BAND: f32 = 56.0;
    const FASTEST: f32 = 18.0;
    let Some(pointer) = ui.ctx().pointer_hover_pos() else {
        return;
    };
    let view = ui.clip_rect();
    if !view.contains(pointer) {
        return;
    }
    let (near_start, near_end) = if sideways {
        (pointer.x - view.left(), view.right() - pointer.x)
    } else {
        (pointer.y - view.top(), view.bottom() - pointer.y)
    };
    let speed = |distance: f32| FASTEST * (1.0 - distance / BAND).clamp(0.0, 1.0);
    let step = if near_start < BAND {
        speed(near_start)
    } else if near_end < BAND {
        -speed(near_end)
    } else {
        return;
    };
    let delta = if sideways {
        vec2(step, 0.0)
    } else {
        vec2(0.0, step)
    };
    ui.scroll_with_delta(delta);
    ui.ctx().request_repaint();
}

/// A checklist item on a card on the board.
fn check_line(ui: &mut egui::Ui, item: &crate::model::CheckItem, p: Palette) -> Rect {
    let color = if item.done { p.text_tertiary } else { p.ink };
    let mut job = egui::text::LayoutJob::simple(
        item.text.clone(),
        egui::FontId::proportional(13.0),
        color,
        ui.available_width() - 24.0,
    );
    if item.done {
        job.sections[0].format.strikethrough = Stroke::new(1.0, p.text_tertiary);
    }
    let words = ui.painter().layout_job(job);
    let size = vec2(ui.available_width(), words.size().y + 8.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if ui.rect_contains_pointer(rect) {
        ui.painter()
            .rect_filled(rect.expand2(vec2(4.0, 0.0)), 4, p.hover);
    }
    tick_box(
        ui.painter(),
        pos2(rect.left() + 8.0, rect.top() + 12.0),
        item.done,
        p,
    );
    ui.painter()
        .galley(rect.min + vec2(24.0, 4.0), words, color);
    rect
}
