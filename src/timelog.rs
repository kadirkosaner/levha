//! Time worked on cards: a timer, entries typed in by hand, and totals.

use crate::model::{Board, Card, TimeEntry};

/// A timer stopped sooner than this was started by mistake.
const SHORTEST: i64 = 10;
/// A timer left running, say over a holiday, counts at most this much.
const LONGEST: i64 = 999 * 3600;
const MAX_ENTRIES: usize = 500;

impl Card {
    /// Seconds worked, with the running timer up to `now`.
    pub fn worked(&self, now: i64) -> i64 {
        let logged: i64 = self
            .time_log
            .iter()
            .map(|entry| i64::from(entry.seconds))
            .sum();
        let running = self
            .timer_since
            .map_or(0, |since| (now - since).clamp(0, LONGEST));
        logged + running
    }

    fn log_time(&mut self, entry: TimeEntry) {
        if self.time_log.len() >= MAX_ENTRIES {
            // The two oldest become one, so the total stays right.
            let first = self.time_log.remove(0);
            let next = &mut self.time_log[0];
            next.seconds = next.seconds.saturating_add(first.seconds);
        }
        self.time_log.push(entry);
    }
}

impl Board {
    /// The card whose timer runs, with its project.
    pub fn running_timer(&self) -> Option<(u64, u64)> {
        self.projects.values().find_map(|project| {
            project
                .cards
                .values()
                .find(|card| card.timer_since.is_some())
                .map(|card| (project.id, card.id))
        })
    }

    /// Starts a card's timer. One runs at a time, so any other stops first.
    pub fn start_timer(&mut self, project: u64, card: u64, now: i64) -> bool {
        if self
            .card(project, card)
            .is_none_or(|c| c.timer_since.is_some())
        {
            return false;
        }
        while let Some((project, card)) = self.running_timer() {
            self.stop_timer(project, card, now);
        }
        if let Some(card) = self.card_mut(project, card) {
            card.timer_since = Some(now);
        }
        true
    }

    /// Timers started on two computers before they synced: the last one goes
    /// on, the others end where it began. Time already logged for the same
    /// start isn't logged again.
    pub fn keep_one_timer(&mut self) {
        let mut running: Vec<(i64, u64, u64)> = self
            .projects
            .values()
            .flat_map(|project| project.cards.values().map(move |card| (project.id, card)))
            .filter_map(|(project, card)| Some((card.timer_since?, card.id, project)))
            .collect();
        running.sort_unstable();
        let Some((last, ..)) = running.pop() else {
            return;
        };
        for (since, card, project) in running {
            let logged = self
                .card(project, card)
                .is_some_and(|card| card.time_log.iter().any(|entry| entry.at == since));
            if logged {
                if let Some(card) = self.card_mut(project, card) {
                    card.timer_since = None;
                }
            } else {
                self.stop_timer(project, card, last);
            }
        }
    }

    pub fn stop_timer(&mut self, project: u64, card: u64, now: i64) -> bool {
        let Some(since) = self
            .card_mut(project, card)
            .and_then(|card| card.timer_since.take())
        else {
            return false;
        };
        let seconds = (now - since).min(LONGEST);
        if seconds >= SHORTEST {
            let id = self.alloc();
            if let Some(card) = self.card_mut(project, card) {
                card.log_time(TimeEntry {
                    id,
                    at: since,
                    seconds: seconds as u32,
                });
            }
        }
        true
    }

    /// Time typed in by hand, ending at `now`.
    pub fn add_time(&mut self, project: u64, card: u64, minutes: u32, now: i64) -> bool {
        let seconds = i64::from(minutes) * 60;
        if seconds == 0 || seconds > LONGEST || self.card(project, card).is_none() {
            return false;
        }
        let id = self.alloc();
        if let Some(card) = self.card_mut(project, card) {
            card.log_time(TimeEntry {
                id,
                at: now - seconds,
                seconds: seconds as u32,
            });
        }
        true
    }

    pub fn remove_time(&mut self, project: u64, card: u64, entry: u64) -> bool {
        let Some(card) = self.card_mut(project, card) else {
            return false;
        };
        let before = card.time_log.len();
        card.time_log.retain(|other| other.id != entry);
        card.time_log.len() != before
    }
}

/// Time as people type it, in minutes: "90", "1:30", "1.5h", "1h 30m",
/// "2 sa 15 dk", "45m". A bare number is minutes.
pub fn parse_minutes(text: &str) -> Option<u32> {
    let text = text.trim().to_lowercase().replace(',', ".");
    if let Some((hours, minutes)) = text.split_once(':') {
        let (hours, minutes): (u32, u32) =
            (hours.trim().parse().ok()?, minutes.trim().parse().ok()?);
        return (minutes < 60)
            .then(|| hours.checked_mul(60)?.checked_add(minutes))
            .flatten()
            .filter(|minutes| *minutes > 0);
    }
    let mut total = 0.0_f64;
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(rest.len());
        let number: f64 = rest[..end].parse().ok()?;
        rest = rest[end..].trim_start();
        let end = rest
            .find(|c: char| c.is_ascii_digit() || c.is_whitespace())
            .unwrap_or(rest.len());
        total += number
            * match rest[..end].trim_end_matches('.').chars().next() {
                None | Some('m' | 'd') => 1.0,
                Some('h' | 's') => 60.0,
                _ => return None,
            };
        rest = rest[end..].trim_start();
    }
    let minutes = total.round();
    (minutes >= 1.0 && minutes <= f64::from(crate::model::MAX_ESTIMATE)).then_some(minutes as u32)
}

/// "1:05" for an hour and five minutes; the same in every language.
pub fn clock(seconds: i64) -> String {
    let minutes = seconds.max(0) / 60;
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_read_the_ways_people_type_it() {
        for (text, minutes) in [
            ("90", 90),
            ("1:30", 90),
            ("1.5h", 90),
            ("1,5 sa", 90),
            ("1h 30m", 90),
            ("2 sa 15 dk", 135),
            ("45m", 45),
        ] {
            assert_eq!(parse_minutes(text), Some(minutes), "{text}");
        }
        for text in ["", "0", "abc", "1:75", "-5", "99999999", "1..2h"] {
            assert_eq!(parse_minutes(text), None, "{text}");
        }
    }

    #[test]
    fn only_one_timer_runs_and_short_ones_are_dropped() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let a = board.add_card(id, todo, "A", "", 0).unwrap();
        let b = board.add_card(id, todo, "B", "", 0).unwrap();
        assert!(board.start_timer(id, a, 1000));
        assert!(!board.start_timer(id, a, 1001));
        assert!(board.start_timer(id, b, 1600));
        assert_eq!(board.running_timer(), Some((id, b)));
        assert_eq!(board.card(id, a).unwrap().worked(9999), 600);
        assert_eq!(board.card(id, b).unwrap().worked(1660), 60);
        assert!(board.stop_timer(id, b, 1603));
        assert!(board.card(id, b).unwrap().time_log.is_empty());
        assert!(board.add_time(id, b, 30, 5000));
        assert_eq!(clock(board.card(id, b).unwrap().worked(0)), "0:30");
    }
}
