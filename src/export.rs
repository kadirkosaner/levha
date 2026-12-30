//! Export the board as a Levha JSON file, restore one from disk, and save
//! a project's cards as CSV for a spreadsheet.

use chrono::Local;
use eframe::egui;

use crate::app::LevhaApp;
use crate::i18n::{Lang, t};
use crate::model::{Project, date_of};
use crate::store;

impl LevhaApp {
    /// Asks where to put a copy of the board and settings, then writes it.
    pub(crate) fn start_export(&mut self, ctx: &egui::Context) {
        let today = Local::now().date_naive();
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Levha JSON", &["json"])
            .set_file_name(store::export_file_name(today))
            .save_file()
        else {
            return;
        };
        let text = match store::save(&path, &self.board, self.prefs) {
            Ok(()) => t().export_done,
            Err(_) => t().export_failed,
        };
        self.note(ctx, text);
    }

    /// Asks where to save the open project as CSV, then writes it.
    pub(crate) fn start_csv_export(&mut self, ctx: &egui::Context) {
        let Some(project) = self.board.active() else {
            return;
        };
        let name = file_name(&project.name);
        let today = Local::now().date_naive();
        let Some(path) = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_file_name(format!("{name} {today}.csv"))
            .save_file()
        else {
            return;
        };
        let text = project_csv(project, separator(crate::i18n::current()));
        let note = match std::fs::write(&path, text) {
            Ok(()) => t().export_done,
            Err(_) => t().export_failed,
        };
        self.note(ctx, note);
    }

    /// Asks for a Levha JSON file and replaces the board with it. Ctrl+Z undoes.
    /// Returns true when the board was replaced, so settings can close.
    pub(crate) fn start_restore_file(&mut self, ctx: &egui::Context) -> bool {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Levha JSON", &["json"])
            .pick_file()
        else {
            return false;
        };
        match store::read_backup(&path) {
            Some(board) => {
                self.replace_board(board);
                // A backup taken with 1.6+ may have a sibling `-files` folder.
                let _ = store::restore_attachments(&self.path, &path);
                self.note(ctx, t().restored_backup);
                true
            }
            None => {
                self.note(ctx, t().backup_unreadable);
                false
            }
        }
    }
}

/// A project's name as part of a file name.
pub(crate) fn file_name(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    name.trim().to_owned()
}

/// Excel splits CSV on the list separator of the computer's region, which
/// is a semicolon where numbers are written with a decimal comma.
pub(crate) fn separator(lang: Lang) -> char {
    match lang {
        Lang::En | Lang::Ja | Lang::Zh | Lang::ZhHant | Lang::Ko => ',',
        _ => ';',
    }
}

/// The project's cards, list by list, one row each, with a header row in
/// the interface language. Archived cards are left out. Starts with a byte
/// order mark so Excel reads it as UTF-8.
pub(crate) fn project_csv(project: &Project, sep: char) -> String {
    let mut header: Vec<String> = [
        t().card,
        t().list_fallback,
        t().labels,
        t().start_date,
        t().due_date,
        t().due_time,
        t().csv_done,
        t().checklist,
        t().description,
        t().created_column,
        t().priority,
        t().estimate,
        t().time_worked,
    ]
    .iter()
    .map(|text| (*text).to_owned())
    .collect();
    header.extend(project.fields.iter().map(|field| field.name.clone()));
    let mut out = String::from("\u{feff}");
    push_row(&mut out, &header, sep);
    for column in project
        .column_order
        .iter()
        .filter_map(|id| project.columns.get(id))
    {
        for card in column
            .card_ids
            .iter()
            .filter_map(|id| project.cards.get(id))
        {
            let labels: Vec<&str> = card
                .labels
                .iter()
                .filter_map(|id| project.labels.iter().find(|label| label.id == *id))
                .map(|label| label.name.as_str())
                .filter(|name| !name.is_empty())
                .collect();
            let day = |date: Option<chrono::NaiveDate>| {
                date.map(|date| date.format("%Y-%m-%d").to_string())
                    .unwrap_or_default()
            };
            let mut row = vec![
                card.title.clone(),
                column.title.clone(),
                labels.join(", "),
                day(card.start),
                day(card.due),
                card.due_time.map(|time| time.label()).unwrap_or_default(),
                if card.due_done {
                    "✓".to_owned()
                } else {
                    String::new()
                },
                // The mark keeps spreadsheets from reading "1/3" as a date.
                card.progress()
                    .map(|(done, total)| format!("{done}/{total} ✓"))
                    .unwrap_or_default(),
                card.note.clone(),
                if card.created_at > 0 {
                    day(Some(date_of(card.created_at)))
                } else {
                    String::new()
                },
            ];
            let minutes = |minutes: i64| match minutes {
                0 => String::new(),
                some => crate::timelog::clock(some * 60),
            };
            row.push(match card.priority {
                0 => String::new(),
                priority => t().priority_names[usize::from(priority)].to_owned(),
            });
            row.push(minutes(card.estimate.map_or(0, i64::from)));
            row.push(minutes(card.worked(crate::store::now_unix()) / 60));
            row.extend(
                project
                    .fields
                    .iter()
                    .map(|field| card.fields.get(&field.id).cloned().unwrap_or_default()),
            );
            push_row(&mut out, &row, sep);
        }
    }
    out
}

fn push_row(out: &mut String, cells: &[String], sep: char) {
    for (index, cell) in cells.iter().enumerate() {
        if index > 0 {
            out.push(sep);
        }
        // A leading = + - @ would run as a formula in a spreadsheet.
        let cell = if cell.starts_with(['=', '+', '-', '@'])
            && crate::model::parse_number(cell).is_none()
        {
            format!("'{cell}")
        } else {
            cell.clone()
        };
        if cell.contains([sep, '"', '\n', '\r']) {
            out.push('"');
            out.push_str(&cell.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(&cell);
        }
    }
    out.push_str("\r\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Board, FieldKind};

    #[test]
    fn csv_quotes_what_needs_it_and_adds_the_fields() {
        let mut board = Board::empty();
        let project = board.add_project("Shop");
        let column = board.projects[&project].column_order[0];
        let card = board
            .add_card(project, column, "Milk; \"fresh\"", "line one\nline two", 0)
            .unwrap();
        board.add_card(project, column, "=SUM(A1)", "", 0).unwrap();
        let amount = board
            .add_field(project, "Amount", FieldKind::Number, "")
            .unwrap();
        let mut draft = board.projects[&project].cards[&card].clone();
        draft.fields.insert(amount, "-12,5".into());
        board.save_card(project, &draft);

        let csv = project_csv(&board.projects[&project], ';');
        let lines: Vec<&str> = csv.split("\r\n").collect();
        assert!(lines[0].starts_with('\u{feff}'));
        assert!(lines[0].ends_with(";Amount"));
        assert!(
            lines[1].starts_with("\"Milk; \"\"fresh\"\"\";"),
            "{}",
            lines[1]
        );
        assert!(lines[1].contains("\"line one\nline two\""));
        assert!(
            lines[1].ends_with(";-12,5"),
            "a negative number isn't a formula"
        );
        assert!(lines[2].starts_with("'=SUM(A1);"), "{}", lines[2]);
        assert_eq!(lines.len(), 4, "header, two cards, and the empty end");
    }
}
