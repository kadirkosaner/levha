//! Reading a board exported from Trello (Menu → Print, export and share →
//! Export as JSON) and turning it into a Levha project.
//!
//! Every field is optional, so exports from older or newer Trello versions
//! still read. What Levha has no place for is kept where it can be:
//! attachments become links at the end of the description, several
//! checklists become one, with each list's name as a heading item.

use std::collections::HashMap;

use chrono::{DateTime, Local, NaiveDate};
use serde::Deserialize;

use crate::model::{Board, Card, CheckItem, Comment};

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Export {
    name: String,
    labels: Vec<TrelloLabel>,
    lists: Vec<TrelloList>,
    cards: Vec<TrelloCard>,
    checklists: Vec<TrelloChecklist>,
    actions: Vec<TrelloAction>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TrelloLabel {
    id: String,
    name: String,
    color: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TrelloList {
    id: String,
    name: String,
    closed: bool,
    pos: f64,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct TrelloCard {
    id: String,
    name: String,
    desc: String,
    closed: bool,
    id_list: String,
    id_labels: Vec<String>,
    due: Option<String>,
    start: Option<String>,
    due_complete: bool,
    pos: f64,
    cover: Option<TrelloCover>,
    attachments: Vec<TrelloAttachment>,
    date_last_activity: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TrelloCover {
    color: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TrelloAttachment {
    name: String,
    url: String,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct TrelloChecklist {
    id_card: String,
    name: String,
    pos: f64,
    check_items: Vec<TrelloCheckItem>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TrelloCheckItem {
    name: String,
    state: String,
    pos: f64,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct TrelloAction {
    #[serde(rename = "type")]
    kind: String,
    date: String,
    data: TrelloActionData,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TrelloActionData {
    text: String,
    card: Option<TrelloRef>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TrelloRef {
    id: String,
}

/// A Trello board read and sorted, ready to preview and import.
pub struct Plan {
    pub name: String,
    labels: Vec<(String, u8)>,
    /// Open lists in board order, with their open cards.
    lists: Vec<(String, Vec<Card>)>,
    /// Archived cards, with the index of their list if it is still open.
    archived: Vec<(Option<usize>, Card)>,
}

impl Plan {
    pub fn list_summary(&self) -> Vec<(&str, usize)> {
        self.lists
            .iter()
            .map(|(name, cards)| (name.as_str(), cards.len()))
            .collect()
    }

    pub fn card_count(&self) -> usize {
        self.lists.iter().map(|(_, cards)| cards.len()).sum()
    }

    pub fn archived_count(&self) -> usize {
        self.archived.len()
    }

    #[cfg(test)]
    pub fn label_count(&self) -> usize {
        self.labels.len()
    }

    pub fn check_item_count(&self) -> usize {
        self.cards().map(|card| card.checklist.len()).sum()
    }

    pub fn comment_count(&self) -> usize {
        self.cards().map(|card| card.comments.len()).sum()
    }

    fn cards(&self) -> impl Iterator<Item = &Card> {
        self.lists
            .iter()
            .flat_map(|(_, cards)| cards.iter())
            .chain(self.archived.iter().map(|(_, card)| card))
    }

    /// Adds the board as a new project and returns its id.
    pub fn import(self, board: &mut Board, include_archived: bool) -> u64 {
        let archived = if include_archived {
            self.archived
        } else {
            Vec::new()
        };
        board.import_project(&self.name, self.labels, self.lists, archived)
    }
}

/// Trello's label and cover colors, in Levha's palette order: green,
/// yellow, orange, red, purple, blue, teal, lime, pink, gray. Shades such as
/// "green_dark" take their base color.
fn color(name: Option<&str>) -> Option<u8> {
    let base = name?.split('_').next()?;
    Some(match base {
        "green" => 0,
        "yellow" => 1,
        "orange" => 2,
        "red" => 3,
        "purple" => 4,
        "blue" => 5,
        "sky" => 6,
        "lime" => 7,
        "pink" => 8,
        "black" => 9,
        _ => return None,
    })
}

/// A Trello time such as "2026-11-25T12:00:00.000Z".
fn time(text: &str) -> Option<DateTime<chrono::Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|time| time.with_timezone(&chrono::Utc))
}

/// When a Trello card was made. Trello ids begin with eight hex digits
/// holding the creation time in Unix seconds.
fn id_time(id: &str) -> Option<i64> {
    let seconds = i64::from_str_radix(id.get(..8)?, 16).ok()?;
    // Trello started in 2011; anything earlier isn't a real time.
    (seconds > 1_293_840_000).then_some(seconds)
}

/// The local calendar day of a Trello due time.
fn local_day(text: &str) -> Option<NaiveDate> {
    time(text).map(|time| time.with_timezone(&Local).date_naive())
}

/// The local time of day of a Trello due time.
fn local_time(text: &str) -> Option<crate::model::TimeOfDay> {
    use chrono::Timelike;
    let time = time(text)?.with_timezone(&Local);
    Some(crate::model::TimeOfDay::new(
        time.hour() as u8,
        time.minute() as u8,
    ))
}

/// Reads a Trello export. Fails for anything that isn't a board.
pub fn read(text: &str) -> Result<Plan, ()> {
    let export: Export = serde_json::from_str(text).map_err(|_| ())?;
    if export.lists.is_empty() && export.cards.is_empty() {
        return Err(());
    }

    let label_index: HashMap<&str, usize> = export
        .labels
        .iter()
        .enumerate()
        .map(|(index, label)| (label.id.as_str(), index))
        .collect();
    let labels = export
        .labels
        .iter()
        .map(|label| {
            let color = color(label.color.as_deref()).unwrap_or(9);
            let name = if label.name.trim().is_empty() {
                crate::i18n::t().color_names[color as usize].to_owned()
            } else {
                label.name.clone()
            };
            (name, color)
        })
        .collect();

    let mut checklists: HashMap<&str, Vec<&TrelloChecklist>> = HashMap::new();
    for checklist in &export.checklists {
        checklists
            .entry(&checklist.id_card)
            .or_default()
            .push(checklist);
    }
    let mut comments: HashMap<&str, Vec<Comment>> = HashMap::new();
    for action in export.actions.iter().filter(|a| a.kind == "commentCard") {
        if let Some(card) = &action.data.card {
            comments.entry(&card.id).or_default().push(Comment {
                id: 0,
                text: action.data.text.clone(),
                at: time(&action.date).map_or(0, |time| time.timestamp()),
            });
        }
    }

    let imported_at = chrono::Utc::now().timestamp();
    let convert = |source: &TrelloCard| -> Card {
        let created = id_time(&source.id)
            .or_else(|| {
                source
                    .date_last_activity
                    .as_deref()
                    .and_then(time)
                    .map(|time| time.timestamp())
            })
            .unwrap_or(imported_at);
        let mut note = source.desc.trim().to_owned();
        let links: Vec<&TrelloAttachment> = source
            .attachments
            .iter()
            .filter(|attachment| attachment.url.starts_with("http"))
            .collect();
        if !links.is_empty() {
            if !note.is_empty() {
                note.push_str("\n\n");
            }
            note.push_str(&format!("### {}\n", crate::i18n::t().attachments));
            for attachment in links {
                let name = if attachment.name.trim().is_empty() {
                    attachment.url.as_str()
                } else {
                    attachment.name.trim()
                };
                note.push_str(&format!(
                    "- [{}]({})\n",
                    name.replace(['[', ']'], ""),
                    // A bracket would end the link early.
                    attachment.url.replace('(', "%28").replace(')', "%29")
                ));
            }
        }
        let mut card = Card::imported(source.name.clone(), note, created);
        card.labels = source
            .id_labels
            .iter()
            .filter_map(|id| label_index.get(id.as_str()).map(|index| *index as u64))
            .collect();
        card.due = source.due.as_deref().and_then(local_day);
        // Trello's due dates always carry a time; keep it.
        card.due_time = source.due.as_deref().and_then(local_time);
        card.start = source.start.as_deref().and_then(local_day);
        card.due_done = source.due_complete;
        card.cover = source
            .cover
            .as_ref()
            .and_then(|cover| color(cover.color.as_deref()));
        let mut lists = checklists
            .get(source.id.as_str())
            .cloned()
            .unwrap_or_default();
        lists.sort_by(|a, b| a.pos.total_cmp(&b.pos));
        let several = lists.len() > 1;
        for list in lists {
            if several && !list.name.trim().is_empty() {
                card.checklist.push(CheckItem {
                    text: format!("{}:", list.name.trim()),
                    done: false,
                    due: None,
                });
            }
            let mut items: Vec<&TrelloCheckItem> = list.check_items.iter().collect();
            items.sort_by(|a, b| a.pos.total_cmp(&b.pos));
            card.checklist
                .extend(items.into_iter().map(|item| CheckItem {
                    text: item.name.clone(),
                    done: item.state == "complete",
                    due: None,
                }));
        }
        let mut notes = comments
            .get(source.id.as_str())
            .cloned()
            .unwrap_or_default();
        notes.sort_by_key(|comment| comment.at);
        card.comments = notes;
        card
    };

    let mut open_lists: Vec<&TrelloList> =
        export.lists.iter().filter(|list| !list.closed).collect();
    open_lists.sort_by(|a, b| a.pos.total_cmp(&b.pos));
    let list_index: HashMap<&str, usize> = open_lists
        .iter()
        .enumerate()
        .map(|(index, list)| (list.id.as_str(), index))
        .collect();

    let mut cards: Vec<&TrelloCard> = export.cards.iter().collect();
    cards.sort_by(|a, b| a.pos.total_cmp(&b.pos));
    let mut lists: Vec<(String, Vec<Card>)> = open_lists
        .iter()
        .map(|list| (list.name.clone(), Vec::new()))
        .collect();
    let mut archived = Vec::new();
    for source in cards {
        let list = list_index.get(source.id_list.as_str()).copied();
        match (source.closed, list) {
            (false, Some(index)) => lists[index].1.push(convert(source)),
            // Archived, or on a list that was archived.
            _ => archived.push((list, convert(source))),
        }
    }

    Ok(Plan {
        name: export.name,
        labels,
        lists,
        archived,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPORT: &str = r#"{
        "name": "Kitchen",
        "labels": [
            {"id": "l1", "name": "Urgent", "color": "red"},
            {"id": "l2", "name": "", "color": "sky_dark"}
        ],
        "lists": [
            {"id": "b", "name": "Doing", "closed": false, "pos": 2},
            {"id": "a", "name": "To do", "closed": false, "pos": 1},
            {"id": "z", "name": "Old", "closed": true, "pos": 3}
        ],
        "cards": [
            {"id": "c2", "name": "Second", "idList": "a", "pos": 20, "idLabels": [],
             "desc": "", "closed": false},
            {"id": "c1", "name": "First", "idList": "a", "pos": 10, "idLabels": ["l1", "l2", "gone"],
             "desc": "**Tiles** from the shop", "closed": false,
             "due": "2026-11-25T12:00:00.000Z", "dueComplete": true,
             "cover": {"color": "green"},
             "attachments": [{"name": "Quote", "url": "https://trello.com/1/quote.pdf"}]},
            {"id": "c3", "name": "Gone", "idList": "a", "pos": 5, "closed": true},
            {"id": "c4", "name": "On an old list", "idList": "z", "pos": 1, "closed": false}
        ],
        "checklists": [
            {"idCard": "c1", "name": "Buy", "pos": 2, "checkItems": [
                {"name": "Grout", "state": "incomplete", "pos": 2},
                {"name": "Tiles", "state": "complete", "pos": 1}]},
            {"idCard": "c1", "name": "Call", "pos": 1, "checkItems": [
                {"name": "Plumber", "state": "complete", "pos": 1}]}
        ],
        "actions": [
            {"type": "commentCard", "date": "2026-11-20T10:00:00.000Z",
             "data": {"text": "Ordered", "card": {"id": "c1"}}},
            {"type": "updateCard", "date": "2026-11-21T10:00:00.000Z",
             "data": {"text": "", "card": {"id": "c1"}}}
        ]
    }"#;

    #[test]
    fn a_trello_board_becomes_a_project() {
        let plan = read(EXPORT).unwrap();
        assert_eq!(plan.list_summary(), [("To do", 2), ("Doing", 0)]);
        assert_eq!(
            (plan.card_count(), plan.archived_count(), plan.label_count()),
            (2, 2, 2)
        );
        assert_eq!((plan.check_item_count(), plan.comment_count()), (5, 1));

        let mut board = Board::empty();
        let id = plan.import(&mut board, true);
        let project = &board.projects[&id];
        assert_eq!(project.name, "Kitchen");
        assert_eq!(board.active_project_id, Some(id));
        assert_eq!(project.labels[0].color, 3);
        assert_eq!(project.labels[1].color, 6, "sky_dark is teal");
        assert!(
            !project.labels[1].name.is_empty(),
            "a nameless label gets its color's name"
        );

        let todo = &project.columns[&project.column_order[0]];
        let first = &project.cards[&todo.card_ids[0]];
        assert_eq!(first.title, "First");
        assert_eq!(first.labels.len(), 2, "an unknown label id is dropped");
        assert_eq!(first.cover, Some(0));
        assert!(first.due.is_some() && first.due_done);
        assert!(first.note.starts_with("**Tiles** from the shop"));
        assert!(
            first
                .note
                .contains("- [Quote](https://trello.com/1/quote.pdf)")
        );
        let items: Vec<(&str, bool)> = first
            .checklist
            .iter()
            .map(|item| (item.text.as_str(), item.done))
            .collect();
        assert_eq!(
            items,
            [
                ("Call:", false),
                ("Plumber", true),
                ("Buy:", false),
                ("Tiles", true),
                ("Grout", false)
            ]
        );
        assert_eq!(first.comments[0].text, "Ordered");
        assert_ne!(first.comments[0].id, 0);

        assert_eq!(project.archived.len(), 2);
        let restored_to: Vec<Option<u64>> = project
            .archived
            .iter()
            .map(|id| project.cards[id].archived_from)
            .collect();
        assert!(restored_to.contains(&Some(project.column_order[0])));
        assert!(
            restored_to.contains(&None),
            "its list was archived in Trello"
        );
    }

    #[test]
    fn card_ids_carry_their_creation_time() {
        assert_eq!(id_time("5f8d0d55b54764421b7156c3"), Some(0x5f8d0d55));
        assert_eq!(id_time("c1"), None);
        assert_eq!(id_time("00000001aaaaaaaaaaaaaaaa"), None);
        let plan = read(EXPORT).unwrap();
        let mut board = Board::empty();
        let id = plan.import(&mut board, false);
        assert!(
            board.projects[&id]
                .cards
                .values()
                .all(|card| card.created_at > 0),
            "cards without a usable id or date get the import time"
        );
    }

    #[test]
    fn archived_cards_can_be_left_out() {
        let mut board = Board::empty();
        let id = read(EXPORT).unwrap().import(&mut board, false);
        assert!(board.projects[&id].archived.is_empty());
        assert_eq!(Board::card_count(&board.projects[&id]), 2);
    }

    #[test]
    fn files_that_are_not_boards_are_refused() {
        assert!(read("not json").is_err());
        assert!(read("{}").is_err());
        assert!(read(r#"{"name": "x", "lists": []}"#).is_err());
        assert!(read(r#"[1, 2]"#).is_err());
    }
}
