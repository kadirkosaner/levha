//! The table view of a project: every card on the board as a row, sortable
//! by column and optionally grouped by list. The search and filter hide
//! rows here rather than dimming them, since a table has no layout to keep.

use std::cmp::Ordering;

use chrono::NaiveDate;
use eframe::egui::{
    self, Align, Color32, CursorIcon, Frame, Layout, Margin, RichText, Sense, Stroke, vec2,
};
use egui_extras::{Column, TableBuilder};

use crate::app::{CardCommand, LevhaApp, card_menu};
use crate::i18n::{fill, t};
use crate::icons::{self, icon};
use crate::model::{Card, DueState, format_day};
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
        let field_names: Vec<String> = project
            .fields
            .iter()
            .map(|field| field.name.clone())
            .collect();
        let mut sort = self.table_sort;
        if matches!(sort.key, SortKey::Field(index) if index >= field_names.len()) {
            sort.key = SortKey::Position;
        }
        sort_rows(&mut rows, sort);

        // Count and grouping above the table.
        ui.horizontal(|ui| {
            ui.set_height(30.0);
            ui.label(
                RichText::new(fill(t().table_count, &[&rows.len()]))
                    .size(12.5)
                    .color(p.text_secondary),
            );
            ui.add_space(12.0);
            ui.checkbox(&mut sort.group_by_list, t().group_by_list);
        });
        ui.add_space(4.0);

        let mut asked = None;
        let mut add = false;
        let grouped = sort.group_by_list;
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
                let width = ui.available_width();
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
                // Custom fields can make the table wider than the window.
                let wide = 260.0
                    + if grouped { 0.0 } else { 130.0 }
                    + 120.0
                    + 110.0
                    + 210.0
                    + 120.0 * field_names.len() as f32;
                egui::ScrollArea::horizontal()
                    .id_salt(("card-table-x", project_id))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_width(wide);
                        let mut table = TableBuilder::new(ui)
                            .id_salt(("card-table", project_id, field_names.len(), grouped))
                            .striped(false)
                            .resizable(true)
                            .sense(Sense::click())
                            .cell_layout(Layout::left_to_right(Align::Center))
                            .column(Column::remainder().at_least(260.0).clip(true));
                        // The groups name the list already.
                        if !grouped {
                            table = table.column(Column::initial(130.0).at_least(80.0).clip(true));
                        }
                        table = table
                            .column(
                                Column::initial((width * 0.2).clamp(120.0, 220.0))
                                    .at_least(80.0)
                                    .clip(true),
                            )
                            .column(Column::initial(110.0).at_least(80.0));
                        for _ in &field_names {
                            table = table.column(Column::initial(120.0).at_least(60.0).clip(true));
                        }
                        table
                            .column(Column::initial(110.0).at_least(70.0))
                            .column(Column::initial(100.0).at_least(80.0))
                            .header(32.0, |mut row| {
                                row.col(|ui| header(ui, SortKey::Title, t().card, &mut sort));
                                if !grouped {
                                    row.col(|ui| {
                                        header(ui, SortKey::List, t().list_fallback, &mut sort)
                                    });
                                }
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(crate::i18n::upper(t().labels))
                                            .font(semibold(11.0))
                                            .color(p.text_secondary),
                                    );
                                });
                                row.col(|ui| header(ui, SortKey::Due, t().due_date, &mut sort));
                                for (index, name) in field_names.iter().enumerate() {
                                    row.col(|ui| {
                                        header(ui, SortKey::Field(index), name, &mut sort)
                                    });
                                }
                                row.col(|ui| {
                                    header(ui, SortKey::Progress, t().checklist, &mut sort)
                                });
                                row.col(|ui| {
                                    header(ui, SortKey::Created, t().created_column, &mut sort)
                                });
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
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} · {count}",
                                                        row_data.list
                                                    ))
                                                    .font(semibold(12.5))
                                                    .color(p.text_secondary),
                                                );
                                            });
                                            for _ in 0..4 + field_names.len() {
                                                row.col(|_| {});
                                            }
                                        });
                                    }
                                    body.row(34.0, |mut row| {
                                        row.col(|ui| {
                                            ui.add_space(if grouped { 10.0 } else { 0.0 });
                                            title_cell(ui, row_data, p);
                                        });
                                        if !grouped {
                                            row.col(|ui| {
                                                let list = RichText::new(&row_data.list)
                                                    .size(12.5)
                                                    .color(p.text_secondary);
                                                ui.add(egui::Label::new(list).truncate());
                                            });
                                        }
                                        row.col(|ui| {
                                            ui.spacing_mut().item_spacing.x = 8.0;
                                            for (name, color) in &row_data.labels {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 4.0;
                                                    let (dot, _) = ui.allocate_exact_size(
                                                        vec2(7.0, 7.0),
                                                        Sense::hover(),
                                                    );
                                                    ui.painter().circle_filled(
                                                        dot.center(),
                                                        3.5,
                                                        label_color(*color),
                                                    );
                                                    ui.label(
                                                        RichText::new(name)
                                                            .size(12.0)
                                                            .color(p.text_secondary),
                                                    );
                                                });
                                            }
                                        });
                                        row.col(|ui| {
                                            if let (Some(_), Some(state)) =
                                                (row_data.due, row_data.state)
                                            {
                                                let (fill, color) = due_colors(state, p);
                                                Frame::new()
                                                    .fill(fill)
                                                    .corner_radius(4)
                                                    .inner_margin(Margin::symmetric(
                                                        if fill == Color32::TRANSPARENT {
                                                            0
                                                        } else {
                                                            6
                                                        },
                                                        1,
                                                    ))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing.x = 4.0;
                                                            ui.label(icon(
                                                                due_icon(state),
                                                                11.0,
                                                                color,
                                                            ));
                                                            ui.label(
                                                                RichText::new(&row_data.due_text)
                                                                    .size(12.0)
                                                                    .color(color),
                                                            );
                                                        });
                                                    });
                                            } else {
                                                ui.label(RichText::new("·").color(p.text_tertiary));
                                            }
                                        });
                                        for (value, _) in &row_data.fields {
                                            row.col(|ui| {
                                                let (text, color) = if value.is_empty() {
                                                    ("·", p.text_tertiary)
                                                } else {
                                                    (value.as_str(), p.ink)
                                                };
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(text).size(12.5).color(color),
                                                    )
                                                    .truncate(),
                                                );
                                            });
                                        }
                                        row.col(|ui| progress_cell(ui, row_data.progress, p));
                                        row.col(|ui| {
                                            let created = if row_data.created > 0 {
                                                format_day(
                                                    crate::model::date_of(row_data.created),
                                                    today,
                                                )
                                            } else {
                                                "·".to_owned()
                                            };
                                            ui.label(
                                                RichText::new(created)
                                                    .size(12.0)
                                                    .color(p.text_secondary),
                                            );
                                        });
                                        let response = row.response();
                                        if response.hovered() {
                                            ui_cursor(&response);
                                        }
                                        if response.clicked() {
                                            asked = Some((row_data.id, CardCommand::Open));
                                        }
                                        response.context_menu(|ui| {
                                            let id = row_data.id;
                                            if let Some(command) =
                                                card_menu(ui, &self.board, id, today, p)
                                            {
                                                asked = Some((id, command));
                                            }
                                        });
                                    });
                                }
                            });
                    });
            });
        self.table_sort = sort;
        if let Some((id, command)) = asked {
            let ctx = ui.ctx().clone();
            self.run_card_command(&ctx, project_id, id, command);
        }
        if add {
            self.open_quick_add(false);
        }
    }
}

/// The title, cut short where it has to be, and the counts after it.
fn title_cell(ui: &mut egui::Ui, row: &Row, p: Palette) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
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
            ui.add(egui::Label::new(title).truncate());
        });
    });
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
