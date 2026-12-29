//! The open project as lists of cards: the header with its tabs, search
//! and menus, the lists, the cards, and dragging cards between them.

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
                self.notice_strip(ui);
                match self.board_mode {
                    BoardMode::Lists => self.columns(ui, project_id),
                    BoardMode::Calendar => self.calendar(ui, project_id),
                    BoardMode::Table => self.table(ui, project_id),
                    BoardMode::Summary => self.summary(ui, project_id),
                }
            });
    }

    pub(super) fn notice_strip(&self, ui: &mut egui::Ui) {
        let p = self.palette;
        if let Some((text, _)) = &self.notice {
            Frame::new()
                .fill(p.chip)
                .corner_radius(6)
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.label(RichText::new(text).size(12.0).color(p.ink));
                });
            ui.add_space(6.0);
        }
    }

    pub(super) fn sidebar_toggle(&mut self, ui: &mut egui::Ui) {
        if self.sidebar_hidden
            && quiet_icon(ui, icons::SIDEBAR, self.palette)
                .on_hover_text(t().show_sidebar)
                .clicked()
        {
            self.sidebar_hidden = false;
        }
    }

    pub(super) fn project_header(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let name = project.name.clone();
        let column_count = project.column_order.len();
        let cards = Board::card_count(project);
        let archived = project.archived.len();
        let sample = project.sample;
        let current_ground = project.ground;
        let labels = project.labels.clone();
        let mut chosen_ground = None;
        ui.horizontal(|ui| {
            ui.set_height(40.0);
            self.sidebar_toggle(ui);
            ui.label(
                RichText::new(t().projects)
                    .size(13.0)
                    .color(p.text_tertiary),
            );
            ui.label(icon(icons::CHEVRON_RIGHT, 13.0, p.text_tertiary));
            let title = Button::new(RichText::new(&name).font(semibold(16.0)).color(p.ink))
                .frame(false)
                .truncate();
            if ui.add(title).on_hover_text(t().rename_hint).clicked() {
                self.dialog = Dialog::RenameProject {
                    id: project_id,
                    name: name.clone(),
                };
            }
            // What the right side takes: search, filter, background and the
            // menu, plus the save button and a wider box while searching.
            let searching = !self.filter.text.trim().is_empty();
            let right = 470.0 + if searching { 80.0 } else { 0.0 };
            let room = ui.available_width() - right;
            // Drop the list and card count first, then the tab words.
            if room > 380.0 {
                ui.label(
                    RichText::new(fill(t().board_meta, &[&column_count, &cards]))
                        .size(12.0)
                        .color(p.text_secondary),
                );
            }
            ui.add_space(10.0);
            let icons_only = ui.available_width() - right < 390.0;
            for (mode, glyph, text) in [
                (BoardMode::Lists, icons::BOARD, t().ribbon_board),
                (BoardMode::Calendar, icons::TODAY, t().calendar),
                (BoardMode::Table, icons::TABLE, t().table),
                (BoardMode::Summary, icons::CHART, t().summary),
            ] {
                let on = self.board_mode == mode;
                let color = if on { p.ink } else { p.text_secondary };
                let label = RichText::new(if icons_only { "" } else { text })
                    .size(12.5)
                    .color(color);
                let button = Button::new((icon(glyph, 13.0, color), label))
                    .corner_radius(6)
                    .stroke(if on {
                        Stroke::new(1.0, p.line_strong)
                    } else {
                        Stroke::NONE
                    })
                    .frame_when_inactive(on)
                    .fill(if on { p.card } else { Color32::TRANSPARENT });
                if ui.add(button).on_hover_text(text).clicked() && self.board_mode != mode {
                    self.board_mode = mode;
                    // Picks act on the lists; elsewhere they'd be invisible.
                    self.picked.clear();
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(24.0);
                overflow_menu(ui, p, |ui| {
                    if ui.button(t().project_settings).clicked() {
                        self.open_project_settings(project_id);
                        ui.close();
                    }
                    if ui.button(t().rename).clicked() {
                        self.dialog = Dialog::RenameProject {
                            id: project_id,
                            name: name.clone(),
                        };
                        ui.close();
                    }
                    if ui.button(fill(t().archive_count, &[&archived])).clicked() {
                        self.dialog = Dialog::Archive;
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.history.can_undo(), Button::new(t().undo_menu))
                        .clicked()
                    {
                        self.undo(ui.ctx());
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.history.can_redo(), Button::new(t().redo_menu))
                        .clicked()
                    {
                        self.redo(ui.ctx());
                        ui.close();
                    }
                    if ui.button(t().shortcuts_menu).clicked() {
                        self.dialog = Dialog::Shortcuts;
                        ui.close();
                    }
                    ui.separator();
                    if danger_menu_item(ui, t().delete_project_menu, p).clicked() {
                        self.dialog = Dialog::DeleteProject { id: project_id };
                        ui.close();
                    }
                });

                let ground_button = outline_icon_button(ui, icons::GROUND, t().ground, p);
                egui::Popup::from_toggle_button_response(&ground_button)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .show(|ui| {
                        overline(ui, t().board_ground, p);
                        ui.horizontal(|ui| {
                            for index in 0..BACKGROUND_COUNT {
                                if ground_swatch(
                                    ui,
                                    index,
                                    p,
                                    vec2(52.0, 36.0),
                                    index == current_ground,
                                )
                                .clicked()
                                {
                                    chosen_ground = Some(index);
                                }
                            }
                        });
                    });

                let choices = self.filter.choice_count();
                let filter_text = if choices > 0 {
                    fill(t().filter_count, &[&choices])
                } else {
                    t().filter.to_owned()
                };
                let filter_button = outline_icon_button(ui, icons::FILTER, &filter_text, p);
                egui::Popup::from_toggle_button_response(&filter_button)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .width(240.0)
                    .show(|ui| self.filter_popup(ui, &labels));

                let search_width = if self.filter.text.is_empty() {
                    200.0
                } else {
                    240.0
                };
                if !self.filter.text.trim().is_empty()
                    && quiet_icon(ui, icons::BOOKMARK_ADD, p)
                        .on_hover_text(t().save_search)
                        .clicked()
                {
                    let query = self.filter.text.trim().to_owned();
                    self.dialog = Dialog::SaveSearch {
                        name: query.clone(),
                        query,
                    };
                }
                // Recognised terms such as "label:urgent" are coloured as typed.
                let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| {
                    let job = search_job(text.as_str(), p, wrap);
                    ui.fonts_mut(|fonts| fonts.layout_job(job))
                };
                let search = ui
                    .add(
                        TextEdit::singleline(&mut self.filter.text)
                            .id_salt("board-search")
                            .hint_text(t().search_hint)
                            .desired_width(search_width)
                            .margin(Margin::symmetric(10, 6))
                            .layouter(&mut layouter),
                    )
                    .on_hover_text(t().search_help);
                if self.focus_search {
                    search.request_focus();
                    self.focus_search = false;
                }
                ui.label(icon(icons::SEARCH, 15.0, p.text_tertiary));
            });
        });
        if let Some(index) = chosen_ground
            && self.board.set_ground(project_id, index)
        {
            self.touch();
        }
        if sample {
            ui.add_space(2.0);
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
    }

    pub(super) fn filter_popup(&mut self, ui: &mut egui::Ui, labels: &[Label]) {
        let p = self.palette;
        ui.set_width(240.0);
        overline(ui, t().label, p);
        for label in labels {
            ui.horizontal(|ui| {
                let mut on = self.filter.labels.contains(&label.id);
                let was = on;
                ui.checkbox(&mut on, "");
                if label_chip(ui, label, p, false, None, Sense::click()).clicked() {
                    on = !on;
                }
                if on != was {
                    if on {
                        self.filter.labels.push(label.id);
                    } else {
                        self.filter.labels.retain(|id| *id != label.id);
                    }
                }
            });
        }
        ui.add_space(4.0);
        overline(ui, t().due_date, p);
        let due = &mut self.filter.due;
        ui.radio_value(due, None, t().all);
        ui.radio_value(due, Some(DueState::Overdue), t().overdue_cards);
        ui.radio_value(due, Some(DueState::Soon), t().due_today_or_tomorrow);
        ui.radio_value(due, Some(DueState::Done), t().done_cards);
        ui.add_space(4.0);
        if self.filter.is_active() && quiet_button(ui, t().clear_filter, p.text_secondary).clicked()
        {
            self.filter.clear();
        }
    }

    pub(super) fn columns(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let project = &self.board.projects[&project_id];
        let labels = project.labels.clone();
        let order = project.column_order.clone();
        let views: Vec<ColumnView> = order
            .iter()
            .enumerate()
            .filter_map(|(index, column_id)| {
                let column = project.columns.get(column_id)?;
                let cards = column
                    .card_ids
                    .iter()
                    .filter_map(|card_id| project.cards.get(card_id))
                    .cloned()
                    .collect();
                Some(ColumnView {
                    id: column.id,
                    title: column.title.clone(),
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
        ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if dragging.is_some() {
                    edge_scroll(ui, true);
                }
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    for column in &views {
                        if column.collapsed {
                            self.collapsed_column_ui(ui, column, &mut actions);
                        } else {
                            let drag = DragState {
                                dragging,
                                slot: slot.filter(|slot| slot.column_id == column.id),
                            };
                            self.column_ui(
                                ui,
                                column,
                                &labels,
                                height,
                                drag,
                                &mut next_slot,
                                &mut actions,
                            );
                        }
                    }
                    self.add_list_ui(ui, project_id, views.len());
                    ui.add_space(8.0);
                });
            });
        ui.ctx()
            .data_mut(|d| d.insert_temp::<Option<DropSlot>>(slot_id, next_slot));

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
                        self.note(ui.ctx(), fill(t().cards_archived, &[&count]));
                    }
                }
                BoardAction::PlaceCard(card_id, to_column, index) => {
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
        let count = column.cards.len().to_string();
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
        if response.on_hover_text(t().expand_list).clicked() {
            actions.push(BoardAction::Collapse(column.id, false));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn column_ui(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        labels: &[Label],
        height: f32,
        drag: DragState,
        next_slot: &mut Option<DropSlot>,
        actions: &mut Vec<BoardAction>,
    ) {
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
                                        self.card_ui(ui, card, labels, true, actions);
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
                                    let context = crate::filter::Context {
                                        labels,
                                        list: &column.title,
                                    };
                                    let dim = self.filter.is_active()
                                        && !self.filter.matches(card, self.today, context);
                                    let rect = ui
                                        .scope(|ui| {
                                            if dim {
                                                ui.multiply_opacity(0.3);
                                            }
                                            self.card_ui(ui, card, labels, false, actions)
                                        })
                                        .inner;
                                    middles.push(rect.center().y - shift);
                                    visible += 1;
                                }
                                if let Some(slot) = drag.slot
                                    && slot.index >= visible
                                {
                                    drop_slot(ui, slot.height, p);
                                } else if column.cards.is_empty() && drag.dragging.is_none() {
                                    // An empty list says so, instead of a blank gap.
                                    ui.add_space(4.0);
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            RichText::new(t().empty_list)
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
                let response = list.response;
                if let Some(card_id) = drag.dragging {
                    let pointer = ui.ctx().pointer_hover_pos();
                    if let Some(pos) = pointer
                        && response.rect.contains(pos)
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
                if let Some(payload) = response.dnd_release_payload::<CardDrag>() {
                    let index = next_slot
                        .filter(|slot| slot.column_id == column.id)
                        .map(|slot| slot.index)
                        .unwrap_or(usize::MAX);
                    actions.push(BoardAction::PlaceCard(payload.card_id, column.id, index));
                }
            },
        );
    }

    pub(super) fn column_header(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.set_width(self.prefs.list_width() - 16.0);
            ui.set_min_height(36.0);
            ui.add_space(4.0);
            let title = Button::new(
                RichText::new(&column.title)
                    .font(semibold(13.0))
                    .color(p.ink),
            )
            .frame(false)
            .truncate();
            if ui.add(title).on_hover_text(t().rename_hint).clicked() {
                actions.push(BoardAction::RenameColumn(column.id, column.title.clone()));
            }
            let count = match column.limit {
                Some(limit) => format!("{} / {limit}", column.cards.len()),
                None => column.cards.len().to_string(),
            };
            if column.over_limit {
                count_pill(ui, &count, p.danger, p.danger_bg);
            } else {
                count_pill(ui, &count, p.text_secondary, mix(p.column, p.ink, 0.07));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                overflow_menu(ui, p, |ui| {
                    if ui.button(t().rename).clicked() {
                        actions.push(BoardAction::RenameColumn(column.id, column.title.clone()));
                        ui.close();
                    }
                    if ui.button(t().collapse_list).clicked() {
                        actions.push(BoardAction::Collapse(column.id, true));
                        ui.close();
                    }
                    if ui.button(t().card_limit_menu).clicked() {
                        actions.push(BoardAction::Limit(column.id));
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(t().add_list_left).clicked() {
                        actions.push(BoardAction::InsertColumn(column.index));
                        ui.close();
                    }
                    if ui.button(t().add_list_right).clicked() {
                        actions.push(BoardAction::InsertColumn(column.index + 1));
                        ui.close();
                    }
                    if ui
                        .add_enabled(column.can_move_left, Button::new(t().move_left))
                        .clicked()
                    {
                        actions.push(BoardAction::ShiftColumn(column.id, -1));
                        ui.close();
                    }
                    if ui
                        .add_enabled(column.can_move_right, Button::new(t().move_right))
                        .clicked()
                    {
                        actions.push(BoardAction::ShiftColumn(column.id, 1));
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(!column.cards.is_empty(), Button::new(t().archive_all))
                        .clicked()
                    {
                        actions.push(BoardAction::ArchiveAll(column.id));
                        ui.close();
                    }
                    if column.can_delete && danger_menu_item(ui, t().delete_list_menu, p).clicked()
                    {
                        actions.push(BoardAction::DeleteColumn(column.id));
                        ui.close();
                    }
                });
            });
        });
    }

    /// Draws one card and returns its rectangle. A card being dragged is drawn
    /// off the layout, so the list closes up behind it.
    pub(super) fn card_ui(
        &self,
        ui: &mut egui::Ui,
        card: &Card,
        labels: &[Label],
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
        let stroke = if selected {
            Stroke::new(2.0, p.focus)
        } else if hovered {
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
        let draw = |ui: &mut egui::Ui| {
            crate::widgets::drag_source(ui, drag_id, CardDrag { card_id: card.id }, |ui| {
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
                    if has_badges(card) {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 4.0);
                            card_badges(ui, card, today, p);
                        });
                    }
                });
            })
            .response
        };
        let response = if lifted {
            let area = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 400.0));
            let mut child = ui.new_child(UiBuilder::new().max_rect(area));
            draw(&mut child)
        } else {
            draw(ui)
        };
        ui.ctx().data_mut(|d| {
            d.insert_temp(hover_id, response.hovered());
            if !lifted {
                d.insert_temp(Id::unique(("card-height", card.id)), response.rect.height());
            }
        });
        // A drag source only senses drags, so a click shows up as a drag
        // that ends where it began.
        if response.drag_stopped() && ui.input(|input| input.pointer.any_click()) {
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
                self.list_composer = None;
                self.composer = Some(Composer {
                    column_id,
                    title: String::new(),
                });
            }
            return;
        }
        let mut submit = false;
        let mut cancel = false;
        if let Some(composer) = &mut self.composer {
            // Enter adds; Shift+Enter starts a new line. Several lines make several cards.
            let edit = TextEdit::multiline(&mut composer.title)
                .hint_text(t().card_title_hint)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))
                .margin(Margin::symmetric(10, 8));
            let response = ui.add(edit);
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            if response.has_focus()
                && ui.input(|input| input.key_pressed(Key::Enter) && !input.modifiers.shift)
            {
                submit = true;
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
            let mut added = 0;
            for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
                if self
                    .board
                    .add_card(project_id, column_id, line, "", now_unix())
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
                                        .hint_text(t().list_name)
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(10, 8)),
                                );
                                if ui.memory(|memory| memory.focused().is_none()) {
                                    response.request_focus();
                                }
                                if response.lost_focus()
                                    && ui.input(|input| input.key_pressed(Key::Enter))
                                {
                                    submit = true;
                                }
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

pub(super) struct ColumnView {
    id: u64,
    title: String,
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
pub(super) fn search_job(text: &str, p: Palette, wrap: f32) -> egui::text::LayoutJob {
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
    job.wrap.max_width = wrap;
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
