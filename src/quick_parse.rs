//! Reads what a new card's title says about the card itself: "Pay the bill
//! tomorrow 15:00 #urgent" is a card called "Pay the bill", due tomorrow at
//! three, with the label Urgent. Turkish and English words work whatever the
//! app's language is, and its own words for today, tomorrow and the months.
//!
//! Dates count at the end of the title, today and tomorrow at its start too;
//! in the middle they are taken as part of the sentence. What is as likely
//! to be a name ("Room at 12", "Black Friday", a score of 2:10) is left alone.

use chrono::{Datelike, Duration, NaiveDate};

use crate::filter::fold;
use crate::i18n::{Strings, t};
use crate::model::{Board, Card, Label, MAX_PRIORITY, TimeOfDay};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    pub title: String,
    pub due: Option<NaiveDate>,
    pub time: Option<TimeOfDay>,
    /// Only a time was typed, so the day was taken to be today.
    pub day_guessed: bool,
    pub labels: Vec<u64>,
    pub priority: u8,
}

impl Typed {
    /// Whether the title said anything besides a name.
    pub fn found(&self) -> bool {
        self.due.is_some() || self.time.is_some() || !self.labels.is_empty() || self.priority > 0
    }

    /// "Dec 31 15:00 · #Urgent · High", what the title was understood as.
    pub fn summary(&self, labels: &[Label], today: NaiveDate) -> String {
        let mut parts = Vec::new();
        if let Some(due) = self.due {
            let day = crate::model::format_day(due, today);
            parts.push(match self.time {
                Some(time) => format!("{day} {}", time.label()),
                None => day,
            });
        }
        for id in &self.labels {
            if let Some(label) = labels.iter().find(|label| label.id == *id) {
                parts.push(format!("#{}", label.name));
            }
        }
        if self.priority > 0 {
            parts.push(t().priority_names[usize::from(self.priority)].to_owned());
        }
        parts.join(" · ")
    }
}

/// A word made easy to compare: small letters, no Turkish dots, no commas.
fn plain(word: &str) -> String {
    fold(word)
        .trim_matches(|c: char| ",;".contains(c))
        .chars()
        .map(|c| match c {
            'ı' => 'i',
            'ş' => 's',
            'ğ' => 'g',
            'ü' => 'u',
            'ö' => 'o',
            'ç' => 'c',
            other => other,
        })
        .filter(|c| *c != '\u{307}')
        .collect()
}

const WEEKDAYS: [[&str; 4]; 7] = [
    ["monday", "pazartesi", "pazartesiye", "mon"],
    ["tuesday", "sali", "saliya", "tue"],
    ["wednesday", "carsamba", "carsambaya", "wed"],
    ["thursday", "persembe", "persembeye", "thu"],
    ["friday", "cuma", "cumaya", "fri"],
    ["saturday", "cumartesi", "cumartesiye", "sat"],
    ["sunday", "pazar", "pazara", "sun"],
];

const MONTHS: [[&str; 2]; 12] = [
    ["january", "ocak"],
    ["february", "subat"],
    ["march", "mart"],
    ["april", "nisan"],
    ["may", "mayis"],
    ["june", "haziran"],
    ["july", "temmuz"],
    ["august", "agustos"],
    ["september", "eylul"],
    ["october", "ekim"],
    ["november", "kasim"],
    ["december", "aralik"],
];

/// Today or tomorrow, which are two words in some languages ("i morgen").
fn near_day(words: &[&str], today: NaiveDate) -> Option<NaiveDate> {
    near_day_in(words, t(), today)
}

fn near_day_in(words: &[&str], strings: &Strings, today: NaiveDate) -> Option<NaiveDate> {
    let own = |text: &str| {
        text.split_whitespace()
            .map(plain)
            .eq(words.iter().map(|word| (*word).to_owned()))
    };
    let days = if matches!(words, ["today" | "bugun" | "bugune"]) || own(strings.today) {
        0
    } else if matches!(words, ["tomorrow" | "yarin" | "yarina"]) || own(strings.tomorrow) {
        1
    } else {
        return None;
    };
    today.checked_add_signed(Duration::days(days))
}

fn month(word: &str) -> Option<u32> {
    let known = MONTHS.iter().position(|names| names.contains(&word));
    let own = || t().months.iter().position(|name| plain(name) == word);
    known.or_else(own).map(|index| index as u32 + 1)
}

/// The next such day, this year or the one after.
fn day_of(day: u32, month: u32, today: NaiveDate) -> Option<NaiveDate> {
    // Up to eight years on, for the 29th of February.
    (0..=8)
        .filter_map(|years| NaiveDate::from_ymd_opt(today.year() + years, month, day))
        .find(|date| *date >= today)
}

fn after(count: &str, unit: &str, today: NaiveDate) -> Option<NaiveDate> {
    let count: i64 = count
        .parse()
        .ok()
        .filter(|count| (1..=999).contains(count))?;
    match unit {
        "day" | "days" | "gun" => today.checked_add_signed(Duration::days(count)),
        "week" | "weeks" | "hafta" => today.checked_add_signed(Duration::days(count * 7)),
        "month" | "months" | "ay" => {
            today.checked_add_months(chrono::Months::new(count.unsigned_abs() as u32))
        }
        _ => None,
    }
}

/// All of `words` as one date.
fn date(words: &[&str], today: NaiveDate) -> Option<NaiveDate> {
    if let Some(day) = near_day(words, today) {
        return Some(day);
    }
    match words {
        [word] => {
            if *word == "haftaya" {
                return today.checked_add_signed(Duration::days(7));
            }
            // Whole names only: "sat" and "sun" are words of their own.
            let weekday = WEEKDAYS.iter().position(|names| names[..3].contains(word));
            if let Some(index) = weekday {
                let ahead = (index as i64 + 6 - i64::from(today.weekday().num_days_from_monday()))
                    .rem_euclid(7)
                    + 1;
                return today.checked_add_signed(Duration::days(ahead));
            }
            if let Ok(date) = NaiveDate::parse_from_str(word, "%Y-%m-%d") {
                return Some(date).filter(|date| *date >= today && date.year() <= 9999);
            }
            let parts: Vec<&str> = word.split('.').collect();
            let number = |text: &str, digits: usize| {
                (text.len() == digits)
                    .then(|| text.parse::<u32>().ok())
                    .flatten()
            };
            match parts[..] {
                // Two digits each, so "version 2.1" stays a version.
                [day, month] => day_of(number(day, 2)?, number(month, 2)?, today),
                [day, month, year] => NaiveDate::from_ymd_opt(
                    number(year, 4)? as i32,
                    month.parse().ok()?,
                    day.parse().ok()?,
                )
                // A day long gone is part of the name: "Contract 01.02.2020".
                .filter(|date| *date >= today),
                _ => None,
            }
        }
        ["next", "week"] | ["gelecek", "hafta"] | ["onumuzdeki", "hafta"] => {
            today.checked_add_signed(Duration::days(7))
        }
        ["obur", "gun"] => today.checked_add_signed(Duration::days(2)),
        [
            "on" | "next" | "gelecek" | "onumuzdeki" | "this" | "bu",
            day,
        ]
        | [day, "gunu" | "gunune"]
            if WEEKDAYS.iter().any(|names| names.contains(day)) =>
        {
            let index = WEEKDAYS.iter().position(|names| names.contains(day))?;
            date(&[WEEKDAYS[index][0]], today)
        }
        [first, second] => {
            let day = |word: &str| word.trim_end_matches('.').parse::<u32>().ok();
            match (day(first), month(second), month(first), day(second)) {
                (Some(day), Some(month), _, _) | (_, _, Some(month), Some(day)) => {
                    day_of(day, month, today)
                }
                _ => None,
            }
        }
        ["in", count, unit] | [count, unit, "sonra" | "later"] => after(count, unit, today),
        [day, name, year] => {
            let year: i32 = year
                .parse()
                .ok()
                .filter(|year| (2000..=9999).contains(year))?;
            NaiveDate::from_ymd_opt(year, month(name)?, day.trim_end_matches('.').parse().ok()?)
                .filter(|date| *date >= today)
        }
        _ => None,
    }
}

/// All of `words` as a time of day.
fn time(words: &[&str]) -> Option<TimeOfDay> {
    match words {
        ["at" | "saat", rest] => time(&[rest]).or_else(|| {
            let hour: u8 = rest.parse().ok()?;
            (hour < 24).then(|| TimeOfDay::new(hour, 0))
        }),
        [word] => {
            let (word, shift) = if let Some(word) = word.strip_suffix("pm") {
                (word, Some(12))
            } else if let Some(word) = word.strip_suffix("am") {
                (word, Some(0))
            } else {
                (*word, None)
            };
            let (hour, minute) = match word.split_once(':') {
                Some((hour, minute)) if minute.len() == 2 => {
                    (hour.parse::<u8>().ok()?, minute.parse::<u8>().ok()?)
                }
                None if shift.is_some() => (word.parse::<u8>().ok()?, 0),
                _ => return None,
            };
            let hour = match shift {
                Some(shift) if (1..=12).contains(&hour) => hour % 12 + shift,
                Some(_) => return None,
                None => hour,
            };
            (hour < 24 && minute < 60).then(|| TimeOfDay::new(hour, minute))
        }
        _ => None,
    }
}

/// "#urgent" for the label Urgent, "#to-buy" or "#tobuy" for "To buy".
fn label(word: &str, labels: &[Label]) -> Option<u64> {
    let squeeze = |text: &str| -> String {
        plain(text)
            .chars()
            .filter(|c| !c.is_whitespace() && !"-_".contains(*c))
            .collect()
    };
    let wanted = squeeze(word.strip_prefix('#')?);
    labels
        .iter()
        .find(|label| !wanted.is_empty() && squeeze(&label.name) == wanted)
        .map(|label| label.id)
}

/// After these words a date belongs to the name.
const BELONGS: [&str; 12] = [
    "for", "of", "the", "about", "since", "from", "to", "and", "until", "black", "good", "kara",
];

pub fn read(text: &str, labels: &[Label], today: NaiveDate) -> Typed {
    let mut typed = Typed::default();
    let mut words: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        if let Some(id) = label(word, labels) {
            if !typed.labels.contains(&id) {
                typed.labels.push(id);
            }
        } else if word.chars().all(|c| c == '!') && word.len() <= usize::from(MAX_PRIORITY) {
            typed.priority = typed.priority.max(word.len() as u8);
        } else {
            words.push(word);
        }
    }
    let folded: Vec<String> = words.iter().map(|word| plain(word)).collect();
    let folded: Vec<&str> = folded.iter().map(String::as_str).collect();
    let (mut from, mut to) = (0, words.len());
    // "at 5" or "2:10" with no day beside it is as often a place or a score.
    let mut weak = None;
    // From the end, the longest run of words that means something.
    'next: while to > from {
        for length in (1..=3.min(to - from)).rev() {
            let run = &folded[to - length..to];
            let before = folded[from..to - length].last();
            if typed.due.is_none()
                && let Some(day) = date(run, today)
            {
                // "Plan for tomorrow", "Watch Black Friday"
                if before.is_some_and(|word| BELONGS.contains(word)) {
                    break 'next;
                }
                typed.due = Some(day);
            } else if typed.time.is_none()
                && let Some(at) = time(run)
            {
                typed.time = Some(at);
                let hour_only = run[0] == "at" && !run[length - 1].contains(':');
                let short = run[length - 1].find(':') == Some(1) && run[0] != "saat";
                if (hour_only && !run[length - 1].ends_with('m')) || (length == 1 && short) {
                    weak = Some(to);
                }
            } else {
                continue;
            }
            to -= length;
            continue 'next;
        }
        break;
    }
    let first = [2, 1].into_iter().find_map(|length| {
        let run = folded.get(from..from + length).filter(|_| to > length)?;
        near_day(run, today).map(|day| (day, length))
    });
    if typed.due.is_none()
        && let Some((day, length)) = first
    {
        typed.due = Some(day);
        from += length;
        if typed.time.is_none() {
            for length in [2, 1] {
                if to > from + length
                    && let Some(at) = time(&folded[from..from + length])
                {
                    typed.time = Some(at);
                    from += length;
                    break;
                }
            }
        }
    }
    if let Some(end) = weak.filter(|_| typed.due.is_none()) {
        typed.time = None;
        to = end;
    }
    if from == to {
        // Nothing left to call the card: it was a title after all.
        return Typed {
            title: text.trim().to_owned(),
            ..Typed::default()
        };
    }
    if typed.time.is_some() && typed.due.is_none() {
        typed.due = Some(today);
        typed.day_guessed = true;
    }
    // As typed, unless something was taken out of it.
    typed.title = if typed.found() {
        words[from..to].join(" ").trim_end_matches(',').to_owned()
    } else {
        text.trim().to_owned()
    };
    typed
}

impl Board {
    /// Adds a card and what its title says about it.
    pub fn add_typed_card(
        &mut self,
        project: u64,
        column: u64,
        typed: &Typed,
        now: i64,
    ) -> Option<u64> {
        let id = self.add_card(project, column, &typed.title, "", now)?;
        self.set_due(project, id, typed.due);
        let card: &mut Card = self.card_mut(project, id)?;
        card.due_time = typed.time.filter(|_| typed.due.is_some());
        card.labels = typed.labels.clone();
        card.priority = typed.priority;
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> Vec<Label> {
        [(1, "Acil"), (2, "To buy"), (3, "İş")]
            .map(|(id, name)| Label {
                id,
                name: name.into(),
                color: 0,
            })
            .to_vec()
    }

    /// Wednesday.
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 30).unwrap()
    }

    #[test]
    fn names_that_only_look_like_dates_stay_whole() {
        for name in [
            "Final score 2:10",
            "Look at 5",
            "Room at 12",
            "Watch Black Friday",
            "Plan for tomorrow",
            "Contract 01.02.2020",
        ] {
            assert_eq!(typed(name), (name.to_owned(), None, None));
        }
        let (title, due, time) = typed("Dentist tomorrow at 5");
        assert_eq!(title, "Dentist");
        assert_eq!(due.as_deref(), Some("2026-12-31"));
        assert!(time.is_some());
        assert_eq!(typed("Call mum 15:00").0, "Call mum");
    }

    /// The example shown in quick add has to work in every language.
    #[test]
    fn every_language_reads_its_own_example() {
        for lang in crate::i18n::Lang::ALL {
            let strings = lang.strings();
            let words: Vec<String> = strings
                .quick_add_smart_hint
                .split_whitespace()
                .map(plain)
                .collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let at = words.iter().position(|word| *word == "15:00").unwrap();
            let found = [1, 2]
                .into_iter()
                .find_map(|length| near_day_in(&words[at - length..at], strings, today()));
            assert_eq!(found, today().succ_opt(), "{lang:?}");
        }
    }

    fn typed(text: &str) -> (String, Option<String>, Option<String>) {
        let typed = read(text, &labels(), today());
        (
            typed.title,
            typed.due.map(|due| due.to_string()),
            typed.time.map(TimeOfDay::label),
        )
    }

    #[track_caller]
    fn check(text: &str, title: &str, due: Option<&str>, time: Option<&str>) {
        let expected = (
            title.to_owned(),
            due.map(str::to_owned),
            time.map(str::to_owned),
        );
        assert_eq!(typed(text), expected, "{text}");
    }

    #[test]
    fn turkish_and_english_dates_at_the_end_are_understood() {
        check(
            "Fatura öde yarın 15:00",
            "Fatura öde",
            Some("2026-12-31"),
            Some("15:00"),
        );
        check(
            "Pay the bill tomorrow 3pm",
            "Pay the bill",
            Some("2026-12-31"),
            Some("15:00"),
        );
        check("Rapor CUMAYA", "Rapor", Some("2027-01-01"), None);
        check(
            "Toplantı çarşamba günü saat 9",
            "Toplantı",
            Some("2027-01-06"),
            Some("09:00"),
        );
        check(
            "Call Ann on friday at 12am",
            "Call Ann",
            Some("2027-01-01"),
            Some("00:00"),
        );
        check("Vergi 3 gün sonra", "Vergi", Some("2027-01-02"), None);
        check("Review in 2 weeks", "Review", Some("2027-01-13"), None);
        check("Doğum günü 12 mart", "Doğum günü", Some("2027-03-12"), None);
        check("Party March 12", "Party", Some("2027-03-12"), None);
        check("Kira 05.01", "Kira", Some("2027-01-05"), None);
        check("Kira 5.1.2028", "Kira", Some("2028-01-05"), None);
        check("Kira 2027-02-01", "Kira", Some("2027-02-01"), None);
        check("Ara 14:30", "Ara", Some("2026-12-30"), Some("14:30"));
        check(
            "Yarın 10:00 diş hekimi",
            "diş hekimi",
            Some("2026-12-31"),
            Some("10:00"),
        );
        check("Öde 29 şubat", "Öde", Some("2028-02-29"), None);
    }

    #[test]
    fn ordinary_titles_stay_as_they_are() {
        for title in [
            "Pazar alışverişi",
            "Release version 2.1",
            "Sit in the sun",
            "Buy tomorrow's bread",
            "bugün",
            "yarın 15:00",
            "Fix #42",
            "Two  spaces",
            "Win!",
            "Oda 25:00",
            "Kira 31.02",
        ] {
            check(title, title, None, None);
        }
    }

    #[test]
    fn labels_and_priority_can_stand_anywhere() {
        let typed = read("#acil Süt al !! #TO-BUY yarın #is", &labels(), today());
        assert_eq!(typed.title, "Süt al");
        assert_eq!(typed.labels, [1, 2, 3]);
        assert_eq!(typed.priority, 2);
        assert_eq!(typed.due, today().succ_opt());
        // A label with no name to give the card is a title.
        assert_eq!(read("#acil", &labels(), today()).title, "#acil");
    }
}
