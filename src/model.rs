use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub const MAX_COLUMNS: usize = 16;
/// Number of label and cover colors; the colors themselves live in `theme::LABEL_COLORS`.
pub const COLOR_COUNT: u8 = 10;
/// Number of board grounds: Plain, Stone, Mist, Paper. 0 is the theme's own board color.
pub const BACKGROUND_COUNT: u8 = 4;
pub const MAX_LABELS: usize = 20;
pub const MAX_FIELDS: usize = 20;
pub const MAX_FIELD_NAME: usize = 30;
pub const MAX_FIELD_VALUE: usize = 200;
pub const MAX_FIELD_OPTIONS: usize = 30;
pub const MAX_LABEL_NAME: usize = 30;
pub const MAX_CHECK_ITEMS: usize = 50;
pub const MAX_CHECK_TEXT: usize = 200;
pub const MAX_TITLE: usize = 80;
pub const MAX_NOTE: usize = 20_000;
pub const MAX_COMMENT: usize = 2000;
pub const MAX_REPEAT_EVERY: u8 = 99;
pub const MAX_PRIORITY: u8 = 3;
/// 999 hours, in minutes.
pub const MAX_ESTIMATE: u32 = 59_940;
pub const MAX_ATTACHMENTS: usize = 30;
/// The oldest entries go first once a card has this many.
const MAX_ACTIVITY: usize = 100;

/// What a custom field holds.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    #[default]
    Text,
    Number,
    /// One of the field's options.
    Choice,
}

/// A field of the project's own, such as "Customer" or "Amount". Every card
/// of the project can have a value for it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Field {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub kind: FieldKind,
    /// The choices of a `Choice` field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
}

impl Field {
    /// The value as it is kept, or None if this field can't hold it.
    pub fn clean_value(&self, value: &str) -> Option<String> {
        let value = trim_chars(value.trim(), MAX_FIELD_VALUE);
        if value.is_empty() {
            return None;
        }
        match self.kind {
            FieldKind::Text => Some(value),
            FieldKind::Number => parse_number(&value).map(|_| value),
            FieldKind::Choice => self.options.contains(&value).then_some(value),
        }
    }
}

/// A number as people type it: "1500", "-3", "12.5", "12,5", "1.500,50" or
/// "1,500.50". With both marks, the last one is the decimal mark.
pub fn parse_number(text: &str) -> Option<f64> {
    let text: String = text.trim().chars().filter(|c| *c != ' ').collect();
    let text = match (text.rfind(','), text.rfind('.')) {
        (Some(comma), Some(dot)) if comma > dot => text.replace('.', "").replace(',', "."),
        (Some(_), None) => text.replace(',', "."),
        _ => text.replace(',', ""),
    };
    text.parse::<f64>().ok().filter(|number| number.is_finite())
}

/// Options typed on lines of their own or as "Low, Medium, High": trimmed, without repeats.
pub fn parse_options(text: &str) -> Vec<String> {
    let mut options: Vec<String> = Vec::new();
    for option in text.split([',', '\n']) {
        let option = trim_chars(option.trim(), MAX_LABEL_NAME);
        if !option.is_empty() && !options.contains(&option) {
            options.push(option);
        }
    }
    options.truncate(MAX_FIELD_OPTIONS);
    options
}

/// Keeps a card's values that its project's fields can hold.
fn clean_fields(values: &BTreeMap<u64, String>, fields: &[Field]) -> BTreeMap<u64, String> {
    values
        .iter()
        .filter_map(|(id, value)| {
            let field = fields.iter().find(|field| field.id == *id)?;
            Some((*id, field.clean_value(value)?))
        })
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Label {
    pub id: u64,
    pub name: String,
    pub color: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckItem {
    pub text: String,
    #[serde(default)]
    pub done: bool,
    /// The day this step should be done by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<NaiveDate>,
}

/// Ways to put a list's cards in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardOrder {
    Date,
    Name,
    Label,
    Priority,
    Newest,
}

impl CardOrder {
    /// In the order of `Strings::sort_choices`.
    pub const ALL: [CardOrder; 5] = [
        CardOrder::Date,
        CardOrder::Name,
        CardOrder::Label,
        CardOrder::Priority,
        CardOrder::Newest,
    ];
}

/// A time of day on a due date, in local time.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay {
    pub hour: u8,
    pub minute: u8,
}

impl Default for TimeOfDay {
    fn default() -> Self {
        Self { hour: 9, minute: 0 }
    }
}

impl TimeOfDay {
    pub fn new(hour: u8, minute: u8) -> Self {
        Self { hour, minute }.clean()
    }

    fn clean(self) -> Self {
        Self {
            hour: self.hour.min(23),
            minute: self.minute.min(59),
        }
    }

    /// "09:05"; Levha shows times on the 24-hour clock in every language.
    pub fn label(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

/// "Remind me N days before the due date, at this time", in local time.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Reminder {
    pub days_before: u8,
    pub hour: u8,
    pub minute: u8,
}

impl Default for Reminder {
    fn default() -> Self {
        Self {
            days_before: 1,
            hour: 9,
            minute: 0,
        }
    }
}

pub const MAX_REMINDER_DAYS: u8 = 30;

impl Reminder {
    fn clean(self) -> Self {
        Self {
            days_before: self.days_before.min(MAX_REMINDER_DAYS),
            hour: self.hour.min(23),
            minute: self.minute.min(59),
        }
    }

    /// When the reminder for a card due on `due` goes off.
    pub fn fires_at(self, due: NaiveDate) -> chrono::NaiveDateTime {
        let day = due
            .checked_sub_signed(chrono::Duration::days(i64::from(self.days_before)))
            .unwrap_or(due);
        day.and_hms_opt(u32::from(self.hour), u32::from(self.minute), 0)
            .unwrap_or_else(|| day.and_hms_opt(9, 0, 0).expect("valid time"))
    }
}

/// How often a card comes back once it is done.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Repeat {
    Daily,
    Weekly,
    Monthly,
}

impl Repeat {
    pub const ALL: [Repeat; 3] = [Repeat::Daily, Repeat::Weekly, Repeat::Monthly];

    /// The next due date `every` days, weeks or months on; with `weekdays`, a
    /// daily card skips Saturday and Sunday. The second value is the day of
    /// the month to remember, as in `next_on`.
    pub fn step(
        self,
        date: NaiveDate,
        meant: Option<u8>,
        every: u8,
        weekdays: bool,
    ) -> (NaiveDate, Option<u8>) {
        use chrono::{Datelike, Weekday};
        let weekend = |day: NaiveDate| matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
        let mut at = (date, meant);
        for _ in 0..every.max(1) {
            at = self.next_on(at.0, at.1);
            while self == Repeat::Daily && weekdays && weekend(at.0) {
                at = self.next_on(at.0, None);
            }
        }
        at
    }

    /// The next due date, and the day of the month to remember for the one
    /// after. A monthly card due on the 31st comes back on the last day of a
    /// shorter month, then on the 31st again.
    pub fn next_on(self, date: NaiveDate, meant: Option<u8>) -> (NaiveDate, Option<u8>) {
        use chrono::Datelike;
        match self {
            Repeat::Daily => (date + chrono::Duration::days(1), None),
            Repeat::Weekly => (date + chrono::Duration::days(7), None),
            Repeat::Monthly => {
                // Only while the date is still the last day it was moved to;
                // a date picked since then counts instead.
                let last_day = (date + chrono::Duration::days(1)).month() != date.month();
                let day = meant
                    .map(u32::from)
                    .filter(|day| last_day && *day > date.day())
                    .unwrap_or(date.day());
                let next = date
                    .checked_add_months(chrono::Months::new(1))
                    .unwrap_or(date + chrono::Duration::days(30));
                let next = (next.day()..=day)
                    .rev()
                    .find_map(|day| next.with_day(day))
                    .unwrap_or(next);
                (next, (next.day() < day).then_some(day as u8))
            }
        }
    }
}

/// A file copied into Levha's data folder, under `attachments/`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Attachment {
    pub id: u64,
    /// The name the file had when it was added, shown to the person.
    pub name: String,
    /// Where the copy lives, relative to the attachments folder, e.g. "12/photo.jpg".
    pub file: String,
    pub size: u64,
    pub added_at: i64,
}

impl Attachment {
    pub fn is_image(&self) -> bool {
        let lower = self.name.to_lowercase();
        [".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"]
            .iter()
            .any(|ext| lower.ends_with(ext))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Comment {
    pub id: u64,
    pub text: String,
    pub at: i64,
}

/// A stretch of work on a card.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimeEntry {
    pub id: u64,
    /// Unix time the work began.
    pub at: i64,
    pub seconds: u32,
}

fn is_zero(value: &u8) -> bool {
    *value == 0
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// Something that happened to a card, for its history.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Activity {
    /// List names are kept as they were then, so renaming a list later
    /// doesn't rewrite the history.
    Moved {
        at: i64,
        from: String,
        to: String,
        /// The list itself, so a renamed list still counts. Missing in moves
        /// logged before 2.2.4.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_id: Option<u64>,
    },
    Archived {
        at: i64,
    },
    Restored {
        at: i64,
        to: String,
    },
    Completed {
        at: i64,
    },
}

impl Activity {
    pub fn at(&self) -> i64 {
        match self {
            Activity::Moved { at, .. }
            | Activity::Archived { at }
            | Activity::Restored { at, .. }
            | Activity::Completed { at } => *at,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Card {
    pub id: u64,
    pub title: String,
    pub note: String,
    pub created_at: i64,
    #[serde(default)]
    pub labels: Vec<u64>,
    #[serde(default)]
    pub cover: Option<u8>,
    #[serde(default)]
    pub due: Option<NaiveDate>,
    #[serde(default)]
    pub due_done: bool,
    /// The time on the due date; without one the card is due that whole day.
    #[serde(default)]
    pub due_time: Option<TimeOfDay>,
    /// When work on the card begins: on or before the due date, and only
    /// with one. The calendar shows the card on every day in between.
    #[serde(default)]
    pub start: Option<NaiveDate>,
    #[serde(default)]
    pub checklist: Vec<CheckItem>,
    /// The list an archived card came from, so it can go back there.
    #[serde(default)]
    pub archived_from: Option<u64>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// An image attachment shown on top of the card instead of a cover color.
    #[serde(default)]
    pub cover_image: Option<u64>,
    #[serde(default)]
    pub comments: Vec<Comment>,
    /// Oldest first. Creation isn't stored; `created_at` covers it.
    #[serde(default)]
    pub activity: Vec<Activity>,
    #[serde(default)]
    pub remind: Option<Reminder>,
    /// The due date whose reminder has gone off and been seen. Changing the
    /// due date makes the reminder go off again for the new one.
    #[serde(default)]
    pub reminded: Option<NaiveDate>,
    /// Unix time before which a snoozed reminder stays quiet.
    #[serde(default)]
    pub snoozed_until: Option<i64>,
    #[serde(default)]
    pub repeat: Option<Repeat>,
    /// The day of the month a monthly card really belongs on, kept while a
    /// shorter month moves it earlier: the 31st, now on February 28.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_day: Option<u8>,
    /// Every how many days, weeks or months it comes back; 0 and 1 both mean
    /// each one. Kept beside `repeat` so older versions still read the file.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub repeat_every: u8,
    /// A daily card that leaves out Saturday and Sunday.
    #[serde(default, skip_serializing_if = "is_false")]
    pub repeat_weekdays: bool,
    /// 0 for none, then 1 low, 2 medium, 3 high.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub priority: u8,
    /// Cards, in any project, that have to be done before this one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_by: Vec<u64>,
    /// The bigger card this one is a part of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u64>,
    /// How long the work should take, in minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate: Option<u32>,
    /// Time worked on the card, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub time_log: Vec<TimeEntry>,
    /// Unix time the running timer was started at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timer_since: Option<i64>,
    /// The checklist shows on the board, ready to tick.
    #[serde(default, skip_serializing_if = "is_false")]
    pub checklist_open: bool,
    /// Values of the project's custom fields, by field id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<u64, String>,
}

impl Card {
    /// A card to fill in for an import; `Board::import_project` gives it an id.
    pub fn imported(title: String, note: String, created_at: i64) -> Self {
        Self::new(0, title, note, created_at)
    }

    fn new(id: u64, title: String, note: String, created_at: i64) -> Self {
        Self {
            id,
            title,
            note,
            created_at,
            labels: Vec::new(),
            cover: None,
            due: None,
            due_done: false,
            due_time: None,
            start: None,
            checklist: Vec::new(),
            archived_from: None,
            attachments: Vec::new(),
            cover_image: None,
            comments: Vec::new(),
            activity: Vec::new(),
            remind: None,
            reminded: None,
            snoozed_until: None,
            repeat: None,
            repeat_day: None,
            repeat_every: 0,
            repeat_weekdays: false,
            priority: 0,
            blocked_by: Vec::new(),
            parent: None,
            estimate: None,
            time_log: Vec::new(),
            timer_since: None,
            checklist_open: false,
            fields: BTreeMap::new(),
        }
    }

    /// Whether this card's reminder should be showing at `now`.
    pub fn reminder_due(&self, now: chrono::NaiveDateTime, now_unix: i64) -> bool {
        let (Some(due), Some(remind)) = (self.due, self.remind) else {
            return false;
        };
        !self.due_done
            && self.reminded != Some(due)
            && self.snoozed_until.is_none_or(|until| now_unix >= until)
            && now >= remind.fires_at(due)
    }

    /// The image attachment used as the cover, if it is still attached.
    pub fn cover_attachment(&self) -> Option<&Attachment> {
        let id = self.cover_image?;
        self.attachments
            .iter()
            .find(|attachment| attachment.id == id && attachment.is_image())
    }

    pub(crate) fn log(&mut self, activity: Activity) {
        self.activity.push(activity);
        let extra = self.activity.len().saturating_sub(MAX_ACTIVITY);
        self.activity.drain(..extra);
    }

    /// Done and total checklist items, or `None` when the card has no checklist.
    pub fn progress(&self) -> Option<(usize, usize)> {
        if self.checklist.is_empty() {
            return None;
        }
        let done = self.checklist.iter().filter(|item| item.done).count();
        Some((done, self.checklist.len()))
    }

    /// Due date and time for sorting: a card without a time sorts after
    /// the timed cards of its day.
    pub fn due_key(&self) -> Option<(NaiveDate, TimeOfDay)> {
        Some((
            self.due?,
            self.due_time.unwrap_or(TimeOfDay {
                hour: 24,
                minute: 0,
            }),
        ))
    }

    /// Keeps the start, time, reminder and repeat only where they make
    /// sense: all of them need a due date, and the start can't be after it.
    fn tidy_schedule(&mut self) {
        self.due_time = self
            .due_time
            .filter(|_| self.due.is_some())
            .map(TimeOfDay::clean);
        self.start = self
            .start
            .filter(|start| self.due.is_some_and(|due| *start <= due));
        self.remind = self
            .remind
            .filter(|_| self.due.is_some())
            .map(Reminder::clean);
        self.repeat = self.repeat.filter(|_| self.due.is_some());
        self.repeat_every = match self.repeat {
            Some(_) if self.repeat_every > 1 => self.repeat_every.min(MAX_REPEAT_EVERY),
            _ => 0,
        };
        self.repeat_weekdays &= self.repeat == Some(Repeat::Daily);
    }

    pub fn due_state(&self, today: NaiveDate) -> Option<DueState> {
        // A card can be done without ever having had a date.
        if self.due_done {
            return Some(DueState::Done);
        }
        let due = self.due?;
        Some(if due < today {
            DueState::Overdue
        } else if (due - today).num_days() <= 1 {
            DueState::Soon
        } else {
            DueState::Later
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DueState {
    Done,
    Overdue,
    /// Due today or tomorrow.
    Soon,
    Later,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Column {
    pub id: u64,
    pub title: String,
    pub card_ids: Vec<u64>,
    /// Shown as a narrow strip with its title turned on its side.
    #[serde(default)]
    pub collapsed: bool,
    /// Work-in-progress limit. Going over it only turns the count red.
    #[serde(default)]
    pub limit: Option<u32>,
}

impl Column {
    fn new(id: u64, title: String) -> Self {
        Self {
            id,
            title,
            card_ids: Vec::new(),
            collapsed: false,
            limit: None,
        }
    }

    pub fn over_limit(&self) -> bool {
        self.limit
            .is_some_and(|limit| self.card_ids.len() > limit as usize)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub column_order: Vec<u64>,
    pub columns: BTreeMap<u64, Column>,
    pub cards: BTreeMap<u64, Card>,
    pub sample: bool,
    #[serde(default = "default_labels")]
    pub labels: Vec<Label>,
    /// The board ground. The old gradient `background` field is ignored on load,
    /// so boards from the colorful version open on the plain ground.
    #[serde(default)]
    pub ground: u8,
    /// Archived cards, newest first. They live in `cards` but in no column.
    #[serde(default)]
    pub archived: Vec<u64>,
    /// Custom fields every card of the project can fill in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// The project's colour in the sidebar; picked from its id until set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<u8>,
    /// What happens by itself, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<crate::rules::Rule>,
    /// The last day the rules that count days ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules_on: Option<NaiveDate>,
    /// Table columns that are hidden, by key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table_hidden: Vec<String>,
}

impl Project {
    pub fn color_index(&self) -> u8 {
        self.color
            .filter(|color| *color < COLOR_COUNT)
            .unwrap_or((self.id % u64::from(COLOR_COUNT)) as u8)
    }
}

impl Project {
    fn log_move(&mut self, card_id: u64, from: u64, to: u64) {
        let title = |id: u64| {
            self.columns
                .get(&id)
                .map(|column| column.title.clone())
                .unwrap_or_default()
        };
        let to_id = Some(to);
        let (from, to) = (title(from), title(to));
        if let Some(card) = self.cards.get_mut(&card_id) {
            card.log(Activity::Moved {
                at: now_unix(),
                from,
                to,
                to_id,
            });
        }
    }

    pub fn column_of(&self, card_id: u64) -> Option<u64> {
        self.column_order.iter().copied().find(|id| {
            self.columns
                .get(id)
                .is_some_and(|column| column.card_ids.contains(&card_id))
        })
    }
}

/// Every new project starts with six named labels, like a fresh Trello board.
pub fn default_labels() -> Vec<Label> {
    // Named in the interface language at the moment the project is made.
    crate::i18n::t()
        .default_labels
        .iter()
        .enumerate()
        .map(|(index, name)| Label {
            id: index as u64 + 1,
            name: (*name).to_owned(),
            color: index as u8,
        })
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Board {
    pub next_id: u64,
    pub active_project_id: Option<u64>,
    pub project_order: Vec<u64>,
    pub projects: BTreeMap<u64, Project>,
    /// Searches kept in the sidebar, for every project.
    #[serde(default)]
    pub saved_searches: Vec<SavedSearch>,
    /// Project shapes (lists + labels) kept for "New from template".
    #[serde(default)]
    pub templates: Vec<ProjectTemplate>,
    /// Card shapes (title, note, labels, checklist, cover) without attachments.
    #[serde(default)]
    pub card_templates: Vec<CardTemplate>,
    /// Short lists beside the projects, such as shopping.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lists: Vec<crate::lists::QuickList>,
    /// Cards picked for today, in the order to do them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub my_day: Vec<u64>,
    /// The day `my_day` was last tidied on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_day_on: Option<NaiveDate>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedSearch {
    pub name: String,
    /// The search box text, e.g. "label:urgent date:week".
    pub query: String,
}

/// Lists and labels from a project, without cards.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectTemplate {
    pub name: String,
    pub columns: Vec<String>,
    /// Label name and color index.
    pub labels: Vec<(String, u8)>,
}

/// Title, note, labels, checklist and cover from a card.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CardTemplate {
    pub name: String,
    pub title: String,
    #[serde(default)]
    pub note: String,
    /// Label name and color index (matched on the open project when applied).
    #[serde(default)]
    pub labels: Vec<(String, u8)>,
    #[serde(default)]
    pub cover: Option<u8>,
    /// Checklist item texts; new cards get them all unticked.
    #[serde(default)]
    pub checklist: Vec<String>,
}

pub const MAX_SAVED_SEARCHES: usize = 20;
pub const MAX_TEMPLATES: usize = 20;
pub const MAX_CARD_TEMPLATES: usize = 20;

impl Board {
    pub fn empty() -> Self {
        Self {
            next_id: 1,
            active_project_id: None,
            project_order: Vec::new(),
            projects: BTreeMap::new(),
            saved_searches: Vec::new(),
            templates: Vec::new(),
            card_templates: Vec::new(),
            lists: Vec::new(),
            my_day: Vec::new(),
            my_day_on: None,
        }
    }

    pub fn sample(now: i64) -> Self {
        let mut board = Self::empty();
        let text = crate::i18n::t();
        let id = board.add_project(text.sample_project);
        let today = date_of(now);
        let columns = board.projects[&id].column_order.clone();
        let placement = [
            (columns[0], 2),
            (columns[0], 1),
            (columns[1], 0),
            (columns[2], 5),
        ];
        let mut ids = Vec::new();
        for ((column_id, age), (title, note)) in placement.into_iter().zip(text.sample_cards) {
            ids.extend(board.add_card(id, column_id, title, note, now - age * 86_400));
        }
        if let Some(project) = board.projects.get_mut(&id) {
            project.sample = true;
            let cards = &mut project.cards;
            if let Some(card) = cards.get_mut(&ids[0]) {
                card.labels = vec![3];
                card.due = today.succ_opt();
                card.checklist = text
                    .sample_checklist
                    .iter()
                    .enumerate()
                    .map(|(index, text)| CheckItem {
                        text: (*text).to_owned(),
                        done: index < 2,
                        due: None,
                    })
                    .collect();
            }
            if let Some(card) = cards.get_mut(&ids[1]) {
                card.labels = vec![5];
                card.cover = Some(5);
            }
            if let Some(card) = cards.get_mut(&ids[2]) {
                card.labels = vec![4, 2];
                card.due = today.pred_opt();
            }
            if let Some(card) = cards.get_mut(&ids[3]) {
                card.labels = vec![1];
                card.due = Some(today);
                card.due_done = true;
            }
        }
        board
    }

    pub fn add_project(&mut self, name: &str) -> u64 {
        let id = self.alloc();
        let mut column_order = Vec::new();
        let mut columns = BTreeMap::new();
        for title in crate::i18n::t().default_columns {
            let column_id = self.alloc();
            column_order.push(column_id);
            columns.insert(column_id, Column::new(column_id, title.to_owned()));
        }
        self.projects.insert(
            id,
            Project {
                id,
                name: clean_title(name, crate::i18n::t().untitled_project),
                column_order,
                columns,
                cards: BTreeMap::new(),
                sample: false,
                labels: default_labels(),
                ground: 0,
                archived: Vec::new(),
                fields: Vec::new(),
                color: None,
                rules: Vec::new(),
                rules_on: None,
                table_hidden: Vec::new(),
            },
        );
        self.project_order.push(id);
        self.active_project_id = Some(id);
        id
    }

    /// Adds a finished project from an import, e.g. a Trello board.
    /// `labels` are (name, color); each card's `labels` holds indexes into
    /// that list. `archived` cards name the list they came from by index.
    /// Ids are given out here; everything is trimmed to the usual limits.
    pub fn import_project(
        &mut self,
        name: &str,
        labels: Vec<(String, u8)>,
        lists: Vec<(String, Vec<Card>)>,
        archived: Vec<(Option<usize>, Card)>,
    ) -> u64 {
        let id = self.alloc();
        let label_names: Vec<String> = labels.iter().map(|(name, _)| name.clone()).collect();
        let labels: Vec<Label> = labels
            .into_iter()
            .take(MAX_LABELS)
            .enumerate()
            .map(|(index, (name, color))| Label {
                id: index as u64 + 1,
                name: trim_chars(name.trim(), MAX_LABEL_NAME),
                color: color.min(COLOR_COUNT - 1),
            })
            .collect();
        let mut lists = lists;
        if lists.is_empty() {
            lists.push((crate::i18n::t().list_fallback.to_owned(), Vec::new()));
        }
        // Lists past the limit hand their cards to the last list kept.
        while lists.len() > MAX_COLUMNS {
            let (_, cards) = lists.pop().expect("more than the limit");
            lists.last_mut().expect("at least one").1.extend(cards);
        }
        let mut project = Project {
            id,
            name: clean_title(name, crate::i18n::t().untitled_project),
            column_order: Vec::new(),
            columns: BTreeMap::new(),
            cards: BTreeMap::new(),
            sample: false,
            labels,
            ground: 0,
            archived: Vec::new(),
            fields: Vec::new(),
            color: None,
            rules: Vec::new(),
            rules_on: None,
            table_hidden: Vec::new(),
        };
        let mut column_ids = Vec::new();
        for (title, cards) in lists {
            let column_id = self.alloc();
            let mut column = Column::new(
                column_id,
                clean_title(&title, crate::i18n::t().list_fallback),
            );
            for card in cards {
                let card = self.imported_card(card, &project.labels, &label_names);
                column.card_ids.push(card.id);
                project.cards.insert(card.id, card);
            }
            column_ids.push(column_id);
            project.column_order.push(column_id);
            project.columns.insert(column_id, column);
        }
        for (list, card) in archived {
            let mut card = self.imported_card(card, &project.labels, &label_names);
            card.archived_from = list.and_then(|index| column_ids.get(index).copied());
            project.archived.push(card.id);
            project.cards.insert(card.id, card);
        }
        self.projects.insert(id, project);
        self.project_order.push(id);
        self.active_project_id = Some(id);
        id
    }

    fn imported_card(&mut self, mut card: Card, labels: &[Label], names: &[String]) -> Card {
        card.id = self.alloc();
        // Nothing is dropped for being too long: a long title is kept whole at
        // the top of the description, checklist items that are too many or too
        // long follow as task boxes there, and so do the names of labels past
        // the limit. What the description can't hold goes on as comments.
        let title = card.title.trim().to_owned();
        if title.chars().count() > MAX_TITLE {
            card.note = format!("{title}\n\n{}", card.note);
        }
        let extra: Vec<&str> = card
            .labels
            .iter()
            .filter(|index| **index as usize >= labels.len())
            .filter_map(|index| names.get(*index as usize))
            .map(|name| name.trim())
            .filter(|name| !name.is_empty())
            .collect();
        if !extra.is_empty() {
            let title = crate::i18n::t().labels;
            card.note = format!("{}\n\n{title}: {}", card.note.trim_end(), extra.join(", "));
        }
        let too_long = |item: &CheckItem| item.text.trim().chars().count() > MAX_CHECK_TEXT;
        if card.checklist.len() > MAX_CHECK_ITEMS || card.checklist.iter().any(too_long) {
            let rest: Vec<String> = card
                .checklist
                .iter()
                .enumerate()
                .filter(|(index, item)| *index >= MAX_CHECK_ITEMS || too_long(item))
                .map(|(_, item)| item)
                .map(|item| {
                    format!(
                        "- [{}] {}",
                        if item.done { "x" } else { " " },
                        item.text.trim()
                    )
                })
                .collect();
            card.note = format!("{}\n\n{}", card.note.trim_end(), rest.join("\n"));
        }
        card.title = clean_title(&card.title, "…");
        let note = card.note.trim().to_owned();
        card.note = trim_chars(&note, MAX_NOTE);
        let overflow: String = note.chars().skip(MAX_NOTE).collect();
        let mut seen = std::collections::BTreeSet::new();
        card.labels = card
            .labels
            .iter()
            .filter_map(|index| labels.get(*index as usize).map(|label| label.id))
            .filter(|id| seen.insert(*id))
            .collect();
        card.cover = card.cover.filter(|color| *color < COLOR_COUNT);
        card.tidy_schedule();
        card.checklist = clean_checklist(&card.checklist);
        let mut comments = std::mem::take(&mut card.comments);
        if !overflow.trim().is_empty() {
            comments.push(Comment {
                id: 0,
                text: overflow,
                at: card.created_at,
            });
        }
        // A long comment becomes several.
        for comment in comments {
            let text: Vec<char> = comment.text.trim().chars().collect();
            for part in text.chunks(MAX_COMMENT) {
                let text = part.iter().collect::<String>().trim().to_owned();
                if !text.is_empty() {
                    card.comments.push(Comment {
                        id: self.alloc(),
                        text,
                        at: comment.at,
                    });
                }
            }
        }
        card.attachments.clear();
        card.cover_image = None;
        card
    }

    /// Keeps a search in the sidebar. The same search saved again takes the
    /// new name instead of being listed twice.
    pub fn save_search(&mut self, name: &str, query: &str) -> bool {
        let query = trim_chars(query.trim(), MAX_NOTE);
        let name = clean_title(name, &query);
        if query.is_empty() {
            return false;
        }
        if let Some(saved) = self.saved_searches.iter_mut().find(|s| s.query == query) {
            if saved.name == name {
                return false;
            }
            saved.name = name;
            return true;
        }
        if self.saved_searches.len() >= MAX_SAVED_SEARCHES {
            return false;
        }
        self.saved_searches.push(SavedSearch { name, query });
        true
    }

    pub fn remove_saved_search(&mut self, index: usize) -> bool {
        if index >= self.saved_searches.len() {
            return false;
        }
        self.saved_searches.remove(index);
        true
    }

    /// Saves the project's lists and labels as a reusable template.
    pub fn save_project_as_template(&mut self, project_id: u64, name: &str) -> bool {
        let Some(project) = self.projects.get(&project_id) else {
            return false;
        };
        let name = clean_title(name, &project.name);
        if self.templates.len() >= MAX_TEMPLATES && !self.templates.iter().any(|t| t.name == name) {
            return false;
        }
        if name.is_empty() {
            return false;
        }
        let columns: Vec<String> = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id).map(|c| c.title.clone()))
            .take(MAX_COLUMNS)
            .collect();
        if columns.is_empty() {
            return false;
        }
        let labels: Vec<(String, u8)> = project
            .labels
            .iter()
            .take(MAX_LABELS)
            .map(|label| {
                (
                    trim_chars(label.name.trim(), MAX_LABEL_NAME),
                    label.color.min(COLOR_COUNT - 1),
                )
            })
            .filter(|(name, _)| !name.is_empty())
            .collect();
        if let Some(existing) = self.templates.iter_mut().find(|t| t.name == name) {
            existing.columns = columns;
            existing.labels = labels;
            return true;
        }
        self.templates.push(ProjectTemplate {
            name,
            columns,
            labels,
        });
        true
    }

    pub fn remove_template(&mut self, index: usize) -> bool {
        if index >= self.templates.len() {
            return false;
        }
        self.templates.remove(index);
        true
    }

    /// Creates a project from a saved template (lists + labels, no cards).
    pub fn add_project_from_template(&mut self, index: usize, name: &str) -> Option<u64> {
        let template = self.templates.get(index)?.clone();
        let labels: Vec<(String, u8)> = template.labels.clone();
        let lists: Vec<(String, Vec<Card>)> = template
            .columns
            .into_iter()
            .map(|title| (title, Vec::new()))
            .collect();
        let id = self.import_project(name, labels, lists, Vec::new());
        Some(id)
    }

    /// Saves a card's title, note, labels, checklist and cover as a template.
    pub fn save_card_as_template(&mut self, project_id: u64, card_id: u64, name: &str) -> bool {
        let Some(project) = self.projects.get(&project_id) else {
            return false;
        };
        let Some(card) = project.cards.get(&card_id) else {
            return false;
        };
        let name = clean_title(name, &card.title);
        if self.card_templates.len() >= MAX_CARD_TEMPLATES
            && !self.card_templates.iter().any(|t| t.name == name)
        {
            return false;
        }
        if name.is_empty() {
            return false;
        }
        let labels: Vec<(String, u8)> = card
            .labels
            .iter()
            .filter_map(|id| {
                project
                    .labels
                    .iter()
                    .find(|label| label.id == *id)
                    .map(|label| {
                        (
                            trim_chars(label.name.trim(), MAX_LABEL_NAME),
                            label.color.min(COLOR_COUNT - 1),
                        )
                    })
            })
            .filter(|(name, _)| !name.is_empty())
            .collect();
        let checklist: Vec<String> = clean_checklist(&card.checklist)
            .into_iter()
            .map(|item| item.text)
            .collect();
        let body = CardTemplate {
            name: name.clone(),
            title: trim_chars(card.title.trim(), MAX_TITLE),
            note: trim_chars(card.note.trim(), MAX_NOTE),
            labels,
            cover: card.cover.filter(|color| *color < COLOR_COUNT),
            checklist,
        };
        if body.title.is_empty() {
            return false;
        }
        if let Some(existing) = self.card_templates.iter_mut().find(|t| t.name == name) {
            *existing = body;
            return true;
        }
        self.card_templates.push(body);
        true
    }

    pub fn remove_card_template(&mut self, index: usize) -> bool {
        if index >= self.card_templates.len() {
            return false;
        }
        self.card_templates.remove(index);
        true
    }

    /// Adds a card from a template into a list. Missing labels are created.
    pub fn add_card_from_template(
        &mut self,
        project_id: u64,
        column_id: u64,
        index: usize,
        created_at: i64,
    ) -> Option<u64> {
        let template = self.card_templates.get(index)?.clone();
        let card_id = self.add_card(
            project_id,
            column_id,
            &template.title,
            &template.note,
            created_at,
        )?;
        let mut label_ids = Vec::new();
        for (name, color) in &template.labels {
            if let Some(existing) = self
                .projects
                .get(&project_id)
                .and_then(|project| project.labels.iter().find(|label| label.name == *name))
            {
                label_ids.push(existing.id);
            } else if let Some(id) = self.add_label(project_id, name, *color) {
                label_ids.push(id);
            }
        }
        let Some(card) = self
            .projects
            .get_mut(&project_id)
            .and_then(|project| project.cards.get_mut(&card_id))
        else {
            return Some(card_id);
        };
        card.labels = label_ids;
        card.cover = template.cover.filter(|color| *color < COLOR_COUNT);
        card.checklist = template
            .checklist
            .iter()
            .map(|text| CheckItem {
                text: trim_chars(text.trim(), MAX_CHECK_TEXT),
                done: false,
                due: None,
            })
            .filter(|item| !item.text.is_empty())
            .take(MAX_CHECK_ITEMS)
            .collect();
        Some(card_id)
    }

    pub fn rename_project(&mut self, project_id: u64, name: &str) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let name = clean_title(name, "");
        if name.is_empty() || name == project.name {
            return false;
        }
        project.name = name;
        true
    }

    /// Puts a project at a place in the list, counted without itself.
    pub fn move_project(&mut self, project_id: u64, index: usize) -> bool {
        let Some(from) = self.project_order.iter().position(|id| *id == project_id) else {
            return false;
        };
        let index = index.min(self.project_order.len() - 1);
        if from == index {
            return false;
        }
        self.project_order.remove(from);
        self.project_order.insert(index, project_id);
        true
    }

    pub fn remove_project(&mut self, project_id: u64) -> bool {
        if self.projects.remove(&project_id).is_none() {
            return false;
        }
        let index = self
            .project_order
            .iter()
            .position(|id| *id == project_id)
            .unwrap_or(0);
        self.project_order.retain(|id| *id != project_id);
        if self.active_project_id == Some(project_id) {
            self.active_project_id = self
                .project_order
                .get(index)
                .or_else(|| self.project_order.get(index.saturating_sub(1)))
                .copied();
        }
        true
    }

    pub fn insert_column(&mut self, project_id: u64, index: usize, title: &str) -> Option<u64> {
        let title = clean_title(title, "");
        if title.is_empty() {
            return None;
        }
        let len = self.projects.get(&project_id)?.column_order.len();
        if len >= MAX_COLUMNS {
            return None;
        }
        let id = self.alloc();
        let project = self.projects.get_mut(&project_id)?;
        let at = index.min(project.column_order.len());
        project.column_order.insert(at, id);
        project.columns.insert(id, Column::new(id, title));
        Some(id)
    }

    pub fn rename_column(&mut self, project_id: u64, column_id: u64, title: &str) -> bool {
        let title = clean_title(title, "");
        let Some(column) = self
            .projects
            .get_mut(&project_id)
            .and_then(|project| project.columns.get_mut(&column_id))
        else {
            return false;
        };
        if title.is_empty() || title == column.title {
            return false;
        }
        column.title = title;
        true
    }

    pub fn delete_column(&mut self, project_id: u64, column_id: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        if project.column_order.len() <= 1 || !project.columns.contains_key(&column_id) {
            return false;
        }
        let column = project.columns.remove(&column_id).expect("column exists");
        project.column_order.retain(|id| *id != column_id);
        for card_id in column.card_ids {
            project.cards.remove(&card_id);
        }
        true
    }

    /// Puts a list at `index`, counted without the list itself.
    pub fn place_column(&mut self, project_id: u64, column_id: u64, index: usize) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let Some(from) = project.column_order.iter().position(|id| *id == column_id) else {
            return false;
        };
        project.column_order.remove(from);
        let to = index.min(project.column_order.len());
        project.column_order.insert(to, column_id);
        from != to
    }

    /// Puts a list's cards in order, once. Cards with nothing to order them
    /// by go last, and equal ones keep their places.
    pub fn sort_column(&mut self, project_id: u64, column_id: u64, order: CardOrder) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let Project {
            columns,
            cards,
            labels,
            ..
        } = project;
        let Some(column) = columns.get_mut(&column_id) else {
            return false;
        };
        let before = column.card_ids.clone();
        let last = usize::MAX;
        column.card_ids.sort_by_cached_key(|id| {
            let card = &cards[id];
            let none = (last, String::new(), None);
            match order {
                CardOrder::Date => match card.due_key() {
                    Some(key) => (0, String::new(), Some(key)),
                    None => none,
                },
                CardOrder::Name => (0, crate::filter::fold(&card.title), None),
                CardOrder::Label => {
                    // The project's own order of labels.
                    let first = labels.iter().position(|l| card.labels.contains(&l.id));
                    (first.unwrap_or(last), String::new(), None)
                }
                CardOrder::Priority => {
                    let rank = usize::from(MAX_PRIORITY - card.priority.min(MAX_PRIORITY));
                    (rank, String::new(), None)
                }
                CardOrder::Newest => (last - card.created_at.max(0) as usize, String::new(), None),
            }
        });
        column.card_ids != before
    }

    pub fn shift_column(&mut self, project_id: u64, column_id: u64, direction: i32) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let Some(index) = project.column_order.iter().position(|id| *id == column_id) else {
            return false;
        };
        let next = index as i32 + direction;
        if next < 0 || next >= project.column_order.len() as i32 {
            return false;
        }
        project.column_order.swap(index, next as usize);
        true
    }

    pub fn add_card(
        &mut self,
        project_id: u64,
        column_id: u64,
        title: &str,
        note: &str,
        created_at: i64,
    ) -> Option<u64> {
        // A title that doesn't fit is kept whole in the description.
        let whole = title.trim();
        let title = trim_chars(whole, MAX_TITLE);
        let note = if whole.chars().count() > MAX_TITLE {
            trim_chars(format!("{whole}\n\n{note}").trim(), MAX_NOTE)
        } else {
            trim_chars(note.trim(), MAX_NOTE)
        };
        if title.is_empty() {
            return None;
        }
        let has_column = self
            .projects
            .get(&project_id)?
            .columns
            .contains_key(&column_id);
        if !has_column {
            return None;
        }
        let id = self.alloc();
        let project = self.projects.get_mut(&project_id)?;
        project
            .cards
            .insert(id, Card::new(id, title, note, created_at));
        project.columns.get_mut(&column_id)?.card_ids.push(id);
        Some(id)
    }

    /// Writes an edited copy of a card back to the board, cleaned up.
    /// An empty title keeps the old one. Returns whether anything changed.
    pub fn save_card(&mut self, project_id: u64, draft: &Card) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let label_ids: Vec<u64> = project.labels.iter().map(|label| label.id).collect();
        let fields = clean_fields(&draft.fields, &project.fields);
        let Some(card) = project.cards.get_mut(&draft.id) else {
            return false;
        };
        let mut next = card.clone();
        let title = trim_chars(draft.title.trim(), MAX_TITLE);
        if !title.is_empty() {
            next.title = title;
        }
        next.note = trim_chars(draft.note.trim(), MAX_NOTE);
        next.labels = Vec::new();
        for id in &draft.labels {
            if label_ids.contains(id) && !next.labels.contains(id) {
                next.labels.push(*id);
            }
        }
        next.cover = draft.cover.filter(|color| *color < COLOR_COUNT);
        next.due = draft.due;
        next.due_done = draft.due_done;
        next.due_time = draft.due_time;
        next.start = draft.start;
        next.checklist = clean_checklist(&draft.checklist);
        next.remind = draft.remind;
        next.repeat = draft.repeat;
        next.repeat_every = draft.repeat_every;
        next.repeat_weekdays = draft.repeat_weekdays;
        next.priority = draft.priority.min(MAX_PRIORITY);
        next.estimate = draft
            .estimate
            .filter(|minutes| *minutes > 0)
            .map(|minutes| minutes.min(MAX_ESTIMATE));
        next.checklist_open = draft.checklist_open;
        next.fields = fields;
        next.tidy_schedule();
        if next.due != card.due || next.remind != card.remind {
            next.snoozed_until = None;
        }
        // A reminder moved to a time still ahead goes off again, even if the
        // earlier one was dismissed.
        if next.remind != card.remind
            && let Some((remind, due)) = next.remind.zip(next.due)
            && remind.fires_at(due) > chrono::Local::now().naive_local()
        {
            next.reminded = None;
        }
        let completed = next.due_done && !card.due_done;
        if completed {
            next.log(Activity::Completed { at: now_unix() });
        }
        // A repeating card hands its repeat on to the next one, so ticking
        // it off and on again doesn't make more copies.
        let follow_up = if completed {
            let (every, weekdays) = (next.repeat_every, next.repeat_weekdays);
            next.repeat.take().zip(next.due).map(|(repeat, due)| {
                let mut copy = next.clone();
                let (next_due, repeat_day) = repeat.step(due, next.repeat_day, every, weekdays);
                copy.due = Some(next_due);
                copy.repeat_day = repeat_day;
                // The start moves along with the due date.
                copy.start = next.start.map(|start| start + (next_due - due));
                copy.due_done = false;
                copy.repeat = Some(repeat);
                copy.reminded = None;
                copy.snoozed_until = None;
                copy.blocked_by.clear();
                copy.time_log.clear();
                copy.timer_since = None;
                copy.activity.clear();
                copy.comments.clear();
                copy.attachments.clear();
                copy.cover_image = None;
                copy.archived_from = None;
                for item in &mut copy.checklist {
                    item.done = false;
                    item.due = item.due.map(|day| day + (next_due - due));
                }
                copy.note = untick_tasks(&copy.note);
                copy
            })
        } else {
            None
        };
        if next == *card {
            return false;
        }
        *card = next;
        if let Some(copy) = follow_up {
            self.add_follow_up(project_id, draft.id, copy);
        }
        true
    }

    /// Puts the next occurrence of a repeating card right below it.
    fn add_follow_up(&mut self, project_id: u64, after: u64, mut copy: Card) {
        let id = self.alloc();
        copy.id = id;
        copy.created_at = now_unix();
        let Some(project) = self.projects.get_mut(&project_id) else {
            return;
        };
        let Some(column_id) = project.column_of(after) else {
            return;
        };
        project.cards.insert(id, copy);
        if let Some(column) = project.columns.get_mut(&column_id) {
            let index = column
                .card_ids
                .iter()
                .position(|card| *card == after)
                .map_or(column.card_ids.len(), |i| i + 1);
            column.card_ids.insert(index, id);
        }
    }

    /// Cards whose reminder should be showing at `now`, across all projects,
    /// leaving out archived cards. Soonest due first.
    pub fn due_reminders(&self, now: chrono::NaiveDateTime, now_unix: i64) -> Vec<(u64, u64)> {
        let mut found: Vec<(NaiveDate, u64, u64)> = Vec::new();
        for project in self
            .project_order
            .iter()
            .filter_map(|id| self.projects.get(id))
        {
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
                    if card.reminder_due(now, now_unix)
                        && let Some(due) = card.due
                    {
                        found.push((due, project.id, card.id));
                    }
                }
            }
        }
        found.sort();
        found
            .into_iter()
            .map(|(_, project, card)| (project, card))
            .collect()
    }

    /// Sets or clears a card's due date, e.g. from the calendar. Clearing it
    /// also drops the reminder and repeat, which need a date.
    pub fn set_due(&mut self, project_id: u64, card_id: u64, due: Option<NaiveDate>) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        if card.due == due {
            return false;
        }
        // Moving a card on the calendar keeps how long it runs.
        if let (Some(old), Some(new), Some(start)) = (card.due, due, card.start) {
            card.start = Some(start + (new - old));
        }
        card.due = due;
        card.snoozed_until = None;
        card.tidy_schedule();
        true
    }

    /// Dates a card and sets its time of day, or takes the time away.
    pub fn set_due_at(
        &mut self,
        project_id: u64,
        card_id: u64,
        due: NaiveDate,
        time: Option<TimeOfDay>,
    ) -> bool {
        let moved = self.set_due(project_id, card_id, Some(due));
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        if card.due_time == time {
            return moved;
        }
        card.due_time = time;
        true
    }

    pub fn rename_card(&mut self, project_id: u64, card_id: u64, title: &str) -> bool {
        let Some(mut card) = self.card(project_id, card_id).cloned() else {
            return false;
        };
        if title.trim().is_empty() {
            return false;
        }
        card.title = title.to_owned();
        self.save_card(project_id, &card)
    }

    /// Sets a custom field on a card; an empty text clears it.
    pub fn set_field_value(
        &mut self,
        project_id: u64,
        card_id: u64,
        field: u64,
        text: &str,
    ) -> bool {
        let Some(mut card) = self.card(project_id, card_id).cloned() else {
            return false;
        };
        if text.trim().is_empty() {
            card.fields.remove(&field);
        } else {
            card.fields.insert(field, text.trim().to_owned());
        }
        self.save_card(project_id, &card)
    }

    pub fn hide_table_column(&mut self, project_id: u64, key: &str, hidden: bool) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let was = project.table_hidden.iter().any(|other| other == key);
        if was == hidden {
            return false;
        }
        project.table_hidden.retain(|other| other != key);
        if hidden {
            project.table_hidden.push(key.to_owned());
        }
        true
    }

    pub fn set_priority(&mut self, project_id: u64, card_id: u64, priority: u8) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        let priority = priority.min(MAX_PRIORITY);
        std::mem::replace(&mut card.priority, priority) != priority
    }

    /// Sets the days a card takes, from the timeline. A single day has no
    /// start of its own.
    pub fn set_dates(
        &mut self,
        project_id: u64,
        card_id: u64,
        start: NaiveDate,
        due: NaiveDate,
    ) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        let start = (start < due).then_some(start);
        if card.due == Some(due) && card.start == start {
            return false;
        }
        if card.due != Some(due) {
            card.snoozed_until = None;
        }
        card.due = Some(due);
        card.start = start;
        card.tidy_schedule();
        true
    }

    /// Ticks one checklist item, from the board.
    pub fn tick_check_item(&mut self, project_id: u64, card_id: u64, index: usize) -> bool {
        let Some(item) = self
            .card_mut(project_id, card_id)
            .and_then(|card| card.checklist.get_mut(index))
        else {
            return false;
        };
        item.done = !item.done;
        true
    }

    /// Shows or hides a card's checklist on the board.
    pub fn toggle_checklist_open(&mut self, project_id: u64, card_id: u64) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        card.checklist_open = !card.checklist_open;
        true
    }

    /// A copy of a card right below it, without its comments and files.
    pub fn duplicate_card(
        &mut self,
        project_id: u64,
        card_id: u64,
        created_at: i64,
    ) -> Option<u64> {
        let project = self.projects.get(&project_id)?;
        let mut copy = project.cards.get(&card_id)?.clone();
        let column_id = project.column_of(card_id)?;
        let id = self.alloc();
        copy.id = id;
        copy.created_at = created_at;
        copy.attachments.clear();
        copy.cover_image = None;
        copy.comments.clear();
        copy.time_log.clear();
        copy.timer_since = None;
        copy.activity.clear();
        let project = self.projects.get_mut(&project_id)?;
        let column = project.columns.get_mut(&column_id)?;
        let place = column.card_ids.iter().position(|other| *other == card_id)?;
        column.card_ids.insert(place + 1, id);
        project.cards.insert(id, copy);
        Some(id)
    }

    /// The reminder has been seen; it stays quiet until the due date changes.
    pub fn dismiss_reminder(&mut self, project_id: u64, card_id: u64) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        if card.due.is_none() || card.reminded == card.due {
            return false;
        }
        card.reminded = card.due;
        card.snoozed_until = None;
        true
    }

    pub fn snooze_reminder(&mut self, project_id: u64, card_id: u64, until: i64) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        card.snoozed_until = Some(until);
        true
    }

    /// Adds a custom field to a project. Choice fields take their options
    /// as "Low, Medium, High".
    pub fn add_field(
        &mut self,
        project_id: u64,
        name: &str,
        kind: FieldKind,
        options: &str,
    ) -> Option<u64> {
        let project = self.projects.get(&project_id)?;
        let name = trim_chars(name.trim(), MAX_FIELD_NAME);
        if project.fields.len() >= MAX_FIELDS || name.is_empty() {
            return None;
        }
        let options = parse_options(options);
        if kind == FieldKind::Choice && options.is_empty() {
            return None;
        }
        // From the board's counter, so fields added on two synced computers
        // at once don't share an id.
        let id = self.alloc();
        let project = self.projects.get_mut(&project_id)?;
        project.fields.push(Field {
            id,
            name,
            kind,
            options: if kind == FieldKind::Choice {
                options
            } else {
                Vec::new()
            },
        });
        Some(id)
    }

    /// Renames a field and, for a choice field, sets its options. Values
    /// that are no longer an option are cleared.
    pub fn update_field(
        &mut self,
        project_id: u64,
        field_id: u64,
        name: &str,
        options: &str,
    ) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let Some(field) = project.fields.iter_mut().find(|field| field.id == field_id) else {
            return false;
        };
        let name = trim_chars(name.trim(), MAX_FIELD_NAME);
        let options = if field.kind == FieldKind::Choice {
            parse_options(options)
        } else {
            Vec::new()
        };
        if name.is_empty() || (field.kind == FieldKind::Choice && options.is_empty()) {
            return false;
        }
        if field.name == name && field.options == options {
            return false;
        }
        field.name = name;
        field.options = options;
        let fields = project.fields.clone();
        for card in project.cards.values_mut() {
            card.fields = clean_fields(&card.fields, &fields);
        }
        true
    }

    /// Removes a field and its value from every card of the project.
    pub fn delete_field(&mut self, project_id: u64, field_id: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let before = project.fields.len();
        project.fields.retain(|field| field.id != field_id);
        if project.fields.len() == before {
            return false;
        }
        for card in project.cards.values_mut() {
            card.fields.remove(&field_id);
        }
        true
    }

    pub fn add_label(&mut self, project_id: u64, name: &str, color: u8) -> Option<u64> {
        // Numbered like cards, so labels made on two synced computers differ
        // and a deleted label's number isn't used again. The labels a project
        // starts with count from one on their own.
        let id = loop {
            let id = self.alloc();
            let project = self.projects.get(&project_id)?;
            if project.labels.len() >= MAX_LABELS {
                return None;
            }
            if project.labels.iter().all(|label| label.id != id) {
                break id;
            }
        };
        let project = self.projects.get_mut(&project_id)?;
        project.labels.push(Label {
            id,
            name: trim_chars(name.trim(), MAX_LABEL_NAME),
            color: color.min(COLOR_COUNT - 1),
        });
        Some(id)
    }

    pub fn update_label(&mut self, project_id: u64, label_id: u64, name: &str, color: u8) -> bool {
        let Some(label) = self
            .projects
            .get_mut(&project_id)
            .and_then(|project| project.labels.iter_mut().find(|label| label.id == label_id))
        else {
            return false;
        };
        let name = trim_chars(name.trim(), MAX_LABEL_NAME);
        let color = color.min(COLOR_COUNT - 1);
        if label.name == name && label.color == color {
            return false;
        }
        label.name = name;
        label.color = color;
        true
    }

    /// Removes a label from the project and from every card that wore it.
    pub fn delete_label(&mut self, project_id: u64, label_id: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let before = project.labels.len();
        project.labels.retain(|label| label.id != label_id);
        if project.labels.len() == before {
            return false;
        }
        for card in project.cards.values_mut() {
            card.labels.retain(|id| *id != label_id);
        }
        true
    }

    pub fn set_project_color(&mut self, project_id: u64, color: u8) -> bool {
        match self.projects.get_mut(&project_id) {
            Some(project) if color < COLOR_COUNT && project.color != Some(color) => {
                project.color = Some(color);
                true
            }
            _ => false,
        }
    }

    pub fn set_ground(&mut self, project_id: u64, ground: u8) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let ground = ground.min(BACKGROUND_COUNT - 1);
        if project.ground == ground {
            return false;
        }
        project.ground = ground;
        true
    }

    pub fn delete_card(&mut self, project_id: u64, card_id: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        if project.cards.remove(&card_id).is_none() {
            return false;
        }
        for column in project.columns.values_mut() {
            column.card_ids.retain(|id| *id != card_id);
        }
        project.archived.retain(|id| *id != card_id);
        true
    }

    /// Takes a card off the board and keeps it in the project's archive.
    pub fn archive_card(&mut self, project_id: u64, card_id: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        let Some(column_id) = project.column_of(card_id) else {
            return false;
        };
        if let Some(column) = project.columns.get_mut(&column_id) {
            column.card_ids.retain(|id| *id != card_id);
        }
        if let Some(card) = project.cards.get_mut(&card_id) {
            card.archived_from = Some(column_id);
            card.log(Activity::Archived { at: now_unix() });
        }
        project.archived.insert(0, card_id);
        true
    }

    /// Archives every card in a list, e.g. to clear out "Bitti".
    pub fn archive_column_cards(&mut self, project_id: u64, column_id: u64) -> usize {
        let ids = self
            .projects
            .get(&project_id)
            .and_then(|project| project.columns.get(&column_id))
            .map(|column| column.card_ids.clone())
            .unwrap_or_default();
        ids.iter()
            .rev()
            .filter(|id| self.archive_card(project_id, **id))
            .count()
    }

    /// Puts an archived card back at the end of the list it came from,
    /// or of the first list when that one is gone.
    pub fn restore_card(&mut self, project_id: u64, card_id: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        if !project.archived.contains(&card_id) {
            return false;
        }
        let from = project
            .cards
            .get(&card_id)
            .and_then(|card| card.archived_from)
            .filter(|id| project.columns.contains_key(id));
        let Some(column_id) = from.or_else(|| project.column_order.first().copied()) else {
            return false;
        };
        project.archived.retain(|id| *id != card_id);
        let to = project
            .columns
            .get(&column_id)
            .map(|column| column.title.clone())
            .unwrap_or_default();
        if let Some(card) = project.cards.get_mut(&card_id) {
            card.archived_from = None;
            card.log(Activity::Restored { at: now_unix(), to });
        }
        if let Some(column) = project.columns.get_mut(&column_id) {
            column.card_ids.push(card_id);
        }
        true
    }

    /// Moves several cards together to `to_column`, in their board order,
    /// placed where `index` points once the dragged card `lead` is lifted out
    /// (the same counting as `place_card`). Returns how many moved.
    pub fn move_cards(
        &mut self,
        project_id: u64,
        ids: &[u64],
        lead: u64,
        to_column: u64,
        index: usize,
    ) -> usize {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return 0;
        };
        if !project.columns.contains_key(&to_column) {
            return 0;
        }
        // Board order, so the cards keep their order when they land.
        let ordered: Vec<(u64, u64)> = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .flat_map(|column| column.card_ids.iter().map(move |card| (column.id, *card)))
            .filter(|(_, card)| ids.contains(card))
            .collect();
        if ordered.is_empty() {
            return 0;
        }
        // The card the group lands in front of: the one at `index` once the
        // lead is lifted out, skipping cards that are moving too.
        let target: Vec<u64> = project.columns[&to_column]
            .card_ids
            .iter()
            .copied()
            .filter(|card| *card != lead)
            .collect();
        let before = project.columns[&to_column].card_ids.clone();
        let anchor = target
            .iter()
            .skip(index)
            .find(|card| !ids.contains(card))
            .copied();
        for column in project.columns.values_mut() {
            column.card_ids.retain(|card| !ids.contains(card));
        }
        let to_ids = &mut project
            .columns
            .get_mut(&to_column)
            .expect("checked above")
            .card_ids;
        let at = anchor
            .and_then(|anchor| to_ids.iter().position(|card| *card == anchor))
            .unwrap_or(to_ids.len());
        for (offset, (_, card)) in ordered.iter().enumerate() {
            to_ids.insert(at + offset, *card);
        }
        // Everything was there already.
        if *to_ids == before {
            return 0;
        }
        for (from, card) in &ordered {
            if *from != to_column {
                project.log_move(*card, *from, to_column);
            }
        }
        ordered.len()
    }

    /// Puts a label on every card given; if all of them have it already,
    /// takes it off instead.
    pub fn toggle_label_on(&mut self, project_id: u64, ids: &[u64], label: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        if !project.labels.iter().any(|l| l.id == label) {
            return false;
        }
        let cards: Vec<u64> = ids
            .iter()
            .copied()
            .filter(|id| project.cards.contains_key(id))
            .collect();
        if cards.is_empty() {
            return false;
        }
        let all_have = cards
            .iter()
            .all(|id| project.cards[id].labels.contains(&label));
        for id in cards {
            let card = project.cards.get_mut(&id).expect("filtered above");
            if all_have {
                card.labels.retain(|l| *l != label);
            } else if !card.labels.contains(&label) {
                card.labels.push(label);
            }
        }
        true
    }

    /// Moves a card to `index` in `to_column`, counting positions as they are
    /// once the card has been lifted out. An index past the end appends.
    pub fn place_card(
        &mut self,
        project_id: u64,
        card_id: u64,
        to_column: u64,
        index: usize,
    ) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        if !project.columns.contains_key(&to_column) {
            return false;
        }
        let Some(from_column) = project.column_of(card_id) else {
            return false;
        };
        let from_ids = &mut project
            .columns
            .get_mut(&from_column)
            .expect("source column")
            .card_ids;
        let Some(old) = from_ids.iter().position(|id| *id == card_id) else {
            return false;
        };
        from_ids.remove(old);
        let to_ids = &mut project
            .columns
            .get_mut(&to_column)
            .expect("destination column")
            .card_ids;
        let index = index.min(to_ids.len());
        to_ids.insert(index, card_id);
        if from_column != to_column {
            project.log_move(card_id, from_column, to_column);
        }
        from_column != to_column || index != old
    }

    pub fn set_collapsed(&mut self, project_id: u64, column_id: u64, collapsed: bool) -> bool {
        let Some(column) = self
            .projects
            .get_mut(&project_id)
            .and_then(|project| project.columns.get_mut(&column_id))
        else {
            return false;
        };
        if column.collapsed == collapsed {
            return false;
        }
        column.collapsed = collapsed;
        true
    }

    pub fn set_limit(&mut self, project_id: u64, column_id: u64, limit: Option<u32>) -> bool {
        let limit = limit.filter(|limit| *limit > 0);
        let Some(column) = self
            .projects
            .get_mut(&project_id)
            .and_then(|project| project.columns.get_mut(&column_id))
        else {
            return false;
        };
        if column.limit == limit {
            return false;
        }
        column.limit = limit;
        true
    }

    /// Moves a card. `before` is the card it should sit in front of.
    /// `None` appends to the column.
    pub fn relocate(
        &mut self,
        project_id: u64,
        card_id: u64,
        to_column: u64,
        before: Option<u64>,
    ) -> bool {
        if before == Some(card_id) {
            return false;
        }
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        if !project.columns.contains_key(&to_column) || !project.cards.contains_key(&card_id) {
            return false;
        }
        let Some(from_column) = project
            .columns
            .values()
            .find(|column| column.card_ids.contains(&card_id))
            .map(|column| column.id)
        else {
            return false;
        };

        let from_ids = &mut project
            .columns
            .get_mut(&from_column)
            .expect("source column")
            .card_ids;
        let Some(pos) = from_ids.iter().position(|id| *id == card_id) else {
            return false;
        };
        from_ids.remove(pos);

        if from_column == to_column {
            // Dropping onto a card below puts the moved card after it,
            // so a card can step down by one place.
            let index = match before {
                Some(before_id) => match from_ids.iter().position(|id| *id == before_id) {
                    Some(target) if target >= pos => target + 1,
                    Some(target) => target,
                    None => from_ids.len(),
                },
                None => from_ids.len(),
            };
            if index == pos {
                from_ids.insert(pos, card_id);
                return false;
            }
            from_ids.insert(index, card_id);
            return true;
        }

        let to_ids = &mut project
            .columns
            .get_mut(&to_column)
            .expect("destination column")
            .card_ids;
        let index = match before {
            Some(before_id) => to_ids
                .iter()
                .position(|id| *id == before_id)
                .unwrap_or(to_ids.len()),
            None => to_ids.len(),
        };
        to_ids.insert(index, card_id);
        project.log_move(card_id, from_column, to_column);
        true
    }

    pub fn add_comment(&mut self, project_id: u64, card_id: u64, text: &str) -> bool {
        let text = trim_chars(text.trim(), MAX_COMMENT);
        if text.is_empty() {
            return false;
        }
        let id = self.alloc();
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        card.comments.push(Comment {
            id,
            text,
            at: now_unix(),
        });
        true
    }

    pub fn delete_comment(&mut self, project_id: u64, card_id: u64, comment_id: u64) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        let before = card.comments.len();
        card.comments.retain(|comment| comment.id != comment_id);
        card.comments.len() != before
    }

    /// Records a file that `store::copy_attachment` has already copied in.
    /// Returns the new attachment's id.
    pub fn add_attachment(
        &mut self,
        project_id: u64,
        card_id: u64,
        name: &str,
        file: &str,
        size: u64,
    ) -> Option<u64> {
        if self
            .card(project_id, card_id)
            .is_none_or(|card| card.attachments.len() >= MAX_ATTACHMENTS)
        {
            return None;
        }
        let id = self.alloc();
        let card = self.card_mut(project_id, card_id)?;
        card.attachments.push(Attachment {
            id,
            name: name.to_owned(),
            file: file.to_owned(),
            size,
            added_at: now_unix(),
        });
        Some(id)
    }

    /// Takes the attachment off the card. The copied file stays until the
    /// next start, so Ctrl+Z can bring the attachment back.
    pub fn remove_attachment(&mut self, project_id: u64, card_id: u64, attachment_id: u64) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        let before = card.attachments.len();
        card.attachments
            .retain(|attachment| attachment.id != attachment_id);
        if card.cover_image == Some(attachment_id) {
            card.cover_image = None;
        }
        card.attachments.len() != before
    }

    /// Uses an image attachment as the cover, or clears it with `None`.
    pub fn set_cover_image(
        &mut self,
        project_id: u64,
        card_id: u64,
        attachment_id: Option<u64>,
    ) -> bool {
        let Some(card) = self.card_mut(project_id, card_id) else {
            return false;
        };
        let valid = attachment_id.filter(|id| {
            card.attachments
                .iter()
                .any(|attachment| attachment.id == *id && attachment.is_image())
        });
        if attachment_id.is_some() && valid.is_none() {
            return false;
        }
        if card.cover_image == valid {
            return false;
        }
        card.cover_image = valid;
        if valid.is_some() {
            card.cover = None;
        }
        true
    }

    /// Every attachment file still in use, across all projects, archive included.
    pub fn attachment_files(&self) -> std::collections::HashSet<String> {
        self.projects
            .values()
            .flat_map(|project| project.cards.values())
            .flat_map(|card| card.attachments.iter())
            .map(|attachment| attachment.file.clone())
            .collect()
    }

    pub fn card(&self, project_id: u64, card_id: u64) -> Option<&Card> {
        self.projects.get(&project_id)?.cards.get(&card_id)
    }

    pub(crate) fn card_mut(&mut self, project_id: u64, card_id: u64) -> Option<&mut Card> {
        self.projects.get_mut(&project_id)?.cards.get_mut(&card_id)
    }

    pub fn dismiss_sample(&mut self, project_id: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project_id) else {
            return false;
        };
        if !project.sample {
            return false;
        }
        project.sample = false;
        true
    }

    pub fn active(&self) -> Option<&Project> {
        self.active_project_id.and_then(|id| self.projects.get(&id))
    }

    pub fn card_count(project: &Project) -> usize {
        project
            .column_order
            .iter()
            .map(|id| {
                project
                    .columns
                    .get(id)
                    .map(|column| column.card_ids.len())
                    .unwrap_or(0)
            })
            .sum()
    }

    pub(crate) fn alloc(&mut self) -> u64 {
        let mut id = self.next_id;
        if SPREAD_IDS.with(std::cell::Cell::get) {
            // Two computers sharing a synced board would otherwise both hand
            // out the next number. The time in seconds and 20 random bits
            // keep their new ids apart, and stay well under 2^53.
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default();
            let random = std::collections::hash_map::RandomState::new();
            let noise = std::hash::BuildHasher::hash_one(&random, (id, now.subsec_nanos()));
            let from_clock = (now.as_secs() << 20) + noise % (1 << 20);
            // Already past the clock (many ids this second): a small random
            // step, so the counter doesn't run far ahead.
            id = if from_clock > id {
                from_clock
            } else {
                id + 1 + noise % (1 << 12)
            };
        }
        self.next_id = id + 1;
        id
    }
}

thread_local! {
    // Per thread: the app runs on one, and tests in parallel don't meet.
    static SPREAD_IDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// While the board is in a synced folder, new ids are spread out so that
/// two computers adding cards at the same time don't pick the same one.
pub fn set_spread_ids(on: bool) {
    SPREAD_IDS.with(|spread| spread.set(on));
}

pub fn normalize(mut board: Board) -> Board {
    board
        .project_order
        .retain(|id| board.projects.contains_key(id));
    let mut max_id = 0_u64;
    for project in board.projects.values_mut() {
        max_id = max_id.max(project.id);
        let mut seen = std::collections::BTreeSet::new();
        project
            .column_order
            .retain(|id| project.columns.contains_key(id) && seen.insert(*id));
        if project.column_order.is_empty() {
            continue;
        }
        let order = project.column_order.clone();
        project.columns.retain(|id, _| order.contains(id));
        let mut used = std::collections::BTreeSet::new();
        for column_id in &order {
            let Some(column) = project.columns.get_mut(column_id) else {
                continue;
            };
            column.id = *column_id;
            max_id = max_id.max(column.id);
            column
                .card_ids
                .retain(|id| project.cards.contains_key(id) && used.insert(*id));
        }
        project
            .archived
            .retain(|id| project.cards.contains_key(id) && used.insert(*id));
        project.cards.retain(|id, card| {
            max_id = max_id.max(*id);
            for attachment in &card.attachments {
                max_id = max_id.max(attachment.id);
            }
            for comment in &card.comments {
                max_id = max_id.max(comment.id);
            }
            for entry in &card.time_log {
                max_id = max_id.max(entry.id);
            }
            card.id = *id;
            used.contains(id)
        });
        project.labels.truncate(MAX_LABELS);
        let mut label_ids = std::collections::BTreeSet::new();
        project.labels.retain(|label| label_ids.insert(label.id));
        max_id = max_id.max(label_ids.last().copied().unwrap_or(0));
        for label in &mut project.labels {
            label.color = label.color.min(COLOR_COUNT - 1);
            label.name = trim_chars(label.name.trim(), MAX_LABEL_NAME);
        }
        if project.ground >= BACKGROUND_COUNT {
            project.ground = 0;
        }
        project.fields.truncate(MAX_FIELDS);
        let mut field_ids = std::collections::BTreeSet::new();
        project.fields.retain(|field| field_ids.insert(field.id));
        for field in &project.fields {
            max_id = max_id.max(field.id);
        }
        for field in &mut project.fields {
            field.name = clean_title(&field.name, "?");
            field.name = trim_chars(&field.name, MAX_FIELD_NAME);
            field.options = parse_options(&field.options.join(","));
        }
        let mut rules = std::mem::take(&mut project.rules);
        rules.truncate(crate::rules::MAX_RULES);
        rules.retain(|rule| rule.is_whole(project));
        for rule in &rules {
            max_id = max_id.max(rule.id);
        }
        project.rules = rules;
        let fields = project.fields.clone();
        for card in project.cards.values_mut() {
            // Dates no calendar here can show; adding days to them overflows.
            let shown = |date: &NaiveDate| (1..=9999).contains(&chrono::Datelike::year(date));
            card.due = card.due.filter(shown);
            card.start = card.start.filter(shown);
            card.fields = clean_fields(&card.fields, &fields);
            card.priority = card.priority.min(MAX_PRIORITY);
            card.estimate = card.estimate.filter(|m| (1..=MAX_ESTIMATE).contains(m));
            for item in &mut card.checklist {
                item.due = item.due.filter(shown);
            }
            let mut seen = std::collections::BTreeSet::new();
            card.labels
                .retain(|id| label_ids.contains(id) && seen.insert(*id));
            card.cover = card.cover.filter(|color| *color < COLOR_COUNT);
            card.checklist = clean_checklist(&card.checklist);
            card.comments
                .retain(|comment| !comment.text.trim().is_empty());
            card.attachments
                .retain(|attachment| is_safe_attachment_path(&attachment.file));
            if card.cover_attachment().is_none() {
                card.cover_image = None;
            }
            card.tidy_schedule();
        }
    }
    board.projects.retain(|id, project| {
        project.id = *id;
        !project.column_order.is_empty() && !project.name.trim().is_empty()
    });
    board
        .project_order
        .retain(|id| board.projects.contains_key(id));
    if !board
        .active_project_id
        .is_some_and(|id| board.projects.contains_key(&id))
    {
        board.active_project_id = board.project_order.first().copied();
    }
    max_id = max_id.max(crate::lists::tidy(&mut board.lists));
    crate::links::tidy(&mut board);
    if board.next_id <= max_id {
        board.next_id = max_id + 1;
    }
    board.templates.truncate(MAX_TEMPLATES);
    for template in &mut board.templates {
        template.name = clean_title(&template.name, "");
        template.columns.truncate(MAX_COLUMNS);
        for title in &mut template.columns {
            *title = clean_title(title, crate::i18n::t().list_fallback);
        }
        template.labels.truncate(MAX_LABELS);
        for (name, color) in &mut template.labels {
            *name = trim_chars(name.trim(), MAX_LABEL_NAME);
            *color = (*color).min(COLOR_COUNT - 1);
        }
        template.labels.retain(|(name, _)| !name.is_empty());
    }
    board
        .templates
        .retain(|t| !t.name.is_empty() && !t.columns.is_empty());
    board.card_templates.truncate(MAX_CARD_TEMPLATES);
    for template in &mut board.card_templates {
        template.name = clean_title(&template.name, "");
        template.title = trim_chars(template.title.trim(), MAX_TITLE);
        template.note = trim_chars(template.note.trim(), MAX_NOTE);
        template.cover = template.cover.filter(|color| *color < COLOR_COUNT);
        template.labels.truncate(MAX_LABELS);
        for (name, color) in &mut template.labels {
            *name = trim_chars(name.trim(), MAX_LABEL_NAME);
            *color = (*color).min(COLOR_COUNT - 1);
        }
        template.labels.retain(|(name, _)| !name.is_empty());
        template.checklist = template
            .checklist
            .iter()
            .map(|text| trim_chars(text.trim(), MAX_CHECK_TEXT))
            .filter(|text| !text.is_empty())
            .take(MAX_CHECK_ITEMS)
            .collect();
    }
    board
        .card_templates
        .retain(|t| !t.name.is_empty() && !t.title.is_empty());
    board
}

/// Unticks every Markdown task box ("- [x] …") in a description, for the
/// next copy of a repeating card.
fn untick_tasks(note: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in note.lines() {
        let trimmed = line.trim_start();
        let indent = &line[..line.len() - trimmed.len()];
        let ticked = ["- ", "* ", "+ "].iter().find_map(|marker| {
            trimmed
                .strip_prefix(marker)
                .and_then(|rest| {
                    rest.strip_prefix("[x]")
                        .or_else(|| rest.strip_prefix("[X]"))
                })
                .map(|rest| format!("{indent}{marker}[ ]{rest}"))
        });
        out.push(ticked.unwrap_or_else(|| line.to_owned()));
    }
    let mut text = out.join("\n");
    if note.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// An attachment path must stay inside the attachments folder: "12/name.ext",
/// with no ".." and no absolute path, even in a hand-edited save file.
pub fn is_safe_attachment_path(file: &str) -> bool {
    let path = std::path::Path::new(file);
    !file.is_empty()
        && path.is_relative()
        && path
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
}

pub(crate) fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn clean_checklist(items: &[CheckItem]) -> Vec<CheckItem> {
    items
        .iter()
        .filter_map(|item| {
            let text = trim_chars(item.text.trim(), MAX_CHECK_TEXT);
            (!text.is_empty()).then_some(CheckItem {
                text,
                done: item.done,
                due: item.due,
            })
        })
        .take(MAX_CHECK_ITEMS)
        .collect()
}

pub(crate) fn clean_title(value: &str, fallback: &str) -> String {
    let trimmed = trim_chars(value.trim(), MAX_TITLE);
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed
    }
}

pub(crate) fn trim_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// The calendar day of a unix time where the person is.
pub fn date_of(unix: i64) -> NaiveDate {
    chrono::DateTime::from_timestamp(unix, 0)
        .map(|time| time.with_timezone(&chrono::Local).date_naive())
        .unwrap_or_default()
}

/// "20 Kas" / "Nov 20" in the interface language; the year is added when it
/// is not this year.
pub fn format_day(date: NaiveDate, today: NaiveDate) -> String {
    crate::i18n::format_day_in(crate::i18n::current(), date, today)
}

/// A card's dates in a line: "Dec 28 – Dec 30 14:00", or with `long` the
/// full due date, "December 30, 2026 14:00". Empty without a due date.
pub fn schedule_text(card: &Card, today: NaiveDate, long: bool) -> String {
    let Some(due) = card.due else {
        return String::new();
    };
    let mut text = if long {
        format_long(due)
    } else {
        format_day(due, today)
    };
    if let Some(time) = card.due_time {
        text = format!("{text} {}", time.label());
    }
    if let Some(start) = card.start.filter(|start| *start < due) {
        text = format!("{} – {text}", format_day(start, today));
    }
    text
}

/// "20 Kasım 2026" / "November 20, 2026" in the interface language.
/// "Every week", "Every 3 days" or "Weekdays only".
pub fn repeat_text(card: &Card) -> Option<String> {
    let repeat = card.repeat?;
    let index = Repeat::ALL.iter().position(|other| *other == repeat)?;
    let s = crate::i18n::t();
    let text = if card.repeat_every > 1 {
        crate::i18n::fill(s.repeat_every_n[index], &[&card.repeat_every])
    } else if card.repeat_weekdays {
        return Some(s.weekdays_only.to_owned());
    } else {
        s.repeat_options[index + 1].to_owned()
    };
    Some(if card.repeat_weekdays {
        format!("{text} · {}", s.weekdays_only)
    } else {
        text
    })
}

pub fn format_long(date: NaiveDate) -> String {
    crate::i18n::format_long_in(crate::i18n::current(), date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_fields_keep_only_values_they_can_hold() {
        let mut board = Board::empty();
        let project = board.add_project("Shop");
        let column = board.projects[&project].column_order[0];
        let card = board.add_card(project, column, "Order", "", 0).unwrap();
        let customer = board
            .add_field(project, "Customer", FieldKind::Text, "")
            .unwrap();
        let amount = board
            .add_field(project, "Amount", FieldKind::Number, "")
            .unwrap();
        let size = board
            .add_field(project, "Size", FieldKind::Choice, "S, M, M, L,")
            .unwrap();
        assert_eq!(board.projects[&project].fields[2].options, ["S", "M", "L"]);
        assert!(
            board
                .add_field(project, "Empty", FieldKind::Choice, " , ")
                .is_none()
        );

        let mut draft = board.projects[&project].cards[&card].clone();
        draft.fields.insert(customer, "  Acme ".into());
        draft.fields.insert(amount, "12,5".into());
        draft.fields.insert(size, "XL".into());
        draft.fields.insert(99, "gone".into());
        assert!(board.save_card(project, &draft));
        let kept = &board.projects[&project].cards[&card].fields;
        assert_eq!(kept.get(&customer).map(String::as_str), Some("Acme"));
        assert_eq!(kept.get(&amount).map(String::as_str), Some("12,5"));
        assert_eq!(kept.len(), 2, "XL isn't an option, 99 isn't a field");

        draft.fields.insert(amount, "lots".into());
        draft.fields.insert(size, "M".into());
        board.save_card(project, &draft);
        let kept = &board.projects[&project].cards[&card].fields;
        assert!(!kept.contains_key(&amount));
        assert_eq!(kept.get(&size).map(String::as_str), Some("M"));

        // Dropping M from the options clears it; deleting a field clears it too.
        assert!(board.update_field(project, size, "Size", "S, L"));
        assert!(
            !board.projects[&project].cards[&card]
                .fields
                .contains_key(&size)
        );
        assert!(board.delete_field(project, customer));
        assert!(board.projects[&project].cards[&card].fields.is_empty());
        assert_eq!(board.projects[&project].fields.len(), 2);
    }

    #[test]
    fn numbers_read_the_way_people_type_them() {
        assert_eq!(parse_number("1500"), Some(1500.0));
        assert_eq!(parse_number("12,5"), Some(12.5));
        assert_eq!(parse_number("1,500.25"), Some(1500.25));
        assert_eq!(parse_number(" -3 "), Some(-3.0));
        assert_eq!(parse_number("1 000"), Some(1000.0));
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number("inf"), None);
    }

    #[test]
    fn a_new_project_starts_with_three_columns() {
        let mut board = Board::empty();
        let id = board.add_project("Kitchen");
        let project = &board.projects[&id];
        let titles: Vec<_> = project
            .column_order
            .iter()
            .map(|column_id| project.columns[column_id].title.as_str())
            .collect();
        assert_eq!(titles, ["Yapılacak", "Sürüyor", "Bitti"]);
    }

    #[test]
    fn a_list_sorts_its_cards_and_moves_among_the_others() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let lists = board.projects[&id].column_order.clone();
        let cards = ["Ink", "apple", "Bread"].map(|title| {
            board
                .add_card(id, lists[0], title, "", title.len() as i64)
                .unwrap()
        });
        let day = NaiveDate::from_ymd_opt(2027, 1, 2);
        board.set_due(id, cards[2], day);
        board.set_priority(id, cards[0], 1);
        let label = board.projects[&id].labels[0].id;
        board.toggle_label_on(id, &[cards[1]], label);
        let mut sorted = |order| {
            board.sort_column(id, lists[0], order);
            board.projects[&id].columns[&lists[0]].card_ids.clone()
        };
        assert_eq!(sorted(CardOrder::Name), [cards[1], cards[2], cards[0]]);
        assert_eq!(sorted(CardOrder::Date), [cards[2], cards[1], cards[0]]);
        assert_eq!(sorted(CardOrder::Label), [cards[1], cards[2], cards[0]]);
        assert_eq!(sorted(CardOrder::Priority), [cards[0], cards[1], cards[2]]);
        assert_eq!(sorted(CardOrder::Newest)[2], cards[0]);

        assert!(board.place_column(id, lists[0], 2));
        assert_eq!(
            board.projects[&id].column_order,
            [lists[1], lists[2], lists[0]]
        );
        assert!(!board.place_column(id, lists[0], 9), "already last");
    }

    #[test]
    fn a_column_can_be_inserted_between_the_first_and_second() {
        let mut board = Board::empty();
        let id = board.add_project("School");
        assert!(board.insert_column(id, 1, "On hold").is_some());
        let project = &board.projects[&id];
        let titles: Vec<_> = project
            .column_order
            .iter()
            .map(|column_id| project.columns[column_id].title.as_str())
            .collect();
        assert_eq!(titles, ["Yapılacak", "On hold", "Sürüyor", "Bitti"]);
    }

    #[test]
    fn cards_move_across_columns_and_reorder() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let doing = board.projects[&id].column_order[1];
        let first = board.add_card(id, todo, "One", "", 0).unwrap();
        let second = board.add_card(id, todo, "Two", "", 0).unwrap();
        assert!(board.relocate(id, first, doing, None));
        assert_eq!(board.projects[&id].columns[&todo].card_ids, vec![second]);
        assert_eq!(board.projects[&id].columns[&doing].card_ids, vec![first]);
        let third = board.add_card(id, todo, "Three", "", 0).unwrap();
        assert!(board.relocate(id, third, todo, Some(second)));
        assert_eq!(
            board.projects[&id].columns[&todo].card_ids,
            vec![third, second]
        );
    }

    #[test]
    fn a_card_dropped_on_the_next_card_moves_down_one_place() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let a = board.add_card(id, todo, "A", "", 0).unwrap();
        let b = board.add_card(id, todo, "B", "", 0).unwrap();
        let c = board.add_card(id, todo, "C", "", 0).unwrap();
        assert!(board.relocate(id, a, todo, Some(b)));
        assert_eq!(board.projects[&id].columns[&todo].card_ids, vec![b, a, c]);
        assert!(board.relocate(id, c, todo, Some(b)));
        assert_eq!(board.projects[&id].columns[&todo].card_ids, vec![c, b, a]);
    }

    #[test]
    fn a_card_listed_in_two_columns_is_kept_once() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let columns = board.projects[&id].column_order.clone();
        let card = board.add_card(id, columns[0], "One", "", 0).unwrap();
        board
            .projects
            .get_mut(&id)
            .unwrap()
            .columns
            .get_mut(&columns[1])
            .unwrap()
            .card_ids
            .push(card);
        let board = normalize(board);
        assert_eq!(Board::card_count(&board.projects[&id]), 1);
    }

    #[test]
    fn saving_a_card_cleans_labels_checklist_and_cover() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card_id = board.add_card(id, todo, "One", "", 0).unwrap();
        let mut draft = board.projects[&id].cards[&card_id].clone();
        draft.title = "   ".to_owned();
        draft.labels = vec![2, 2, 99];
        draft.cover = Some(COLOR_COUNT + 3);
        draft.due_done = true;
        draft.checklist = vec![
            CheckItem {
                text: "  milk ".to_owned(),
                done: true,
                due: None,
            },
            CheckItem {
                text: " ".to_owned(),
                done: false,
                due: None,
            },
        ];
        assert!(board.save_card(id, &draft));
        let card = &board.projects[&id].cards[&card_id];
        assert_eq!(card.title, "One");
        assert_eq!(card.labels, vec![2]);
        assert_eq!(card.cover, None);
        assert!(card.due_done, "a card without a date can be done");
        assert_eq!(card.checklist.len(), 1);
        assert_eq!(card.checklist[0].text, "milk");
        assert_eq!(card.progress(), Some((1, 1)));
        assert!(
            !board.save_card(id, &draft),
            "a second save changes nothing"
        );
    }

    #[test]
    fn deleting_a_label_takes_it_off_every_card() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card_id = board.add_card(id, todo, "One", "", 0).unwrap();
        let mut draft = board.projects[&id].cards[&card_id].clone();
        draft.labels = vec![1, 3];
        board.save_card(id, &draft);
        assert!(board.delete_label(id, 3));
        assert_eq!(board.projects[&id].cards[&card_id].labels, vec![1]);
        assert_eq!(board.projects[&id].labels.len(), 5);
        let added = board.add_label(id, "Meeting", 6).unwrap();
        assert_eq!(added, 7);
    }

    #[test]
    fn due_dates_turn_soon_then_overdue() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let mut card = Card::new(1, "One".to_owned(), String::new(), 0);
        assert_eq!(card.due_state(today), None);
        card.due = Some(today + chrono::Duration::days(5));
        assert_eq!(card.due_state(today), Some(DueState::Later));
        card.due = Some(today + chrono::Duration::days(1));
        assert_eq!(card.due_state(today), Some(DueState::Soon));
        card.due = Some(today - chrono::Duration::days(1));
        assert_eq!(card.due_state(today), Some(DueState::Overdue));
        card.due_done = true;
        assert_eq!(card.due_state(today), Some(DueState::Done));
    }

    #[test]
    fn archived_cards_leave_the_board_and_come_back_to_their_list() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let columns = board.projects[&id].column_order.clone();
        let a = board.add_card(id, columns[2], "A", "", 0).unwrap();
        let b = board.add_card(id, columns[2], "B", "", 0).unwrap();
        assert_eq!(board.archive_column_cards(id, columns[2]), 2);
        assert!(board.projects[&id].columns[&columns[2]].card_ids.is_empty());
        assert_eq!(board.projects[&id].archived.len(), 2);
        assert_eq!(Board::card_count(&board.projects[&id]), 0);
        let board_again = normalize(board.clone());
        assert_eq!(
            board_again.projects[&id].archived.len(),
            2,
            "normalize keeps the archive"
        );
        assert!(board.restore_card(id, a));
        assert_eq!(board.projects[&id].columns[&columns[2]].card_ids, vec![a]);
        assert!(board.delete_card(id, b));
        assert!(board.projects[&id].archived.is_empty());
    }

    #[test]
    fn a_card_can_be_placed_at_an_exact_spot() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let columns = board.projects[&id].column_order.clone();
        let a = board.add_card(id, columns[0], "A", "", 0).unwrap();
        let b = board.add_card(id, columns[0], "B", "", 0).unwrap();
        let c = board.add_card(id, columns[0], "C", "", 0).unwrap();
        assert!(board.place_card(id, a, columns[0], 2));
        assert_eq!(
            board.projects[&id].columns[&columns[0]].card_ids,
            vec![b, c, a]
        );
        assert!(
            !board.place_card(id, a, columns[0], 2),
            "same spot is no change"
        );
        assert!(board.place_card(id, c, columns[1], 9));
        assert_eq!(board.projects[&id].columns[&columns[1]].card_ids, vec![c]);
    }

    #[test]
    fn a_list_over_its_limit_says_so() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let column = board.projects[&id].column_order[1];
        assert!(board.set_limit(id, column, Some(1)));
        board.add_card(id, column, "A", "", 0);
        assert!(!board.projects[&id].columns[&column].over_limit());
        board.add_card(id, column, "B", "", 0);
        assert!(board.projects[&id].columns[&column].over_limit());
        assert!(
            board.set_limit(id, column, Some(0)),
            "zero clears the limit"
        );
        assert_eq!(board.projects[&id].columns[&column].limit, None);
        assert!(board.set_collapsed(id, column, true));
        assert!(!board.set_collapsed(id, column, true));
    }

    #[test]
    fn the_last_column_cannot_be_deleted() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let columns = board.projects[&id].column_order.clone();
        let card = board.add_card(id, columns[1], "Taslak", "not", 0).unwrap();
        assert!(board.delete_column(id, columns[1]));
        assert!(!board.projects[&id].cards.contains_key(&card));
        assert!(board.delete_column(id, columns[0]));
        assert!(!board.delete_column(id, columns[2]));
        assert_eq!(board.projects[&id].column_order, vec![columns[2]]);
    }

    #[test]
    fn column_count_stops_at_the_limit() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        for index in 0..20 {
            board.insert_column(id, 1, &format!("Ara {index}"));
        }
        assert_eq!(board.projects[&id].column_order.len(), MAX_COLUMNS);
    }

    #[test]
    fn removing_the_open_project_selects_a_neighbor() {
        let mut board = Board::empty();
        let first = board.add_project("One");
        let second = board.add_project("Two");
        assert!(board.remove_project(second));
        assert_eq!(board.active_project_id, Some(first));
        assert!(board.remove_project(first));
        assert_eq!(board.active_project_id, None);
    }

    #[test]
    fn sample_board_has_four_cards() {
        let board = Board::sample(1_700_000_000);
        let project = board.active().unwrap();
        assert!(project.sample);
        assert_eq!(Board::card_count(project), 4);
    }

    #[test]
    fn dates_use_turkish_month_names() {
        let day = date_of(1_795_132_800);
        assert_eq!(format_day(day, day), "20 Kas");
        let next_year = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        assert_eq!(format_day(day, next_year), "20 Kas 2026");
    }

    #[test]
    fn moves_archives_and_completion_are_kept_in_the_history() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let doing = board.projects[&id].column_order[1];
        let card = board.add_card(id, todo, "One", "", 0).unwrap();
        assert!(board.relocate(id, card, doing, None));
        assert!(board.archive_card(id, card));
        assert!(board.restore_card(id, card));
        let mut draft = board.card(id, card).unwrap().clone();
        draft.due = Some(NaiveDate::from_ymd_opt(2026, 11, 20).unwrap());
        draft.due_done = true;
        assert!(board.save_card(id, &draft));
        let doing_title = board.projects[&id].columns[&doing].title.clone();
        let todo_title = board.projects[&id].columns[&todo].title.clone();
        let kinds: Vec<_> = board
            .card(id, card)
            .unwrap()
            .activity
            .iter()
            .map(|a| match a {
                Activity::Moved { from, to, .. } => format!("moved {from}>{to}"),
                Activity::Archived { .. } => "archived".to_owned(),
                Activity::Restored { to, .. } => format!("restored {to}"),
                Activity::Completed { .. } => "completed".to_owned(),
            })
            .collect();
        assert_eq!(
            kinds,
            [
                format!("moved {todo_title}>{doing_title}"),
                "archived".to_owned(),
                format!("restored {doing_title}"),
                "completed".to_owned(),
            ]
        );
    }

    #[test]
    fn comments_attachments_and_the_image_cover() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card = board.add_card(id, todo, "One", "", 0).unwrap();
        assert!(!board.add_comment(id, card, "   "));
        assert!(board.add_comment(id, card, " Called them "));
        let comment = board.card(id, card).unwrap().comments[0].clone();
        assert_eq!(comment.text, "Called them");

        let pdf = board
            .add_attachment(id, card, "bill.pdf", "1/bill.pdf", 10)
            .unwrap();
        let photo = board
            .add_attachment(id, card, "tap.JPG", "1/tap.JPG", 10)
            .unwrap();
        assert!(!board.set_cover_image(id, card, Some(pdf)), "not an image");
        assert!(board.set_cover_image(id, card, Some(photo)));
        assert_eq!(
            board.card(id, card).unwrap().cover_attachment().unwrap().id,
            photo
        );
        assert!(board.remove_attachment(id, card, photo));
        assert_eq!(board.card(id, card).unwrap().cover_image, None);
        assert!(board.delete_comment(id, card, comment.id));

        // A hand-edited path that leaves the folder is dropped on load.
        let mut edited = board.clone();
        edited
            .projects
            .get_mut(&id)
            .unwrap()
            .cards
            .get_mut(&card)
            .unwrap()
            .attachments[0]
            .file = "../../secret.txt".to_owned();
        let edited = normalize(edited);
        assert!(edited.card(id, card).unwrap().attachments.is_empty());
    }

    #[test]
    fn cards_from_older_files_load_with_empty_history() {
        let json = r#"{"id":5,"title":"Milk","note":"","created_at":0}"#;
        let card: Card = serde_json::from_str(json).unwrap();
        assert!(
            card.attachments.is_empty() && card.comments.is_empty() && card.activity.is_empty()
        );
    }

    #[test]
    fn reminders_go_off_once_per_due_date_and_can_be_snoozed() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card = board.add_card(id, todo, "Pay rent", "", 0).unwrap();
        let due = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let mut draft = board.card(id, card).unwrap().clone();
        draft.due = Some(due);
        draft.remind = Some(Reminder::default());
        assert!(board.save_card(id, &draft));

        let at = |d: u32, h: u32| {
            NaiveDate::from_ymd_opt(2026, 11, d)
                .unwrap()
                .and_hms_opt(h, 0, 0)
                .unwrap()
        };
        assert!(
            board.due_reminders(at(30, 8), 0).is_empty(),
            "before 09:00 the day before"
        );
        assert_eq!(board.due_reminders(at(30, 9), 0), [(id, card)]);

        assert!(board.snooze_reminder(id, card, 100));
        assert!(board.due_reminders(at(30, 10), 50).is_empty());
        assert_eq!(board.due_reminders(at(30, 10), 100).len(), 1);

        assert!(board.dismiss_reminder(id, card));
        assert!(board.due_reminders(at(30, 11), 200).is_empty());

        // A new due date brings the reminder back.
        let mut draft = board.card(id, card).unwrap().clone();
        draft.due = NaiveDate::from_ymd_opt(2026, 12, 2);
        assert!(board.save_card(id, &draft));
        let later = NaiveDate::from_ymd_opt(2026, 12, 1)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        assert_eq!(board.due_reminders(later, 200).len(), 1);

        // Done cards and archived cards stay quiet.
        let mut draft = board.card(id, card).unwrap().clone();
        draft.due_done = true;
        assert!(board.save_card(id, &draft));
        assert!(board.due_reminders(later, 200).is_empty());
    }

    #[test]
    fn completing_a_repeating_card_opens_the_next_one_below_it() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let first = board.add_card(id, todo, "Water plants", "", 0).unwrap();
        let last = board.add_card(id, todo, "Other", "", 0).unwrap();
        let mut draft = board.card(id, first).unwrap().clone();
        draft.due = NaiveDate::from_ymd_opt(2026, 1, 31);
        draft.repeat = Some(Repeat::Monthly);
        draft.checklist = vec![CheckItem {
            text: "Ferns".into(),
            done: true,
            due: None,
        }];
        draft.note = "Plants\n- [x] ferns\n  - [X] cactus\n- [ ] palm".into();
        assert!(board.save_card(id, &draft));
        draft = board.card(id, first).unwrap().clone();
        draft.due_done = true;
        assert!(board.save_card(id, &draft));

        let ids = board.projects[&id].columns[&todo].card_ids.clone();
        assert_eq!(ids.len(), 3);
        assert_eq!((ids[0], ids[2]), (first, last));
        let next = board.card(id, ids[1]).unwrap();
        assert_eq!(next.title, "Water plants");
        assert_eq!(next.due, NaiveDate::from_ymd_opt(2026, 2, 28));
        assert_eq!(next.repeat, Some(Repeat::Monthly));
        assert!(!next.due_done && !next.checklist[0].done);
        assert_eq!(next.note, "Plants\n- [ ] ferns\n  - [ ] cactus\n- [ ] palm");
        assert_eq!(board.card(id, first).unwrap().repeat, None);

        // Unticking and ticking again doesn't make another copy.
        draft = board.card(id, first).unwrap().clone();
        draft.due_done = false;
        board.save_card(id, &draft);
        draft.due_done = true;
        board.save_card(id, &draft);
        assert_eq!(board.projects[&id].columns[&todo].card_ids.len(), 3);
    }

    #[test]
    fn repeats_step_by_day_week_and_month() {
        let day = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();
        assert_eq!(
            Repeat::Daily.next_on(day, None).0,
            NaiveDate::from_ymd_opt(2026, 4, 1).unwrap()
        );
        assert_eq!(
            Repeat::Weekly.next_on(day, None).0,
            NaiveDate::from_ymd_opt(2026, 4, 7).unwrap()
        );
        assert_eq!(
            Repeat::Monthly.next_on(day, None).0,
            NaiveDate::from_ymd_opt(2026, 4, 30).unwrap()
        );
    }

    #[test]
    fn saved_searches_are_kept_once_and_can_be_removed() {
        let mut board = Board::empty();
        assert!(!board.save_search("Nothing", "   "));
        assert!(board.save_search("Urgent this week", "label:urgent date:week"));
        assert!(board.save_search("", "no:date"));
        assert_eq!(
            board.saved_searches[1].name, "no:date",
            "an empty name uses the search"
        );
        assert!(board.save_search("Renamed", "label:urgent date:week"));
        assert_eq!(board.saved_searches.len(), 2);
        assert_eq!(board.saved_searches[0].name, "Renamed");
        assert!(board.remove_saved_search(0));
        assert!(!board.remove_saved_search(5));
        assert_eq!(board.saved_searches.len(), 1);
    }

    #[test]
    fn several_cards_move_together_in_board_order() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let order = board.projects[&id].column_order.clone();
        let (todo, doing) = (order[0], order[1]);
        let a = board.add_card(id, todo, "A", "", 0).unwrap();
        let b = board.add_card(id, todo, "B", "", 0).unwrap();
        let c = board.add_card(id, doing, "C", "", 0).unwrap();
        let d = board.add_card(id, doing, "D", "", 0).unwrap();
        // Drag B (with A picked too) to just before D in Doing.
        assert_eq!(board.move_cards(id, &[b, a], b, doing, 1), 2);
        assert_eq!(
            board.projects[&id].columns[&doing].card_ids,
            vec![c, a, b, d]
        );
        assert!(board.projects[&id].columns[&todo].card_ids.is_empty());
        assert!(matches!(
            board.card(id, a).unwrap().activity.last(),
            Some(Activity::Moved { .. })
        ));
        // Past the end appends.
        assert_eq!(board.move_cards(id, &[c, d], c, todo, usize::MAX), 2);
        assert_eq!(board.projects[&id].columns[&todo].card_ids, vec![c, d]);
    }

    #[test]
    fn a_label_goes_on_all_cards_or_comes_off_all() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let a = board.add_card(id, todo, "A", "", 0).unwrap();
        let b = board.add_card(id, todo, "B", "", 0).unwrap();
        let label = board.projects[&id].labels[0].id;
        let mut draft = board.card(id, a).unwrap().clone();
        draft.labels = vec![label];
        board.save_card(id, &draft);
        assert!(board.toggle_label_on(id, &[a, b], label));
        assert!(board.card(id, b).unwrap().labels.contains(&label));
        assert!(board.toggle_label_on(id, &[a, b], label));
        assert!(board.card(id, a).unwrap().labels.is_empty());
        assert!(!board.toggle_label_on(id, &[a], 999));
    }

    #[test]
    fn imports_keep_long_titles_and_checklists_in_the_description() {
        let mut board = Board::empty();
        let long = "x".repeat(120);
        let mut card = Card::imported(long.clone(), "notes".into(), 0);
        card.checklist = (0..55)
            .map(|n| CheckItem {
                text: format!("item {n}"),
                done: n == 52,
                due: None,
            })
            .collect();
        let id = board.import_project("P", Vec::new(), vec![("L".into(), vec![card])], Vec::new());
        let project = &board.projects[&id];
        let card = project.cards.values().next().unwrap();
        assert_eq!(card.title.chars().count(), MAX_TITLE);
        assert!(card.note.starts_with(&long));
        assert_eq!(card.checklist.len(), MAX_CHECK_ITEMS);
        assert!(card.note.contains("- [ ] item 50") && card.note.contains("- [x] item 52"));
        assert!(card.note.contains("notes"));
    }

    #[test]
    fn project_template_copies_lists_and_labels_without_cards() {
        let mut board = Board::empty();
        let id = board.add_project("Kitchen");
        assert!(board.save_project_as_template(id, "Kitchen shape"));
        assert_eq!(board.templates.len(), 1);
        assert_eq!(board.templates[0].columns.len(), 3);
        let fresh = board.add_project_from_template(0, "New kitchen").unwrap();
        let project = &board.projects[&fresh];
        assert_eq!(project.column_order.len(), 3);
        assert!(project.cards.is_empty());
        assert!(!project.labels.is_empty());
        assert!(board.remove_template(0));
        assert!(board.templates.is_empty());
    }

    #[test]
    fn card_template_keeps_note_checklist_and_labels() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card_id = board.add_card(id, todo, "Invoice", "Pay gas", 0).unwrap();
        let label = board.projects[&id].labels[0].id;
        let label_name = board.projects[&id].labels[0].name.clone();
        let mut draft = board.card(id, card_id).unwrap().clone();
        draft.labels = vec![label];
        draft.cover = Some(2);
        draft.checklist = vec![
            CheckItem {
                text: "Find bill".into(),
                done: true,
                due: None,
            },
            CheckItem {
                text: "Pay".into(),
                done: false,
                due: None,
            },
        ];
        board.save_card(id, &draft);
        assert!(board.save_card_as_template(id, card_id, "Bill"));
        assert_eq!(board.card_templates.len(), 1);
        let doing = board.projects[&id].column_order[1];
        let fresh = board.add_card_from_template(id, doing, 0, 10).unwrap();
        let card = board.card(id, fresh).unwrap();
        assert_eq!(card.title, "Invoice");
        assert_eq!(card.note, "Pay gas");
        assert_eq!(card.cover, Some(2));
        assert_eq!(card.checklist.len(), 2);
        assert!(card.checklist.iter().all(|item| !item.done));
        assert!(
            board.projects[&id]
                .labels
                .iter()
                .any(|label| label.name == label_name && card.labels.contains(&label.id))
        );
        assert!(board.remove_card_template(0));
    }

    #[test]
    fn start_and_time_need_a_due_date_and_follow_it() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card_id = board.add_card(id, todo, "Launch", "", 0).unwrap();
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();

        // Without a due date, a start and a time are dropped.
        let mut draft = board.card(id, card_id).unwrap().clone();
        draft.start = Some(day(1));
        draft.due_time = Some(TimeOfDay::new(14, 30));
        board.save_card(id, &draft);
        let card = board.card(id, card_id).unwrap();
        assert_eq!((card.start, card.due_time), (None, None));

        // A start after the due date is dropped too.
        draft.due = Some(day(10));
        draft.start = Some(day(12));
        board.save_card(id, &draft);
        assert_eq!(board.card(id, card_id).unwrap().start, None);

        draft.start = Some(day(8));
        board.save_card(id, &draft);
        let card = board.card(id, card_id).unwrap();
        assert_eq!(
            (card.start, card.due_time),
            (Some(day(8)), Some(TimeOfDay::new(14, 30)))
        );

        // Moving it on the calendar keeps its length.
        assert!(board.set_due(id, card_id, Some(day(20))));
        assert_eq!(board.card(id, card_id).unwrap().start, Some(day(18)));
        // Clearing the date clears the rest.
        assert!(board.set_due(id, card_id, None));
        let card = board.card(id, card_id).unwrap();
        assert_eq!((card.start, card.due_time), (None, None));
    }

    #[test]
    fn a_repeating_card_brings_its_start_and_time_along() {
        let mut board = Board::empty();
        let id = board.add_project("Home");
        let todo = board.projects[&id].column_order[0];
        let card_id = board.add_card(id, todo, "Bins", "", 0).unwrap();
        let mut draft = board.card(id, card_id).unwrap().clone();
        draft.due = NaiveDate::from_ymd_opt(2026, 12, 10);
        draft.start = NaiveDate::from_ymd_opt(2026, 12, 9);
        draft.due_time = Some(TimeOfDay::new(7, 0));
        draft.repeat = Some(Repeat::Weekly);
        board.save_card(id, &draft);
        draft.due_done = true;
        board.save_card(id, &draft);
        let next = board.projects[&id]
            .cards
            .values()
            .find(|card| !card.due_done)
            .expect("the next one");
        assert_eq!(next.due, NaiveDate::from_ymd_opt(2026, 12, 17));
        assert_eq!(next.start, NaiveDate::from_ymd_opt(2026, 12, 16));
        assert_eq!(next.due_time, Some(TimeOfDay::new(7, 0)));
    }

    #[test]
    fn timed_cards_sort_before_untimed_ones_on_their_day() {
        let mut a = Card::imported("a".into(), String::new(), 0);
        let mut b = a.clone();
        a.due = NaiveDate::from_ymd_opt(2026, 12, 10);
        b.due = a.due;
        b.due_time = Some(TimeOfDay::new(23, 59));
        assert!(b.due_key() < a.due_key());
        let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        b.start = NaiveDate::from_ymd_opt(2026, 12, 8);
        crate::i18n::set(crate::i18n::Lang::En);
        assert_eq!(schedule_text(&b, today, false), "Dec 8 – Dec 10 23:59");
    }

    #[test]
    fn projects_move_and_cards_are_copied_next_to_themselves() {
        let mut board = Board::empty();
        let ids = ["a", "b", "c"].map(|name| board.add_project(name));
        assert!(board.move_project(ids[0], 2));
        assert_eq!(board.project_order, [ids[1], ids[2], ids[0]]);
        assert!(!board.move_project(ids[0], 99), "already last");

        let id = ids[0];
        let column = board.projects[&id].column_order[0];
        let first = board.add_card(id, column, "first", "note", 0).unwrap();
        let second = board.add_card(id, column, "second", "", 0).unwrap();
        board.add_comment(id, first, "said once");
        let copy = board.duplicate_card(id, first, 7).unwrap();
        assert_eq!(
            board.projects[&id].columns[&column].card_ids,
            [first, copy, second]
        );
        let copy = board.card(id, copy).unwrap();
        assert_eq!((copy.note.as_str(), copy.created_at), ("note", 7));
        assert!(copy.comments.is_empty());
    }

    #[test]
    fn field_options_come_on_lines_or_between_commas() {
        assert_eq!(parse_options("Low\n High , Low\n\n"), ["Low", "High"]);
    }

    #[test]
    fn a_monthly_card_for_the_31st_goes_back_to_the_31st() {
        let day = |m, d| NaiveDate::from_ymd_opt(2026, m, d).unwrap();
        let mut at = (day(1, 31), None);
        let mut seen = Vec::new();
        for _ in 0..4 {
            at = Repeat::Monthly.next_on(at.0, at.1);
            seen.push(at.0);
        }
        assert_eq!(seen, [day(2, 28), day(3, 31), day(4, 30), day(5, 31)]);
        // Moved to another day by hand since: that day counts.
        assert_eq!(Repeat::Monthly.next_on(day(2, 10), Some(31)).0, day(3, 10));
    }

    #[test]
    fn a_reminder_changed_after_it_was_dismissed_goes_off_again() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card = board.add_card(id, todo, "Call", "", 0).unwrap();
        let due = chrono::Local::now().date_naive() + chrono::Duration::days(1);
        let mut draft = board.card(id, card).unwrap().clone();
        draft.due = Some(due);
        draft.remind = Some(Reminder {
            days_before: 1,
            hour: 0,
            minute: 0,
        });
        assert!(board.save_card(id, &draft));
        assert!(board.dismiss_reminder(id, card));
        let mut draft = board.card(id, card).unwrap().clone();
        draft.remind = Some(Reminder {
            days_before: 0,
            hour: 9,
            minute: 0,
        });
        assert!(board.save_card(id, &draft));
        let then = due.and_hms_opt(9, 0, 0).unwrap();
        assert_eq!(board.due_reminders(then, 0).len(), 1);
    }

    #[test]
    fn an_import_keeps_what_is_too_long_somewhere_on_the_card() {
        let mut board = Board::empty();
        let labels = (0..25).map(|n| (format!("L{n}"), 0)).collect();
        let mut card = Card::imported("Big".into(), "n".repeat(MAX_NOTE), 5);
        card.labels = vec![2, 24];
        card.comments = vec![Comment {
            id: 0,
            text: "c".repeat(MAX_COMMENT + 7),
            at: 1,
        }];
        card.checklist = vec![CheckItem {
            text: "k".repeat(MAX_CHECK_TEXT + 3),
            done: false,
            due: None,
        }];
        let id = board.import_project("P", labels, vec![("A".into(), vec![card])], Vec::new());
        let card = board.projects[&id].cards.values().next().unwrap();
        let all: String = std::iter::once(card.note.as_str())
            .chain(card.comments.iter().map(|comment| comment.text.as_str()))
            .collect();
        assert_eq!(card.labels.len(), 1);
        assert!(all.contains("L24"));
        assert!(all.contains(&"k".repeat(MAX_CHECK_TEXT + 3)));
        assert_eq!(all.matches('c').count(), MAX_COMMENT + 7);
    }

    #[test]
    fn moving_cards_to_where_they_are_is_no_move() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        board.add_card(id, todo, "A", "", 0).unwrap();
        let last = board.projects[&id].columns[&todo].card_ids[0];
        assert_eq!(board.move_cards(id, &[last], last, todo, usize::MAX), 0);
    }

    #[test]
    fn dates_far_out_of_range_are_dropped_on_load() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card = board.add_card(id, todo, "A", "", 0).unwrap();
        board
            .projects
            .get_mut(&id)
            .unwrap()
            .cards
            .get_mut(&card)
            .unwrap()
            .due = Some(NaiveDate::MIN);
        assert_eq!(normalize(board).card(id, card).unwrap().due, None);
    }

    #[test]
    fn numbers_read_the_same_with_either_mark() {
        for text in ["1500,50", "1500.50", "1.500,50", "1,500.50", "1 500,50"] {
            assert_eq!(parse_number(text), Some(1500.5), "{text}");
        }
    }

    #[test]
    fn a_long_title_is_kept_whole_in_the_description() {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let long = "word ".repeat(40);
        let card = board.add_card(id, todo, &long, "", 0).unwrap();
        assert_eq!(board.card(id, card).unwrap().note, long.trim());
    }

    #[test]
    fn repeats_every_few_weeks_and_on_weekdays() {
        let day = |d| NaiveDate::from_ymd_opt(2027, 1, d).unwrap();
        // January 1, 2027 is a Friday.
        assert_eq!(Repeat::Weekly.step(day(1), None, 2, false).0, day(15));
        assert_eq!(Repeat::Daily.step(day(1), None, 0, true).0, day(4));
        assert_eq!(Repeat::Daily.step(day(1), None, 2, true).0, day(5));
        let quarter = Repeat::Monthly.step(day(31), None, 3, false);
        assert_eq!(quarter.0, NaiveDate::from_ymd_opt(2027, 4, 30).unwrap());
        assert_eq!(
            Repeat::Monthly.step(quarter.0, quarter.1, 1, false).0,
            NaiveDate::from_ymd_opt(2027, 5, 31).unwrap()
        );
    }
}
