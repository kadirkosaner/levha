//! Due dates as a calendar file (iCalendar, RFC 5545) that Google Calendar,
//! Outlook and Apple Calendar can import.

use chrono::{Duration, NaiveDate};
use eframe::egui;

use crate::app::LevhaApp;
use crate::i18n::t;
use crate::model::{Card, Project};

/// How long a card with a time but no estimate takes.
const USUAL_MINUTES: u32 = 30;

impl LevhaApp {
    /// Asks where to save the dates of the open project, or of all of them.
    pub(crate) fn start_ics_export(&mut self, ctx: &egui::Context, all: bool) {
        let projects: Vec<&Project> = if all {
            self.board
                .project_order
                .iter()
                .filter_map(|id| self.board.projects.get(id))
                .collect()
        } else {
            self.board.active().into_iter().collect()
        };
        let Some(text) = calendar_file(&projects, chrono::Utc::now().naive_utc()) else {
            self.note(ctx, t().ics_empty);
            return;
        };
        let name = match projects.as_slice() {
            [project] if !all => crate::export::file_name(&project.name),
            _ => "Levha".to_owned(),
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("iCalendar", &["ics"])
            .set_file_name(format!("{name} {}.ics", self.today))
            .save_file()
        else {
            return;
        };
        let note = match std::fs::write(&path, text) {
            Ok(()) => t().export_done,
            Err(_) => t().export_failed,
        };
        self.note(ctx, note);
    }
}

/// Every unfinished card with a due date as an event, or `None` if there is
/// none. Archived cards are left out.
fn calendar_file(projects: &[&Project], now: chrono::NaiveDateTime) -> Option<String> {
    let mut out = String::new();
    push_line(&mut out, "BEGIN:VCALENDAR");
    push_line(&mut out, "VERSION:2.0");
    push_line(&mut out, "PRODID:-//Levha//Levha//EN");
    push_line(&mut out, "CALSCALE:GREGORIAN");
    let mut any = false;
    for project in projects {
        for column in project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
        {
            let cards = column
                .card_ids
                .iter()
                .filter_map(|id| project.cards.get(id));
            for card in cards.filter(|card| !card.due_done) {
                let Some(due) = card.due else { continue };
                any = true;
                let place = format!("{} · {}", project.name, column.title);
                push_event(&mut out, card, due, &place, now);
            }
        }
    }
    push_line(&mut out, "END:VCALENDAR");
    any.then_some(out)
}

fn push_event(
    out: &mut String,
    card: &Card,
    due: NaiveDate,
    place: &str,
    now: chrono::NaiveDateTime,
) {
    push_line(out, "BEGIN:VEVENT");
    // The same card keeps its id, so a newer file updates the old events.
    push_line(out, &format!("UID:card-{}@levha", card.id));
    push_line(out, &format!("DTSTAMP:{}", now.format("%Y%m%dT%H%M%SZ")));
    let start = card.start.filter(|start| *start < due);
    match (card.due_time, start) {
        (Some(time), None) => {
            // Local time wherever it is opened, as on the card.
            let day = due.format("%Y%m%d");
            push_line(
                out,
                &format!("DTSTART:{day}T{:02}{:02}00", time.hour, time.minute),
            );
            let minutes = card.estimate.unwrap_or(USUAL_MINUTES);
            push_line(out, &format!("DURATION:PT{minutes}M"));
        }
        _ => {
            // Whole days; the end is the day after the last one.
            let first = start.unwrap_or(due);
            let end = due + Duration::days(1);
            push_line(
                out,
                &format!("DTSTART;VALUE=DATE:{}", first.format("%Y%m%d")),
            );
            push_line(out, &format!("DTEND;VALUE=DATE:{}", end.format("%Y%m%d")));
        }
    }
    push_line(out, &format!("SUMMARY:{}", escape(&card.title)));
    let mut text = place.to_owned();
    if let (Some(time), Some(_)) = (card.due_time, start) {
        text = format!("{text}\n{}: {}", t().due_time, time.label());
    }
    if !card.note.trim().is_empty() {
        text = format!("{text}\n\n{}", card.note.trim());
    }
    push_line(out, &format!("DESCRIPTION:{}", escape(&text)));
    push_line(out, "END:VEVENT");
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' | ';' | ',' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            // A bare control character makes the whole file invalid.
            c if c.is_control() && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

/// Lines end in CRLF, and none is longer than 75 bytes: the rest goes on
/// after a line break and a space.
fn push_line(out: &mut String, line: &str) {
    let mut room = 75;
    for c in line.chars() {
        if c.len_utf8() > room {
            out.push_str("\r\n ");
            room = 74;
        }
        out.push(c);
        room -= c.len_utf8();
    }
    out.push_str("\r\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Board, TimeOfDay};

    #[test]
    fn dates_times_and_spans_become_events() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d);
        let now = day(1).unwrap().and_hms_opt(8, 0, 0).unwrap();
        assert!(calendar_file(&[&board.projects[&id]], now).is_none());
        let mut add = |title: &str, change: &dyn Fn(&mut Card)| {
            let card = board.add_card(id, todo, title, "", 0).unwrap();
            let mut draft = board.card(id, card).unwrap().clone();
            change(&mut draft);
            board.save_card(id, &draft);
        };
        add("Rent; now, please", &|c| c.due = day(31));
        add("Call", &|c| {
            c.due = day(3);
            c.due_time = Some(TimeOfDay::new(9, 5));
            c.estimate = Some(90);
        });
        add("Trip", &|c| {
            c.start = day(5);
            c.due = day(8);
        });
        add("Finished", &|c| {
            c.due = day(2);
            c.due_done = true;
        });
        add("No date", &|_| {});
        let text = calendar_file(&[&board.projects[&id]], now).unwrap();
        assert_eq!(text.matches("BEGIN:VEVENT").count(), 3);
        for line in [
            "SUMMARY:Rent\\; now\\, please",
            "DTSTART;VALUE=DATE:20261231",
            "DTEND;VALUE=DATE:20270101",
            "DTSTART:20261203T090500",
            "DURATION:PT90M",
            "DTSTART;VALUE=DATE:20261205",
            "DTEND;VALUE=DATE:20261209",
        ] {
            assert!(text.contains(&format!("{line}\r\n")), "{line}");
        }
    }

    #[test]
    fn long_lines_are_folded_between_letters() {
        let mut out = String::new();
        let line = format!("SUMMARY:{}", "ığüşöç漢字".repeat(20));
        push_line(&mut out, &line);
        assert!(out.trim_end().split("\r\n").all(|part| part.len() <= 75));
        assert_eq!(out.trim_end().replace("\r\n ", ""), line);
    }
}
