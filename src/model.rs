use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub const MAX_COLUMNS: usize = 16;
/// Number of label and cover colors; the colors themselves live in `theme::LABEL_COLORS`.
pub const COLOR_COUNT: u8 = 10;
/// Number of board grounds: Plain, Stone, Mist, Paper. 0 is the theme's own board color.
pub const BACKGROUND_COUNT: u8 = 4;
pub const MAX_LABELS: usize = 20;
pub const MAX_LABEL_NAME: usize = 30;
pub const MAX_CHECK_ITEMS: usize = 50;
pub const MAX_CHECK_TEXT: usize = 200;
const MAX_TITLE: usize = 80;
const MAX_NOTE: usize = 20_000;
pub const MAX_COMMENT: usize = 2000;
pub const MAX_ATTACHMENTS: usize = 30;
/// The oldest entries go first once a card has this many.
const MAX_ACTIVITY: usize = 100;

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
}

impl Card {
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
            checklist: Vec::new(),
            archived_from: None,
            attachments: Vec::new(),
            cover_image: None,
            comments: Vec::new(),
            activity: Vec::new(),
        }
    }

    /// The image attachment used as the cover, if it is still attached.
    pub fn cover_attachment(&self) -> Option<&Attachment> {
        let id = self.cover_image?;
        self.attachments
            .iter()
            .find(|attachment| attachment.id == id && attachment.is_image())
    }

    fn log(&mut self, activity: Activity) {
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

    pub fn due_state(&self, today: NaiveDate) -> Option<DueState> {
        let due = self.due?;
        Some(if self.due_done {
            DueState::Done
        } else if due < today {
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
}

impl Project {
    fn log_move(&mut self, card_id: u64, from: u64, to: u64) {
        let title = |id: u64| {
            self.columns
                .get(&id)
                .map(|column| column.title.clone())
                .unwrap_or_default()
        };
        let (from, to) = (title(from), title(to));
        if let Some(card) = self.cards.get_mut(&card_id) {
            card.log(Activity::Moved {
                at: now_unix(),
                from,
                to,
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
}

impl Board {
    pub fn empty() -> Self {
        Self {
            next_id: 1,
            active_project_id: None,
            project_order: Vec::new(),
            projects: BTreeMap::new(),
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
            },
        );
        self.project_order.push(id);
        self.active_project_id = Some(id);
        id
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
        let title = trim_chars(title.trim(), MAX_TITLE);
        let note = trim_chars(note.trim(), MAX_NOTE);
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
        next.due_done = draft.due.is_some() && draft.due_done;
        next.checklist = clean_checklist(&draft.checklist);
        if next.due_done && !card.due_done {
            next.log(Activity::Completed { at: now_unix() });
        }
        if next == *card {
            return false;
        }
        *card = next;
        true
    }

    pub fn add_label(&mut self, project_id: u64, name: &str, color: u8) -> Option<u64> {
        let project = self.projects.get_mut(&project_id)?;
        if project.labels.len() >= MAX_LABELS {
            return None;
        }
        let id = project
            .labels
            .iter()
            .map(|label| label.id)
            .max()
            .unwrap_or(0)
            + 1;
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

    fn card_mut(&mut self, project_id: u64, card_id: u64) -> Option<&mut Card> {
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

    fn alloc(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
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
            card.id = *id;
            used.contains(id)
        });
        project.labels.truncate(MAX_LABELS);
        let mut label_ids = std::collections::BTreeSet::new();
        project.labels.retain(|label| label_ids.insert(label.id));
        for label in &mut project.labels {
            label.color = label.color.min(COLOR_COUNT - 1);
            label.name = trim_chars(label.name.trim(), MAX_LABEL_NAME);
        }
        if project.ground >= BACKGROUND_COUNT {
            project.ground = 0;
        }
        for card in project.cards.values_mut() {
            let mut seen = std::collections::BTreeSet::new();
            card.labels
                .retain(|id| label_ids.contains(id) && seen.insert(*id));
            card.cover = card.cover.filter(|color| *color < COLOR_COUNT);
            card.due_done &= card.due.is_some();
            card.checklist = clean_checklist(&card.checklist);
            card.comments
                .retain(|comment| !comment.text.trim().is_empty());
            card.attachments
                .retain(|attachment| is_safe_attachment_path(&attachment.file));
            if card.cover_attachment().is_none() {
                card.cover_image = None;
            }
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
    if board.next_id <= max_id {
        board.next_id = max_id + 1;
    }
    board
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

fn now_unix() -> i64 {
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
            })
        })
        .take(MAX_CHECK_ITEMS)
        .collect()
}

fn clean_title(value: &str, fallback: &str) -> String {
    let trimmed = trim_chars(value.trim(), MAX_TITLE);
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed
    }
}

fn trim_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// The UTC calendar day of a unix time.
pub fn date_of(unix: i64) -> NaiveDate {
    chrono::DateTime::from_timestamp(unix, 0)
        .map(|time| time.date_naive())
        .unwrap_or_default()
}

/// "20 Kas" / "Nov 20" in the interface language; the year is added when it
/// is not this year.
pub fn format_day(date: NaiveDate, today: NaiveDate) -> String {
    crate::i18n::format_day_in(crate::i18n::current(), date, today)
}

/// "20 Kasım 2026" / "November 20, 2026" in the interface language.
pub fn format_long(date: NaiveDate) -> String {
    crate::i18n::format_long_in(crate::i18n::current(), date)
}

#[cfg(test)]
mod tests {
    use super::*;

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
            },
            CheckItem {
                text: " ".to_owned(),
                done: false,
            },
        ];
        assert!(board.save_card(id, &draft));
        let card = &board.projects[&id].cards[&card_id];
        assert_eq!(card.title, "One");
        assert_eq!(card.labels, vec![2]);
        assert_eq!(card.cover, None);
        assert!(!card.due_done, "no date, so nothing to complete");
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
}
