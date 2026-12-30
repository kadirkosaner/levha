//! The table view of a project: every card on the board as a row, sortable
//! by column and optionally grouped by list. The search and filter hide
//! rows here rather than dimming them, since a table has no layout to keep.

use std::cmp::Ordering;

use chrono::NaiveDate;
use eframe::egui::{
    self, Align, Color32, CursorIcon, Frame, Layout, Margin, RichText, Sense, Stroke, vec2,
};
use egui_extras::{Column, TableBuilder};

use crate::app::{CardCommand, LevhaApp, card_menu, label_row};
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::model::{Card, DueState, Field, FieldKind, format_day};
use crate::theme::{Palette, label_color};
use crate::widgets::{due_colors, due_icon, outline_icon_button, semibold};

/// What the table is sorted by. `Position` is the order on the board.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SortKey {
    #[default]
    Position,
    Title,
    List,
    Due,
    Progress,
    Priority,
    Created,
    /// The project's custom field at this place.
    Field(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct TableSort {
    pub key: SortKey,
    pub descending: bool,
    pub group_by_list: bool,
}

impl Default for TableSort {
    fn default() -> Self {
        Self {
            key: SortKey::Position,
            descending: false,
            group_by_list: true,
        }
    }
}

/// A column after the title.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Col {
    List,
    Labels,
    Due,
    Priority,
    /// The project's custom field at this place.
    Field(usize),
    Checklist,
    Created,
}

impl Col {
    /// What a hidden column is remembered by.
    fn key(self, fields: &[Field]) -> String {
        match self {
            Col::List => "list".into(),
            Col::Labels => "labels".into(),
            Col::Due => "due".into(),
            Col::Priority => "priority".into(),
            Col::Field(index) => format!("field:{}", fields[index].id),
            Col::Checklist => "checklist".into(),
            Col::Created => "created".into(),
        }
    }

    fn name(self, fields: &[Field]) -> &str {
        match self {
            Col::List => t().list_fallback,
            Col::Labels => t().labels,
            Col::Due => t().due_date,
            Col::Priority => t().priority,
            Col::Field(index) => &fields[index].name,
            Col::Checklist => t().checklist,
            Col::Created => t().created_column,
        }
    }

    fn sort(self) -> Option<SortKey> {
        Some(match self {
            Col::List => SortKey::List,
            Col::Labels => return None,
            Col::Due => SortKey::Due,
            Col::Priority => SortKey::Priority,
            Col::Field(index) => SortKey::Field(index),
            Col::Checklist => SortKey::Progress,
            Col::Created => SortKey::Created,
        })
    }

    fn width(self) -> f32 {
        match self {
            Col::List => 130.0,
            Col::Labels => 170.0,
            Col::Field(_) => 120.0,
            _ => 110.0,
        }
    }
}

/// The title or a field being typed in its cell.
pub(crate) struct CellEdit {
    card: u64,
    /// `None` is the title.
    field: Option<u64>,
    text: String,
    /// Takes the keyboard once.
    focus: bool,
}

/// A change made in a cell.
enum CellAsk {
    Card(CardCommand),
    Edit(CellEdit),
    /// What was typed is done with; true keeps it.
    EndEdit(bool),
    Choice(u64, Option<String>),
}

struct Row {
    id: u64,
    title: String,
    list: String,
    list_index: usize,
    /// Position within the list.
    position: usize,
    labels: Vec<(String, u8)>,
    due: Option<NaiveDate>,
    /// Sorts timed cards of a day before the untimed ones.
    due_key: Option<(NaiveDate, crate::model::TimeOfDay)>,
    /// The dates as shown: "Dec 30 14:00", "Dec 28 – Dec 30".
    due_text: String,
    state: Option<DueState>,
    progress: Option<(usize, usize)>,
    priority: u8,
    attachments: usize,
    comments: usize,
    created: i64,
    /// One per custom field: the value, and the number for a number field.
    fields: Vec<(String, Option<f64>)>,
}

impl Row {
    fn new(
        card: &Card,
        list: &str,
        list_index: usize,
        position: usize,
        labels: &[crate::model::Label],
        fields: &[crate::model::Field],
        today: NaiveDate,
    ) -> Self {
        Self {
            id: card.id,
            title: card.title.clone(),
            list: list.to_owned(),
            list_index,
            position,
            labels: card
                .labels
                .iter()
                .filter_map(|id| labels.iter().find(|label| label.id == *id))
                .map(|label| (label.name.clone(), label.color))
                .collect(),
            due: card.due,
            due_key: card.due_key(),
            due_text: crate::model::schedule_text(card, today, false),
            state: card.due_state(today),
            progress: card.progress(),
            priority: card.priority,
            attachments: card.attachments.len(),
            comments: card.comments.len(),
            created: card.created_at,
            fields: fields
                .iter()
                .map(|field| {
                    let value = card.fields.get(&field.id).cloned().unwrap_or_default();
                    let number = (field.kind == crate::model::FieldKind::Number)
                        .then(|| crate::model::parse_number(&value))
                        .flatten();
                    (value, number)
                })
                .collect(),
        }
    }
}

/// Sorts by the chosen column; ties and empty values keep the board order,
/// and empty values (no due date, no checklist) always go last.
fn sort_rows(rows: &mut [Row], sort: TableSort) {
    let board_order =
        |a: &Row, b: &Row| (a.list_index, a.position).cmp(&(b.list_index, b.position));
    let fold = |text: &str| crate::filter::fold(text);
    rows.sort_by(|a, b| {
        if sort.group_by_list && a.list_index != b.list_index {
            return a.list_index.cmp(&b.list_index);
        }
        let ordering = match sort.key {
            SortKey::Position => Some(board_order(a, b)),
            SortKey::Title => Some(fold(&a.title).cmp(&fold(&b.title))),
            SortKey::List => Some(a.list_index.cmp(&b.list_index)),
            SortKey::Created => Some(a.created.cmp(&b.created)),
            SortKey::Due => match (a.due_key, b.due_key) {
                (Some(x), Some(y)) => Some(x.cmp(&y)),
                (Some(_), None) => return Ordering::Less,
                (None, Some(_)) => return Ordering::Greater,
                (None, None) => None,
            },
            SortKey::Field(index) => {
                fn value(row: &Row, index: usize) -> Option<&(String, Option<f64>)> {
                    row.fields.get(index).filter(|(text, _)| !text.is_empty())
                }
                match (value(a, index), value(b, index)) {
                    (Some((_, Some(x))), Some((_, Some(y)))) => Some(x.total_cmp(y)),
                    (Some((x, _)), Some((y, _))) => Some(fold(x).cmp(&fold(y))),
                    (Some(_), None) => return Ordering::Less,
                    (None, Some(_)) => return Ordering::Greater,
                    (None, None) => None,
                }
            }
            // The most pressing first; none at all goes last.
            SortKey::Priority => match (a.priority, b.priority) {
                (0, 0) => None,
                (0, _) => return Ordering::Greater,
                (_, 0) => return Ordering::Less,
                (x, y) => Some(y.cmp(&x)),
            },
            SortKey::Progress => {
                let share = |p: Option<(usize, usize)>| {
                    p.map(|(done, total)| done as f64 / total.max(1) as f64)
                };
                match (share(a.progress), share(b.progress)) {
                    (Some(x), Some(y)) => Some(x.total_cmp(&y)),
                    (Some(_), None) => return Ordering::Less,
                    (None, Some(_)) => return Ordering::Greater,
                    (None, None) => None,
                }
            }
        };
        match ordering {
            Some(Ordering::Equal) | None => board_order(a, b),
            Some(order) if sort.descending => order.reverse(),
            Some(order) => order,
        }
    });
}

impl LevhaApp {
    pub(crate) fn table(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let today = self.today;
        let Some(project) = self.board.projects.get(&project_id) else {
            return;
        };
        let mut rows: Vec<Row> = Vec::new();
        for (list_index, column) in project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .enumerate()
        {
            for (position, card) in column
                .card_ids
                .iter()
                .filter_map(|id| project.cards.get(id))
                .enumerate()
            {
                let context = crate::filter::Context {
                    labels: &project.labels,
                    list: &column.title,
                };
                if self.filter.matches(card, today, context) {
                    rows.push(Row::new(
                        card,
                        &column.title,
                        list_index,
                        position,
                        &project.labels,
                        &project.fields,
                        today,
                    ));
                }
            }
        }
        let fields = project.fields.clone();
        let labels = &project.labels;
        let hidden = &project.table_hidden;
        let mut sort = self.table_sort;
        if matches!(sort.key, SortKey::Field(index) if index >= fields.len()) {
            sort.key = SortKey::Position;
        }
        sort_rows(&mut rows, sort);

        let grouped = sort.group_by_list;
        let mut all: Vec<Col> = Vec::new();
        // The groups name the list already.
        if !grouped {
            all.push(Col::List);
        }
        all.extend([Col::Labels, Col::Due, Col::Priority]);
        all.extend((0..fields.len()).map(Col::Field));
        all.extend([Col::Checklist, Col::Created]);
        let cols: Vec<Col> = all
            .iter()
            .copied()
            .filter(|col| !hidden.contains(&col.key(&fields)))
            .collect();
        let mut hide = None;
        let mut editing = self.table_edit.take();

        // Count, grouping and the choice of columns above the table.
        ui.horizontal(|ui| {
            ui.set_height(30.0);
            ui.label(
                RichText::new(fill(t().table_count, &[&rows.len()]))
                    .size(12.5)
                    .color(p.text_secondary),
            );
            ui.add_space(12.0);
            ui.checkbox(&mut sort.group_by_list, t().group_by_list);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(24.0);
                let button = outline_icon_button(ui, icons::COLUMNS, t().columns_button, p);
                egui::Popup::from_toggle_button_response(&button)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .align(egui::RectAlign::BOTTOM_END)
                    .show(|ui| {
                        ui.set_min_width(180.0);
                        for col in &all {
                            let key = col.key(&fields);
                            let mut on = !hidden.contains(&key);
                            if ui.checkbox(&mut on, col.name(&fields)).changed() {
                                hide = Some((key, !on));
                            }
                        }
                    });
            });
        });
        ui.add_space(4.0);

        let mut asked: Option<(u64, CellAsk)> = None;
        let mut add = false;
        let available = ui.available_rect_before_wrap();
        let frame_rect = egui::Rect::from_min_max(
            available.min,
            egui::pos2(available.right() - 24.0, available.bottom() - 4.0),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(frame_rect));
        Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(10)
            .inner_margin(Margin::symmetric(8, 4))
            .show(&mut child, |ui| {
                ui.set_min_size(frame_rect.size() - vec2(16.0, 8.0));
                if rows.is_empty() {
                    ui.add_space(24.0);
                    ui.vertical_centered(|ui| {
                        let none = project.column_order.iter().all(|id| {
                            project
                                .columns
                                .get(id)
                                .is_none_or(|column| column.card_ids.is_empty())
                        });
                        let text = if none {
                            t().table_no_cards
                        } else {
                            t().table_empty
                        };
                        ui.label(RichText::new(text).color(p.text_secondary));
                        if none && !project.column_order.is_empty() {
                            ui.add_space(6.0);
                            add = outline_icon_button(ui, icons::PLUS, t().add_card, p).clicked();
                        }
                    });
                    return;
                }
                let header = |ui: &mut egui::Ui, key: SortKey, text: &str, sort: &mut TableSort| {
                    let on = sort.key == key;
                    let color = if on { p.ink } else { p.text_secondary };
                    // The whole cell sorts, not only its words.
                    let cell = ui.max_rect();
                    let response = ui.interact(cell, ui.scope_id().with("sort"), Sense::click());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(
                            RichText::new(crate::i18n::upper(text))
                                .font(semibold(11.0))
                                .color(color),
                        );
                        if on && key != SortKey::Position {
                            let glyph = if sort.descending {
                                icons::SORT_DOWN
                            } else {
                                icons::SORT_UP
                            };
                            ui.label(icon(glyph, 11.0, color));
                        }
                    });
                    let response = response.on_hover_cursor(CursorIcon::PointingHand);
                    if response.clicked() {
                        if sort.key == key {
                            if sort.descending {
                                // Third click goes back to the board order.
                                *sort = TableSort {
                                    key: SortKey::Position,
                                    descending: false,
                                    group_by_list: sort.group_by_list,
                                };
                            } else {
                                sort.descending = true;
                            }
                        } else {
                            sort.key = key;
                            sort.descending = false;
                        }
                    }
                };
                // The columns can take more room than the window has.
                let wide = TITLE_WIDTH + cols.iter().map(|col| col.width() + 8.0).sum::<f32>();
                egui::ScrollArea::horizontal()
                    .id_salt(("card-table-x", project_id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_width(wide);
                        let view = ui.clip_rect();
                        // Where the titles are, to draw them again at the
                        // left edge once the table is scrolled sideways.
                        let mut titles: Vec<(egui::Rect, egui::Rect, Option<&Row>)> = Vec::new();
                        let mut shape: Vec<String> =
                            cols.iter().map(|col| col.key(&fields)).collect();
                        shape.push(project_id.to_string());
                        let mut table = TableBuilder::new(ui)
                            .id_salt(("card-table", shape))
                            .striped(false)
                            .resizable(true)
                            .sense(Sense::click())
                            .cell_layout(Layout::left_to_right(Align::Center))
                            .column(Column::remainder().at_least(TITLE_WIDTH).clip(true));
                        for col in &cols {
                            let column = Column::initial(col.width()).at_least(70.0).clip(true);
                            table = table.column(column);
                        }
                        table
                            .header(32.0, |mut row| {
                                row.col(|ui| header(ui, SortKey::Title, t().card, &mut sort));
                                for col in &cols {
                                    let name = col.name(&fields);
                                    row.col(|ui| match col.sort() {
                                        Some(key) => header(ui, key, name, &mut sort),
                                        None => {
                                            ui.label(
                                                RichText::new(crate::i18n::upper(name))
                                                    .font(semibold(11.0))
                                                    .color(p.text_secondary),
                                            );
                                        }
                                    });
                                }
                            })
                            .body(|mut body| {
                                let mut last_list = None;
                                for row_data in &rows {
                                    if grouped && last_list != Some(row_data.list_index) {
                                        last_list = Some(row_data.list_index);
                                        let count = rows
                                            .iter()
                                            .filter(|r| r.list_index == row_data.list_index)
                                            .count();
                                        body.row(30.0, |mut row| {
                                            row.col(|ui| {
                                                titles.push((ui.max_rect(), ui.clip_rect(), None));
                                                group_cell(ui, row_data, count, p);
                                            });
                                            for _ in &cols {
                                                row.col(|_| {});
                                            }
                                        });
                                    }
                                    let id = row_data.id;
                                    let mut ask = |what: CellAsk| asked = Some((id, what));
                                    body.row(34.0, |mut row| {
                                        // A cell that opens something of its
                                        // own sits over the row, so it has the
                                        // card's menu too.
                                        let mut cells: Vec<egui::Response> = Vec::new();
                                        row.col(|ui| {
                                            titles.push((
                                                ui.max_rect(),
                                                ui.clip_rect(),
                                                Some(row_data),
                                            ));
                                            ui.add_space(if grouped { 10.0 } else { 0.0 });
                                            let typing = editing.as_mut().filter(|edit| {
                                                edit.card == id && edit.field.is_none()
                                            });
                                            if let Some(edit) = typing {
                                                if let Some(keep) = cell_typing(ui, edit) {
                                                    ask(CellAsk::EndEdit(keep));
                                                }
                                            } else if title_cell(ui, row_data, p) {
                                                ask(CellAsk::Edit(CellEdit {
                                                    card: id,
                                                    field: None,
                                                    text: row_data.title.clone(),
                                                    focus: true,
                                                }));
                                            }
                                        });
                                        for col in &cols {
                                            row.col(|ui| match col {
                                                Col::List => {
                                                    let cell = cell_button(ui, id, "list", p);
                                                    muted(ui, &row_data.list, p);
                                                    egui::Popup::menu(&cell).show(|ui| {
                                                        ui.set_min_width(170.0);
                                                        for id in &project.column_order {
                                                            let title = &project.columns[id].title;
                                                            let here = *title == row_data.list;
                                                            let button = egui::Button::new(title)
                                                                .selected(here);
                                                            if ui.add(button).clicked() {
                                                                ask(CellAsk::Card(
                                                                    CardCommand::MoveTo(*id),
                                                                ));
                                                                ui.close();
                                                            }
                                                        }
                                                    });
                                                    cells.push(cell);
                                                }
                                                Col::Labels => {
                                                    let cell = cell_button(ui, id, "labels", p);
                                                    label_cell(ui, &row_data.labels, p);
                                                    let worn = &project.cards[&id].labels;
                                                    egui::Popup::from_toggle_button_response(&cell)
                                                        .close_behavior(
                                                            egui::PopupCloseBehavior::CloseOnClickOutside,
                                                        )
                                                        .show(|ui| {
                                                            ui.set_width(200.0);
                                                            egui::ScrollArea::vertical()
                                                                .max_height(280.0)
                                                                .show(ui, |ui| {
                                                                    for label in labels {
                                                                        let on = worn
                                                                            .contains(&label.id);
                                                                        if label_row(
                                                                            ui,
                                                                            label,
                                                                            Some(on),
                                                                            p,
                                                                        )
                                                                        .clicked()
                                                                        {
                                                                            ask(CellAsk::Card(
                                                                                CardCommand::ToggleLabel(
                                                                                    label.id,
                                                                                ),
                                                                            ));
                                                                        }
                                                                    }
                                                                });
                                                        });
                                                    cells.push(cell);
                                                }
                                                Col::Due => {
                                                    let cell = cell_button(ui, id, "due", p);
                                                    due_cell(ui, row_data, p);
                                                    if let Some(due) =
                                                        due_popup(&cell, row_data.due, today, p)
                                                    {
                                                        ask(CellAsk::Card(CardCommand::Due(due)));
                                                    }
                                                    cells.push(cell);
                                                }
                                                Col::Priority => {
                                                    let cell = cell_button(ui, id, "priority", p);
                                                    let now = row_data.priority;
                                                    if now > 0 {
                                                        let color =
                                                            crate::card_links::priority_color(
                                                                now, p,
                                                            );
                                                        ui.spacing_mut().item_spacing.x = 5.0;
                                                        ui.label(icon(icons::FLAG, 12.0, color));
                                                        let name =
                                                            t().priority_names[usize::from(now)];
                                                        muted(ui, name, p);
                                                    } else {
                                                        nothing(ui, p);
                                                    }
                                                    egui::Popup::menu(&cell).show(|ui| {
                                                        if let Some(to) =
                                                            crate::card_links::priority_rows(
                                                                ui,
                                                                Some(now),
                                                                p,
                                                            )
                                                        {
                                                            ask(CellAsk::Card(
                                                                CardCommand::Priority(to),
                                                            ));
                                                        }
                                                    });
                                                    cells.push(cell);
                                                }
                                                Col::Field(index) => {
                                                    let field = &fields[*index];
                                                    let value = &row_data.fields[*index].0;
                                                    let typing = editing.as_mut().filter(|edit| {
                                                        edit.card == id
                                                            && edit.field == Some(field.id)
                                                    });
                                                    if let Some(edit) = typing {
                                                        if let Some(keep) = cell_typing(ui, edit) {
                                                            ask(CellAsk::EndEdit(keep));
                                                        }
                                                        return;
                                                    }
                                                    let cell = cell_button(ui, id, &field.name, p);
                                                    if value.is_empty() {
                                                        nothing(ui, p);
                                                    } else {
                                                        let text =
                                                            RichText::new(value).size(12.5);
                                                        ui.add(
                                                            egui::Label::new(text.color(p.ink))
                                                                .selectable(false)
                                                                .truncate(),
                                                        );
                                                    }
                                                    if field.kind == FieldKind::Choice {
                                                        if let Some(choice) =
                                                            choice_menu(&cell, field, value)
                                                        {
                                                            ask(CellAsk::Choice(field.id, choice));
                                                        }
                                                    } else if cell.clicked() {
                                                        ask(CellAsk::Edit(CellEdit {
                                                            card: id,
                                                            field: Some(field.id),
                                                            text: value.clone(),
                                                            focus: true,
                                                        }));
                                                    }
                                                    cells.push(cell);
                                                }
                                                Col::Checklist => {
                                                    progress_cell(ui, row_data.progress, p);
                                                }
                                                Col::Created if row_data.created > 0 => {
                                                    let day =
                                                        crate::model::date_of(row_data.created);
                                                    muted(ui, &format_day(day, today), p);
                                                }
                                                Col::Created => nothing(ui, p),
                                            });
                                        }
                                        let response = row.response();
                                        if response.hovered() {
                                            ui_cursor(&response);
                                        }
                                        if response.clicked()
                                            && cells.iter().all(|cell| !cell.clicked())
                                        {
                                            ask(CellAsk::Card(CardCommand::Open));
                                        }
                                        cells.push(response);
                                        for response in cells {
                                            response.context_menu(|ui| {
                                                if let Some(command) =
                                                    card_menu(ui, &self.board, id, today, p)
                                                {
                                                    ask(CellAsk::Card(command));
                                                }
                                            });
                                        }
                                    });
                                }
                            });
                        for (index, (cell, clip, row)) in titles.iter().enumerate() {
                            if cell.left() >= view.left() - 1.0 {
                                break;
                            }
                            // The title column stays in sight, a little
                            // narrower than it is.
                            let width = cell.width().min(view.width() * 0.4);
                            let place = egui::Rect::from_min_size(
                                egui::pos2(view.left(), cell.top()),
                                vec2(width, cell.height()),
                            );
                            let shown = place
                                .expand2(vec2(0.0, 2.0))
                                .intersect(clip.with_min_x(view.left()).with_max_x(view.right()));
                            if !shown.is_positive() {
                                continue;
                            }
                            let mut ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .id_salt(("frozen", index))
                                    .max_rect(place.shrink2(vec2(6.0, 0.0)))
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            ui.set_clip_rect(shown);
                            let over = ui.interact(
                                shown,
                                egui::Id::unique(("frozen-title", index)),
                                Sense::click(),
                            );
                            let ground = if over.hovered() && row.is_some() {
                                p.hover
                            } else {
                                p.card
                            };
                            ui.painter().rect_filled(shown, 0, ground);
                            let edge = Stroke::new(1.0, p.line_strong);
                            ui.painter().vline(shown.right(), shown.y_range(), edge);
                            match row {
                                Some(row) => {
                                    frozen_title(&mut ui, row, p);
                                    if over.clicked() {
                                        let open = CellAsk::Card(CardCommand::Open);
                                        asked = Some((row.id, open));
                                    }
                                    ui_cursor_on(&over);
                                }
                                None => {
                                    if let Some((_, _, Some(next))) = titles.get(index + 1) {
                                        let list = next.list_index;
                                        let count = rows
                                            .iter()
                                            .filter(|row| row.list_index == list)
                                            .count();
                                        group_cell(&mut ui, next, count, p);
                                    }
                                }
                            }
                        }
                    });
            });
        self.table_sort = sort;
        if let Some((key, hidden)) = hide
            && self.board.hide_table_column(project_id, &key, hidden)
        {
            self.touch();
        }
        let ctx = ui.ctx().clone();
        let mut end = None;
        match asked {
            Some((id, CellAsk::Card(command))) => {
                self.run_card_command(&ctx, project_id, id, command);
            }
            Some((_, CellAsk::Edit(edit))) => {
                // Going straight to another cell keeps what this one says.
                end = editing.replace(edit);
            }
            Some((id, CellAsk::Choice(field, value))) => {
                let text = value.unwrap_or_default();
                if self.board.set_field_value(project_id, id, field, &text) {
                    self.touch();
                }
            }
            Some((_, CellAsk::EndEdit(true))) => end = editing.take(),
            Some((_, CellAsk::EndEdit(false))) => editing = None,
            None => {}
        }
        if let Some(edit) = end {
            let changed = match edit.field {
                None => self.board.rename_card(project_id, edit.card, &edit.text),
                Some(field) => self
                    .board
                    .set_field_value(project_id, edit.card, field, &edit.text),
            };
            if changed {
                self.touch();
            }
        }
        self.table_edit = editing;
        if add {
            self.open_quick_add(false);
        }
    }
}

/// The least room the titles get.
const TITLE_WIDTH: f32 = 260.0;

/// Makes a whole cell a button of its own, over the row.
fn cell_button(ui: &mut egui::Ui, card: u64, name: &str, p: Palette) -> egui::Response {
    let cell = ui.max_rect().expand2(vec2(2.0, 0.0));
    let id = egui::Id::unique(("table-cell", card, name));
    let response = ui
        .interact(cell, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
        let line = Stroke::new(1.0, p.line_strong);
        ui.painter().rect_stroke(
            cell.shrink2(vec2(0.0, 3.0)),
            5,
            line,
            egui::StrokeKind::Inside,
        );
    }
    ui.add_space(4.0);
    response
}

/// The box a title or a field is typed in. `Some(true)` once it is done,
/// `Some(false)` when Escape takes it back.
fn cell_typing(ui: &mut egui::Ui, edit: &mut CellEdit) -> Option<bool> {
    let field = ui.add(
        egui::TextEdit::singleline(&mut edit.text)
            .id_salt(("table-edit", edit.card, edit.field))
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(6, 4)),
    );
    if std::mem::take(&mut edit.focus) {
        field.request_focus();
        return None;
    }
    if field.has_focus() {
        return None;
    }
    Some(!ui.input(|input| input.key_pressed(egui::Key::Escape)))
}

fn choice_menu(cell: &egui::Response, field: &Field, value: &str) -> Option<Option<String>> {
    let mut chosen = None;
    egui::Popup::menu(cell).show(|ui| {
        ui.set_min_width(150.0);
        let none = egui::Button::new("—").selected(value.is_empty());
        if ui.add(none).clicked() {
            chosen = Some(None);
        }
        for option in &field.options {
            let button = egui::Button::new(option).selected(option == value);
            if ui.add(button).clicked() {
                chosen = Some(Some(option.clone()));
            }
        }
    });
    chosen
}

/// A calendar and the usual days, under a due date's cell. The inner `None`
/// takes the date away.
fn due_popup(
    cell: &egui::Response,
    due: Option<NaiveDate>,
    today: NaiveDate,
    p: Palette,
) -> Option<Option<NaiveDate>> {
    let month_id = cell.id.with("month");
    let first = |day: NaiveDate| chrono::Datelike::with_day(&day, 1).unwrap_or(day);
    let mut chosen = None;
    let shown = egui::Popup::from_toggle_button_response(cell)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .width(236.0)
        .show(|ui| {
            ui.set_width(236.0);
            let start = first(due.unwrap_or(today));
            let mut month = ui.data(|d| d.get_temp(month_id)).unwrap_or(start);
            if let Some(day) = crate::widgets::calendar(ui, &mut month, due, today, p) {
                chosen = Some(Some(day));
            }
            ui.data_mut(|d| d.insert_temp(month_id, month));
            ui.separator();
            if let Some(day) = crate::app::due_rows(ui, today, due.is_some()) {
                chosen = Some(day);
            }
            if chosen.is_some() {
                ui.close();
            }
        });
    if shown.is_none() {
        cell.ctx.data_mut(|d| d.remove::<NaiveDate>(month_id));
    }
    chosen
}

fn nothing(ui: &mut egui::Ui, p: Palette) {
    ui.add(egui::Label::new(RichText::new("·").color(p.text_tertiary)).selectable(false));
}

fn muted(ui: &mut egui::Ui, text: &str, p: Palette) {
    let text = RichText::new(text).size(12.5).color(p.text_secondary);
    ui.add(egui::Label::new(text).selectable(false).truncate());
}

fn group_cell(ui: &mut egui::Ui, row: &Row, count: usize, p: Palette) {
    let text = RichText::new(format!("{} · {count}", row.list))
        .font(semibold(12.5))
        .color(p.text_secondary);
    ui.add(egui::Label::new(text).selectable(false).truncate());
}

fn label_cell(ui: &mut egui::Ui, labels: &[(String, u8)], p: Palette) {
    if labels.is_empty() {
        nothing(ui, p);
    }
    ui.spacing_mut().item_spacing.x = 4.0;
    for (name, color) in labels {
        let (dot, _) = ui.allocate_exact_size(vec2(7.0, 7.0), Sense::hover());
        ui.painter()
            .circle_filled(dot.center(), 3.5, label_color(*color));
        let text = RichText::new(name).size(12.0).color(p.text_secondary);
        ui.add(egui::Label::new(text).selectable(false));
        ui.add_space(4.0);
    }
}

fn due_cell(ui: &mut egui::Ui, row: &Row, p: Palette) {
    let (Some(_), Some(state)) = (row.due, row.state) else {
        return nothing(ui, p);
    };
    let (fill, color) = due_colors(state, p);
    let side = if fill == Color32::TRANSPARENT { 0 } else { 6 };
    Frame::new()
        .fill(fill)
        .corner_radius(4)
        .inner_margin(Margin::symmetric(side, 1))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(icon(due_icon(state), 11.0, color));
                let text = RichText::new(&row.due_text).size(12.0).color(color);
                ui.add(egui::Label::new(text).selectable(false));
            });
        });
}

/// The title, cut short where it has to be, and the counts after it. True
/// when its pencil was clicked, which shows under the pointer.
fn title_cell(ui: &mut egui::Ui, row: &Row, p: Palette) -> bool {
    let mut edit = false;
    let hovered = ui.rect_contains_pointer(ui.max_rect());
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if hovered {
            edit = crate::widgets::small_icon(ui, icons::PENCIL, p)
                .on_hover_text(t().edit_title)
                .clicked();
        }
        for (glyph, count) in [
            (icons::COMMENT, row.comments),
            (icons::PAPERCLIP, row.attachments),
        ] {
            if count > 0 {
                ui.label(
                    RichText::new(count.to_string())
                        .size(11.5)
                        .color(p.text_tertiary),
                );
                ui.label(icon(glyph, 11.0, p.text_tertiary));
                ui.add_space(4.0);
            }
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let title = RichText::new(&row.title).size(13.0).color(p.ink);
            ui.add(egui::Label::new(title).selectable(false).truncate());
        });
    });
    edit
}

/// The title alone, for the copy that stays in sight.
fn frozen_title(ui: &mut egui::Ui, row: &Row, p: Palette) {
    let title = RichText::new(&row.title).size(13.0).color(p.ink);
    ui.add(egui::Label::new(title).selectable(false).truncate());
}

fn ui_cursor_on(response: &egui::Response) {
    if response.hovered() {
        ui_cursor(response);
    }
}

fn ui_cursor(response: &egui::Response) {
    response.ctx.set_cursor_icon(CursorIcon::PointingHand);
}

fn progress_cell(ui: &mut egui::Ui, progress: Option<(usize, usize)>, p: Palette) {
    let Some((done, total)) = progress else {
        ui.label(RichText::new("·").color(p.text_tertiary));
        return;
    };
    let (bar, _) = ui.allocate_exact_size(vec2(48.0, 5.0), Sense::hover());
    ui.painter().rect_filled(bar, 3, p.hover);
    let share = done as f32 / total.max(1) as f32;
    let filled = egui::Rect::from_min_size(bar.min, vec2(bar.width() * share, bar.height()));
    ui.painter()
        .rect_filled(filled, 3, if done == total { p.success } else { p.ink });
    ui.label(
        RichText::new(format!("{done}/{total}"))
            .size(12.0)
            .color(if done == total {
                p.success
            } else {
                p.text_secondary
            }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(title: &str, list_index: usize, position: usize, due: Option<u32>, created: i64) -> Row {
        Row {
            id: (list_index * 10 + position) as u64,
            title: title.into(),
            list: format!("L{list_index}"),
            list_index,
            position,
            labels: Vec::new(),
            due: due.and_then(|day| NaiveDate::from_ymd_opt(2026, 12, day)),
            due_key: due
                .and_then(|day| NaiveDate::from_ymd_opt(2026, 12, day))
                .map(|day| (day, crate::model::TimeOfDay::default())),
            due_text: String::new(),
            state: None,
            progress: None,
            priority: 0,
            attachments: 0,
            comments: 0,
            created,
            fields: Vec::new(),
        }
    }

    fn titles(rows: &[Row]) -> Vec<&str> {
        rows.iter().map(|row| row.title.as_str()).collect()
    }

    #[test]
    fn sorting_keeps_empty_dates_last_and_groups_by_list() {
        let mut rows = vec![
            row("c", 1, 0, Some(3), 3),
            row("a", 0, 1, None, 1),
            row("b", 0, 0, Some(9), 2),
            row("d", 1, 1, Some(1), 4),
        ];
        let mut sort = TableSort {
            key: SortKey::Due,
            descending: false,
            group_by_list: false,
        };
        sort_rows(&mut rows, sort);
        assert_eq!(titles(&rows), ["d", "c", "b", "a"]);

        sort.descending = true;
        sort_rows(&mut rows, sort);
        assert_eq!(titles(&rows), ["b", "c", "d", "a"], "no date stays last");

        sort.group_by_list = true;
        sort_rows(&mut rows, sort);
        assert_eq!(titles(&rows), ["b", "a", "c", "d"]);

        sort = TableSort::default();
        sort_rows(&mut rows, sort);
        assert_eq!(titles(&rows), ["b", "a", "c", "d"], "board order");
    }

    #[test]
    fn titles_sort_ignoring_case_and_dotted_i() {
        let mut rows = vec![
            row("İnce", 0, 0, None, 0),
            row("apple", 0, 1, None, 0),
            row("Banana", 0, 2, None, 0),
        ];
        sort_rows(
            &mut rows,
            TableSort {
                key: SortKey::Title,
                descending: false,
                group_by_list: false,
            },
        );
        assert_eq!(titles(&rows), ["apple", "Banana", "İnce"]);
    }
}
