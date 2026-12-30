//! Keeping one board in a folder that OneDrive, Dropbox or Google Drive
//! syncs, so several computers can use it.
//!
//! Levha watches the save file. When another computer's copy arrives, the
//! two are merged three ways against the version both started from: what
//! only one side changed is taken from that side, and where both changed
//! the same thing this computer's version wins. Lists of ids (cards in a
//! list, lists in a project, labels on a card) are merged item by item, so
//! a card added on one computer and another added on the other both stay.
//!
//! Sync services keep a "conflicted copy" when two computers write at once.
//! Those copies have no common starting point, so they are merged as a
//! union: everything in them that's missing here is added, nothing is
//! taken away.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Map, Value};

use crate::links::same_label;
use crate::model::{Board, Card, Field, Label, MAX_FIELDS, MAX_LABELS, Project, normalize};

/// Three-way merge of the board: `base` is the version both sides started
/// from, `ours` this computer's, `theirs` the one that just arrived.
pub fn merge(base: &Board, ours: &Board, theirs: &Board) -> Board {
    let (mut base, mut ours, mut theirs) = (base.clone(), ours.clone(), theirs.clone());
    follow_moves(&mut base, &mut ours, &mut theirs);
    drop_twins(&base, &mut ours, &mut theirs);
    merge_values(&to_value(&base), &ours, &theirs)
}

/// Merges a conflicted copy into this computer's board, adding what it has
/// and this one doesn't.
pub fn merge_copy(ours: &Board, copy: &Board) -> Board {
    let (mut ours, mut copy) = (ours.clone(), copy.clone());
    follow_moves(&mut Board::empty(), &mut ours, &mut copy);
    merge_values(&Value::Null, &ours, &copy)
}

/// Merges this computer's board into the one already in a sync folder. Boards
/// that never shared a file both number things from one, so whatever only
/// happens to have the same number gets a new one here first; otherwise one
/// of the two would be lost. The second value lists attachment files whose
/// path changed with their card's number, as (old, new).
pub fn join(ours: &Board, theirs: &Board) -> (Board, Vec<(String, String)>) {
    let mut ours = ours.clone();
    let mut next = ours.next_id.max(theirs.next_id);
    let mut moved = Vec::new();
    let mut renumbered = Vec::new();
    // The same number in another project there is another card, unless it is
    // this very card and was moved.
    let elsewhere = |project: u64, card: &Card| {
        theirs.find_card(card.id).is_some_and(|(home, other)| {
            home != project && (other.created_at != card.created_at || other.title != card.title)
        })
    };
    let ids: Vec<u64> = ours.projects.keys().copied().collect();
    for id in ids {
        let mut project = ours.projects.remove(&id).expect("just listed");
        let Some(there) = theirs.projects.get(&id) else {
            let clashing: Vec<u64> = project
                .cards
                .values()
                .filter(|card| elsewhere(id, card))
                .map(|card| card.id)
                .collect();
            for old in clashing {
                let new = take_id(&mut next);
                renumber_card(&mut project, old, new, &mut moved);
                renumbered.push((old, new));
            }
            ours.projects.insert(id, project);
            continue;
        };
        let same_card = |card: &Card| {
            there
                .cards
                .get(&card.id)
                .is_some_and(|other| other.created_at == card.created_at)
        };
        let related = project.cards.values().any(same_card)
            || (project.name == there.name && (project.cards.is_empty() || there.cards.is_empty()));
        // In a project both boards know, only cards made apart are renumbered.
        let clashing: Vec<u64> = project
            .cards
            .values()
            .filter(|card| {
                !related
                    || (there.cards.contains_key(&card.id) && !same_card(card))
                    || elsewhere(id, card)
            })
            .map(|card| card.id)
            .collect();
        for old in clashing {
            let new = take_id(&mut next);
            renumber_card(&mut project, old, new, &mut moved);
            renumbered.push((old, new));
        }
        for rule in &mut project.rules {
            if there
                .rules
                .iter()
                .any(|other| other.id == rule.id && other != rule)
            {
                rule.id = take_id(&mut next);
            }
        }
        let mut key = id;
        if !related {
            key = take_id(&mut next);
            // Its colour comes from its number until one is picked.
            project.color = Some(project.color_index());
            project.id = key;
            for place in ours.project_order.iter_mut().filter(|place| **place == id) {
                *place = key;
            }
            if ours.active_project_id == Some(id) {
                ours.active_project_id = Some(key);
            }
        }
        ours.projects.insert(key, project);
    }
    ours.next_id = next;
    relink(&mut ours, &renumbered);
    // Lists of things to tick have numbers of their own from the same count.
    for list in &mut ours.lists {
        let Some(there) = theirs.quick_list(list.id) else {
            continue;
        };
        if there.name != list.name {
            list.id = take_id(&mut ours.next_id);
            continue;
        }
        for item in &mut list.items {
            if there
                .items
                .iter()
                .any(|other| other.id == item.id && other.text != item.text)
            {
                item.id = take_id(&mut ours.next_id);
            }
        }
    }
    (merge_copy(&ours, theirs), moved)
}

/// Points links between cards at their new numbers.
fn relink(board: &mut Board, renumbered: &[(u64, u64)]) {
    let new = |id: &mut u64| {
        if let Some((_, to)) = renumbered.iter().find(|(from, _)| from == id) {
            *id = *to;
        }
    };
    for project in board.projects.values_mut() {
        for card in project.cards.values_mut() {
            card.blocked_by.iter_mut().for_each(new);
            card.parent.iter_mut().for_each(new);
        }
    }
    board.my_day.iter_mut().for_each(new);
}

/// The project each card is in.
fn homes(board: &Board) -> BTreeMap<u64, u64> {
    board
        .projects
        .values()
        .flat_map(|project| project.cards.keys().map(|card| (*card, project.id)))
        .collect()
}

/// A card moved to another project on one side is moved on the others too
/// before merging. It would otherwise look deleted here and new there, and
/// a change made to it meanwhile would leave two of it.
fn follow_moves(base: &mut Board, ours: &mut Board, theirs: &mut Board) {
    let (was, here, there) = (homes(base), homes(ours), homes(theirs));
    for (card, mine) in &here {
        let Some(other) = there.get(card).filter(|other| *other != mine) else {
            continue;
        };
        let (to, holder) = if was.get(card) == Some(mine) {
            (*other, &*theirs)
        } else {
            (*mine, &*ours)
        };
        let target = holder.projects[&to].clone();
        // The project may be new, or deleted on the other side meanwhile.
        let known = base.projects.get(&to).cloned().unwrap_or_else(|| {
            let mut bare = target.clone();
            bare.cards.clear();
            bare.archived.clear();
            for column in bare.columns.values_mut() {
                column.card_ids.clear();
            }
            bare
        });
        let mut made = Made {
            next: ours.next_id.max(theirs.next_id),
            labels: Vec::new(),
            fields: Vec::new(),
        };
        for board in [&mut *base, &mut *ours, &mut *theirs] {
            if !board.projects.contains_key(&to) {
                let elsewhere = homes(board);
                let mut project = known.clone();
                project.cards.retain(|id, _| !elsewhere.contains_key(id));
                let kept: BTreeSet<u64> = project.cards.keys().copied().collect();
                project.archived.retain(|id| kept.contains(id));
                for column in project.columns.values_mut() {
                    column.card_ids.retain(|id| kept.contains(id));
                }
                board.projects.insert(to, project);
            }
            rehome(board, *card, &target, &mut made);
        }
        ours.next_id = made.next;
    }
}

/// Labels and fields a moved card needs that its new project doesn't have.
/// All sides get the same ones, under the same number.
struct Made {
    next: u64,
    labels: Vec<Label>,
    fields: Vec<Field>,
}

/// Moves a card to the project `target` the way the side that moved it did:
/// labels and fields become the ones of the same name there.
fn rehome(board: &mut Board, card: u64, target: &Project, made: &mut Made) {
    let to = target.id;
    let Some(from) = board.find_card(card).map(|(project, _)| project) else {
        return;
    };
    if from == to || !board.projects.contains_key(&to) {
        return;
    }
    let source = board.projects.get_mut(&from).expect("found above");
    let (labels, fields) = (source.labels.clone(), source.fields.clone());
    let mut taken = source.cards.remove(&card).expect("found above");
    let archived = source.archived.contains(&card);
    source.archived.retain(|id| *id != card);
    for column in source.columns.values_mut() {
        column.card_ids.retain(|id| *id != card);
    }
    let home = board.projects.get_mut(&to).expect("checked above");

    let worn = std::mem::take(&mut taken.labels);
    for label in labels.iter().filter(|label| worn.contains(&label.id)) {
        let known = target.labels.iter().chain(&home.labels).chain(&made.labels);
        let found = known.into_iter().find(|other| same_label(other, label));
        let there = found.cloned().unwrap_or_else(|| {
            let mut new = label.clone();
            new.id = take_id(&mut made.next);
            made.labels.push(new.clone());
            new
        });
        taken.labels.push(there.id);
        if home.labels.iter().all(|other| other.id != there.id) && home.labels.len() < MAX_LABELS {
            home.labels.push(there);
        }
    }
    let values = std::mem::take(&mut taken.fields);
    for field in &fields {
        let Some(value) = values.get(&field.id) else {
            continue;
        };
        let known = target.fields.iter().chain(&home.fields).chain(&made.fields);
        let found = known
            .into_iter()
            .find(|other| other.name == field.name && other.kind == field.kind);
        let there = found.cloned().unwrap_or_else(|| {
            let mut new = field.clone();
            new.id = take_id(&mut made.next);
            made.fields.push(new.clone());
            new
        });
        taken.fields.insert(there.id, value.clone());
        if home.fields.iter().all(|other| other.id != there.id) && home.fields.len() < MAX_FIELDS {
            home.fields.push(there);
        }
    }

    home.cards.insert(card, taken);
    let first = home.column_order.first().copied();
    if archived {
        home.archived.push(card);
    } else if let Some(column) = first.and_then(|id| home.columns.get_mut(&id)) {
        column.card_ids.push(card);
    }
}

/// When a repeating card is finished on two computers before they sync, each
/// makes the next one. They are the same card, so one of them goes; both
/// computers pick the same one.
fn drop_twins(base: &Board, ours: &mut Board, theirs: &mut Board) {
    let bare = |card: &Card| {
        let mut card = card.clone();
        card.id = 0;
        card.created_at = 0;
        card.activity.clear();
        card
    };
    let fresh = |board: &Board, other: &Board, project: u64| -> Vec<Card> {
        board
            .projects
            .get(&project)
            .into_iter()
            .flat_map(|project| project.cards.values())
            .filter(|card| card.repeat.is_some())
            .filter(|card| base.find_card(card.id).is_none() && other.find_card(card.id).is_none())
            .cloned()
            .collect()
    };
    let ids: Vec<u64> = ours.projects.keys().copied().collect();
    for id in ids {
        let mut others = fresh(theirs, ours, id);
        for card in fresh(ours, theirs, id) {
            let same = bare(&card);
            let Some(at) = others.iter().position(|other| bare(other) == same) else {
                continue;
            };
            let twin = others.remove(at);
            if card.id > twin.id {
                forget(ours, id, card.id);
            } else {
                forget(theirs, id, twin.id);
            }
        }
    }
}

fn forget(board: &mut Board, project: u64, card: u64) {
    let Some(project) = board.projects.get_mut(&project) else {
        return;
    };
    project.cards.remove(&card);
    project.archived.retain(|id| *id != card);
    for column in project.columns.values_mut() {
        column.card_ids.retain(|id| *id != card);
    }
}

fn take_id(next: &mut u64) -> u64 {
    *next += 1;
    *next - 1
}

fn renumber_card(project: &mut Project, old: u64, new: u64, moved: &mut Vec<(String, String)>) {
    let Some(mut card) = project.cards.remove(&old) else {
        return;
    };
    card.id = new;
    for attachment in &mut card.attachments {
        // "12/photo.jpg": the folder is the card's number.
        if let Some((_, name)) = attachment.file.split_once('/') {
            let file = format!("{new}/{name}");
            moved.push((std::mem::replace(&mut attachment.file, file.clone()), file));
        }
    }
    project.cards.insert(new, card);
    let lists = project.columns.values_mut().map(|list| &mut list.card_ids);
    for ids in lists.chain([&mut project.archived]) {
        for id in ids.iter_mut().filter(|id| **id == old) {
            *id = new;
        }
    }
}

/// What one side changed and the other deleted is kept by the merge, but the
/// deletion took it out of the lists that show it. Puts it back in them, so
/// it isn't dropped or left where nobody sees it.
fn put_back(board: &mut Board, ours: &Board, theirs: &Board) {
    for id in board.projects.keys() {
        if !board.project_order.contains(id) {
            board.project_order.push(*id);
        }
    }
    for (id, project) in &mut board.projects {
        for column in project.columns.keys() {
            if !project.column_order.contains(column) {
                project.column_order.push(*column);
            }
        }
        let shown: BTreeSet<u64> = project
            .columns
            .values()
            .flat_map(|column| &column.card_ids)
            .chain(&project.archived)
            .copied()
            .collect();
        let lost: Vec<u64> = project
            .cards
            .keys()
            .copied()
            .filter(|card| !shown.contains(card))
            .collect();
        for card in lost {
            let sides = [theirs, ours].map(|side| side.projects.get(id));
            if sides
                .iter()
                .flatten()
                .any(|side| side.archived.contains(&card))
            {
                project.archived.push(card);
                continue;
            }
            let column = sides
                .iter()
                .flatten()
                .find_map(|side| side.column_of(card))
                .filter(|column| project.columns.contains_key(column))
                .or_else(|| project.column_order.first().copied());
            if let Some(column) = column.and_then(|id| project.columns.get_mut(&id)) {
                column.card_ids.push(card);
            }
        }
    }
}

fn merge_values(base: &Value, ours: &Board, theirs: &Board) -> Board {
    let merged = merge_value(base, &to_value(ours), &to_value(theirs));
    let Ok(mut board) = serde_json::from_value::<Board>(merged) else {
        return ours.clone();
    };
    put_back(&mut board, ours, theirs);
    // Which project is open is this computer's business.
    board.active_project_id = ours
        .active_project_id
        .filter(|id| board.projects.contains_key(id))
        .or_else(|| board.project_order.first().copied());
    board.next_id = board.next_id.max(ours.next_id).max(theirs.next_id);
    board.keep_one_timer();
    normalize(board)
}

fn to_value(board: &Board) -> Value {
    serde_json::to_value(board).expect("board serializes")
}

fn merge_value(base: &Value, ours: &Value, theirs: &Value) -> Value {
    if ours == theirs || theirs == base {
        return ours.clone();
    }
    if ours == base {
        return theirs.clone();
    }
    match (ours, theirs) {
        (Value::Object(o), Value::Object(t)) => {
            let empty = Map::new();
            Value::Object(merge_objects(base.as_object().unwrap_or(&empty), o, t))
        }
        (Value::Array(o), Value::Array(t)) => {
            let empty = Vec::new();
            merge_arrays(base.as_array().unwrap_or(&empty), o, t)
        }
        // Both changed the same value: this computer's stays.
        _ => ours.clone(),
    }
}

fn merge_objects(
    base: &Map<String, Value>,
    ours: &Map<String, Value>,
    theirs: &Map<String, Value>,
) -> Map<String, Value> {
    let mut out = Map::new();
    let keys = ours
        .keys()
        .chain(theirs.keys().filter(|key| !ours.contains_key(*key)));
    for key in keys {
        let value = match (base.get(key), ours.get(key), theirs.get(key)) {
            (b, Some(o), Some(t)) => Some(merge_value(b.unwrap_or(&Value::Null), o, t)),
            // Added on one side.
            (None, Some(o), None) => Some(o.clone()),
            (None, None, Some(t)) => Some(t.clone()),
            // Removed on one side: gone, unless the other side changed it,
            // in which case the change is kept rather than lost.
            (Some(b), Some(o), None) => (o != b).then(|| o.clone()),
            (Some(b), None, Some(t)) => (t != b).then(|| t.clone()),
            _ => None,
        };
        if let Some(value) = value {
            out.insert(key.clone(), value);
        }
    }
    out
}

/// Lists of ids are merged item by item, and so are lists of things with
/// an id (labels, comments, attachments). Any other list is taken whole.
fn merge_arrays(base: &[Value], ours: &[Value], theirs: &[Value]) -> Value {
    let all = || base.iter().chain(ours).chain(theirs);
    if all().all(Value::is_u64) {
        let ids = |list: &[Value]| list.iter().filter_map(Value::as_u64).collect::<Vec<_>>();
        let merged = merge_order(&ids(base), &ids(ours), &ids(theirs));
        return Value::Array(merged.into_iter().map(Value::from).collect());
    }
    let id_of = |value: &Value| value.get("id").and_then(Value::as_u64);
    if all().all(|value| id_of(value).is_some()) {
        let ids = |list: &[Value]| list.iter().filter_map(id_of).collect::<Vec<_>>();
        let find =
            |list: &[Value], id: u64| list.iter().find(|value| id_of(value) == Some(id)).cloned();
        let order = merge_order(&ids(base), &ids(ours), &ids(theirs));
        let items = order.into_iter().filter_map(|id| {
            match (find(base, id), find(ours, id), find(theirs, id)) {
                (b, Some(o), Some(t)) => Some(merge_value(&b.unwrap_or(Value::Null), &o, &t)),
                (_, Some(o), None) => Some(o),
                (_, None, Some(t)) => Some(t),
                _ => None,
            }
        });
        return Value::Array(items.collect());
    }
    Value::Array(ours.to_vec())
}

/// This computer's order, without what the other side removed, with what
/// the other side added placed after the item it followed there.
fn merge_order(base: &[u64], ours: &[u64], theirs: &[u64]) -> Vec<u64> {
    let mut out: Vec<u64> = ours
        .iter()
        .copied()
        .filter(|id| !(base.contains(id) && !theirs.contains(id)))
        .collect();
    for (index, id) in theirs.iter().enumerate() {
        if out.contains(id) || base.contains(id) {
            continue;
        }
        let after = theirs[..index]
            .iter()
            .rev()
            .find_map(|before| out.iter().position(|x| x == before));
        out.insert(after.map_or(0, |at| at + 1), *id);
    }
    out
}

/// When a file was last written and how long it is, to notice changes
/// without reading it.
pub type Stamp = (SystemTime, u64);

pub fn stamp(path: &Path) -> Option<Stamp> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// Copies of the save file that a sync service left beside it after two
/// computers wrote at once, e.g. "levha (1).json",
/// "levha-LAPTOP.json" or "levha (Ada's conflicted copy).json".
pub fn conflict_copies(path: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(own)) = (path.parent(), path.file_name()) else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut copies: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|candidate| {
            let Some(name) = candidate.file_name().and_then(|name| name.to_str()) else {
                return false;
            };
            candidate.is_file()
                && name != own
                && name.to_lowercase().starts_with("levha")
                && name.to_lowercase().ends_with(".json")
                && !is_own_copy(name)
        })
        .collect();
    copies.sort();
    copies
}

/// Files Levha itself names like that: an export the person saved here
/// ("levha-2026-11-26.json", also with " (1)" added) or an unreadable file set
/// aside. They aren't another computer's version of the board.
fn is_own_copy(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("levha-") else {
        return false;
    };
    rest.starts_with("corrupt-")
        || rest
            .get(..10)
            .is_some_and(|date| date.parse::<chrono::NaiveDate>().is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board() -> (Board, u64, u64, u64) {
        let mut board = Board::empty();
        let project = board.add_project("Home");
        let todo = board.projects[&project].column_order[0];
        let doing = board.projects[&project].column_order[1];
        (board, project, todo, doing)
    }

    #[test]
    fn cards_added_on_both_computers_both_stay() {
        let (mut base, project, todo, _) = board();
        crate::model::set_spread_ids(true);
        let first = base.add_card(project, todo, "First", "", 0).unwrap();
        let mut ours = base.clone();
        let mut theirs = base.clone();
        let mine = ours.add_card(project, todo, "Mine", "", 0).unwrap();
        let yours = theirs.add_card(project, todo, "Yours", "", 0).unwrap();
        crate::model::set_spread_ids(false);
        assert_ne!(mine, yours, "ids made on two computers don't clash");

        let merged = merge(&base, &ours, &theirs);
        let cards = &merged.projects[&project].columns[&todo].card_ids;
        assert_eq!(cards.len(), 3);
        assert!(cards.contains(&first) && cards.contains(&mine) && cards.contains(&yours));
    }

    #[test]
    fn fields_added_and_filled_on_both_computers_both_stay() {
        let (mut base, project, todo, _) = board();
        let card = base.add_card(project, todo, "Order", "", 0).unwrap();
        crate::model::set_spread_ids(true);
        let mut ours = base.clone();
        let mut theirs = base.clone();
        let customer = ours
            .add_field(project, "Customer", crate::model::FieldKind::Text, "")
            .unwrap();
        let amount = theirs
            .add_field(project, "Amount", crate::model::FieldKind::Number, "")
            .unwrap();
        crate::model::set_spread_ids(false);
        assert_ne!(customer, amount);
        for (side, field, value) in [(&mut ours, customer, "Acme"), (&mut theirs, amount, "40")] {
            let mut draft = side.card(project, card).unwrap().clone();
            draft.fields.insert(field, value.into());
            assert!(side.save_card(project, &draft));
        }
        let merged = merge(&base, &ours, &theirs);
        let p = &merged.projects[&project];
        assert_eq!(p.fields.len(), 2);
        assert_eq!(p.cards[&card].fields.len(), 2);
    }

    #[test]
    fn a_move_here_and_an_edit_there_both_count() {
        let (mut base, project, todo, doing) = board();
        let card = base.add_card(project, todo, "Paint", "", 0).unwrap();
        let mut ours = base.clone();
        assert!(ours.place_card(project, card, doing, 0));
        let mut theirs = base.clone();
        let mut draft = theirs.card(project, card).unwrap().clone();
        draft.note = "Two coats".into();
        theirs.save_card(project, &draft);

        let merged = merge(&base, &ours, &theirs);
        let p = &merged.projects[&project];
        assert_eq!(p.column_of(card), Some(doing));
        assert_eq!(p.cards[&card].note, "Two coats");
    }

    #[test]
    fn when_both_change_the_same_thing_this_computer_wins() {
        let (mut base, project, todo, _) = board();
        let card = base.add_card(project, todo, "Paint", "", 0).unwrap();
        let mut ours = base.clone();
        let mut theirs = base.clone();
        for (side, title) in [(&mut ours, "Paint blue"), (&mut theirs, "Paint red")] {
            let mut draft = side.card(project, card).unwrap().clone();
            draft.title = title.into();
            side.save_card(project, &draft);
        }
        let merged = merge(&base, &ours, &theirs);
        assert_eq!(merged.projects[&project].cards[&card].title, "Paint blue");
    }

    #[test]
    fn a_card_deleted_there_goes_here_too() {
        let (mut base, project, todo, _) = board();
        let keep = base.add_card(project, todo, "Keep", "", 0).unwrap();
        let gone = base.add_card(project, todo, "Gone", "", 0).unwrap();
        let ours = base.clone();
        let mut theirs = base.clone();
        assert!(theirs.delete_card(project, gone));
        let merged = merge(&base, &ours, &theirs);
        let p = &merged.projects[&project];
        assert!(p.cards.contains_key(&keep));
        assert!(!p.cards.contains_key(&gone));
    }

    #[test]
    fn a_card_added_to_a_list_deleted_here_is_kept() {
        let (mut base, project, _, doing) = board();
        base.add_card(project, doing, "Old", "", 0).unwrap();
        let mut ours = base.clone();
        assert!(ours.delete_column(project, doing));
        let mut theirs = base.clone();
        crate::model::set_spread_ids(true);
        let added = theirs.add_card(project, doing, "New", "", 0).unwrap();
        crate::model::set_spread_ids(false);
        let merged = merge(&base, &ours, &theirs);
        assert!(merged.projects[&project].column_of(added).is_some());
    }

    #[test]
    fn a_card_edited_there_and_deleted_here_is_kept() {
        let (mut base, project, todo, _) = board();
        let card = base.add_card(project, todo, "Paint", "", 0).unwrap();
        let mut ours = base.clone();
        assert!(ours.delete_card(project, card));
        let mut theirs = base.clone();
        let mut draft = theirs.card(project, card).unwrap().clone();
        draft.note = "Two coats".into();
        theirs.save_card(project, &draft);
        let merged = merge(&base, &ours, &theirs);
        assert_eq!(merged.projects[&project].column_of(card), Some(todo));
    }

    #[test]
    fn a_project_changed_there_and_deleted_here_is_kept() {
        let (mut base, project, todo, _) = board();
        base.add_project("Other");
        let mut ours = base.clone();
        assert!(ours.remove_project(project));
        let mut theirs = base.clone();
        theirs.add_card(project, todo, "New", "", 0).unwrap();
        let merged = merge(&base, &ours, &theirs);
        assert!(merged.project_order.contains(&project));
    }

    #[test]
    fn joining_a_folder_keeps_two_unrelated_boards_apart() {
        let (mut ours, p1, c1, _) = board();
        ours.add_card(p1, c1, "Desktop card", "", 100).unwrap();
        let mut theirs = Board::empty();
        let p2 = theirs.add_project("Work");
        let c2 = theirs.projects[&p2].column_order[0];
        theirs.add_card(p2, c2, "Laptop card", "", 200).unwrap();
        assert_eq!(p1, p2, "both boards number from one");
        let merged = join(&ours, &theirs).0;
        let titles: Vec<&str> = merged
            .projects
            .values()
            .flat_map(|p| p.cards.values().map(|card| card.title.as_str()))
            .collect();
        assert!(titles.contains(&"Desktop card") && titles.contains(&"Laptop card"));
        assert_eq!(merged.projects.len(), 2);
        assert_eq!(merged.project_order.len(), 2);
    }

    #[test]
    fn joining_again_after_stopping_doesnt_double_the_board() {
        let (mut old, project, todo, _) = board();
        old.add_card(project, todo, "Shared", "", 50).unwrap();
        let (mut ours, mut theirs) = (old.clone(), old.clone());
        // The same next number on both, for two different cards.
        let mine = ours.add_card(project, todo, "Mine", "", 100).unwrap();
        let yours = theirs.add_card(project, todo, "Yours", "", 200).unwrap();
        assert_eq!(mine, yours);
        let mut draft = ours.card(project, mine).unwrap().clone();
        draft.attachments.push(crate::model::Attachment {
            id: 900,
            name: "photo.jpg".into(),
            file: format!("{mine}/photo.jpg"),
            size: 1,
            added_at: 0,
        });
        ours.projects
            .get_mut(&project)
            .unwrap()
            .cards
            .insert(mine, draft);
        let (merged, moved) = join(&ours, &theirs);
        assert_eq!(merged.projects.len(), 1);
        let cards = &merged.projects[&project].cards;
        assert_eq!(cards.len(), 3);
        let mine_now = cards.values().find(|card| card.title == "Mine").unwrap();
        assert_ne!(mine_now.id, mine);
        assert_eq!(moved.len(), 1);
        assert_eq!(mine_now.attachments[0].file, moved[0].1);
        assert_eq!(moved[0].1, format!("{}/photo.jpg", mine_now.id));
    }

    #[test]
    fn the_open_project_stays_this_computers() {
        let (mut base, first, _, _) = board();
        let second = base.add_project("Work");
        base.active_project_id = Some(first);
        let ours = base.clone();
        let mut theirs = base.clone();
        theirs.active_project_id = Some(second);
        assert_eq!(merge(&base, &ours, &theirs).active_project_id, Some(first));
    }

    #[test]
    fn a_conflicted_copy_only_adds() {
        let (mut ours, project, todo, _) = board();
        let mut copy = ours.clone();
        crate::model::set_spread_ids(true);
        let only_there = copy
            .add_card(project, todo, "From the laptop", "", 0)
            .unwrap();
        crate::model::set_spread_ids(false);
        let only_here = ours
            .add_card(project, todo, "From the desktop", "", 0)
            .unwrap();
        let merged = merge_copy(&ours, &copy);
        let p = &merged.projects[&project];
        assert!(p.cards.contains_key(&only_here) && p.cards.contains_key(&only_there));
    }

    #[test]
    fn new_items_land_after_the_one_they_followed() {
        assert_eq!(
            merge_order(&[1, 2, 3], &[1, 3], &[1, 2, 9, 3]),
            vec![1, 9, 3]
        );
        assert_eq!(merge_order(&[1, 2], &[2, 1], &[7, 1, 2]), vec![7, 2, 1]);
    }

    #[test]
    fn copies_left_by_sync_services_are_found() {
        let dir = std::env::temp_dir().join(format!("levha-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("backups")).unwrap();
        for name in [
            "levha.json",
            "levha (1).json",
            "levha-LAPTOP.json",
            "levha-2026-11-26.json",
            "levha-corrupt-1.json",
            "notes.json",
            "levha.json.tmp",
        ] {
            std::fs::write(dir.join(name), "{}").unwrap();
        }
        let names: Vec<String> = conflict_copies(&dir.join("levha.json"))
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["levha (1).json", "levha-LAPTOP.json"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn labels_added_on_both_computers_both_stay() {
        let (base, project, _, _) = board();
        let (mut ours, mut theirs) = (base.clone(), base.clone());
        crate::model::set_spread_ids(true);
        let mine = ours.add_label(project, "Mine", 1).unwrap();
        let yours = theirs.add_label(project, "Yours", 2).unwrap();
        crate::model::set_spread_ids(false);
        assert_ne!(mine, yours);
        let merged = merge(&base, &ours, &theirs);
        assert_eq!(
            merged.projects[&project].labels.len(),
            base.projects[&project].labels.len() + 2
        );
    }

    #[test]
    fn a_card_moved_to_another_project_keeps_edits_from_the_other_side() {
        let (mut base, project, todo, _) = board();
        let card = base.add_card(project, todo, "First", "", 0).unwrap();
        let other = base.add_project("Other");
        let to = base.projects[&other].column_order[1];
        let (mut ours, mut theirs) = (base.clone(), base.clone());
        ours.move_to_project(project, card, other, to);
        let mut draft = theirs.card(project, card).unwrap().clone();
        draft.title = "Edited there".into();
        theirs.save_card(project, &draft);
        for merged in [merge(&base, &ours, &theirs), merge(&base, &theirs, &ours)] {
            assert!(merged.card(project, card).is_none());
            assert_eq!(merged.card(other, card).unwrap().title, "Edited there");
            assert_eq!(merged.projects[&other].column_of(card), Some(to));
        }
    }

    #[test]
    fn items_added_to_a_list_on_both_computers_both_stay() {
        let (mut base, ..) = board();
        let list = base.add_quick_list("Shopping").unwrap();
        base.add_quick_items(list, "Milk");
        let (mut ours, mut theirs) = (base.clone(), base.clone());
        crate::model::set_spread_ids(true);
        ours.add_quick_items(list, "Bread");
        theirs.add_quick_items(list, "Eggs");
        crate::model::set_spread_ids(false);
        let milk = base.lists[0].items[0].id;
        theirs.tick_quick_item(list, milk);
        let merged = merge(&base, &ours, &theirs);
        assert_eq!(merged.lists[0].items.len(), 3);
        assert_eq!(merged.lists[0].open(), 2);
    }

    #[test]
    fn joining_keeps_cards_whose_numbers_clash_across_projects() {
        let mut ours = Board::empty();
        let home = ours.add_project("Home");
        let list = ours.projects[&home].column_order[0];
        for n in 0..40 {
            ours.add_card(home, list, &format!("Mine {n}"), "", 10)
                .unwrap();
        }
        let mut theirs = Board::empty();
        theirs.add_project("Home");
        let job = theirs.add_project("Job");
        let list = theirs.projects[&job].column_order[0];
        for n in 0..40 {
            theirs
                .add_card(job, list, &format!("Yours {n}"), "", 10)
                .unwrap();
        }
        for (a, b) in [(&ours, &theirs), (&theirs, &ours)] {
            let (joined, _) = join(a, b);
            let cards: usize = joined.projects.values().map(|p| p.cards.len()).sum();
            assert_eq!(cards, 80);
        }
    }

    #[test]
    fn joining_keeps_every_item_of_lists_with_the_same_name() {
        let filled = |text: &str| {
            let mut board = Board::empty();
            let list = board.add_quick_list("Shopping").unwrap();
            board.add_quick_items(list, text);
            board
        };
        let (joined, _) = join(&filled("Milk\nBread"), &filled("Eggs\nTea\nRice"));
        let items: usize = joined.lists.iter().map(|list| list.items.len()).sum();
        assert_eq!(items, 5);
    }

    #[test]
    fn a_card_moved_to_a_new_project_stays_one_card_with_both_changes() {
        let mut base = Board::empty();
        let home = base.add_project("Home");
        let list = base.projects[&home].column_order[0];
        let card = base.add_card(home, list, "Call", "", 0).unwrap();
        let field = base
            .add_field(home, "Customer", crate::model::FieldKind::Text, "")
            .unwrap();

        let mut moved = base.clone();
        let job = moved.add_project("Job");
        let there = moved.projects[&job].column_order[1];
        assert!(moved.move_to_project(home, card, job, there));

        let mut edited = base.clone();
        edited.set_field_value(home, card, field, "Acme");
        let label = edited.add_label(home, "Phone", 3).unwrap();
        edited.toggle_label_on(home, &[card], label);
        edited.rename_card(home, card, "Call back");

        for (a, b) in [(&moved, &edited), (&edited, &moved)] {
            let merged = merge(&base, a, b);
            assert!(!merged.projects[&home].cards.contains_key(&card));
            let project = &merged.projects[&job];
            let found = &project.cards[&card];
            assert_eq!(project.column_of(card), Some(there));
            assert_eq!(found.title, "Call back");
            let field = project
                .fields
                .iter()
                .find(|f| f.name == "Customer")
                .unwrap();
            assert_eq!(found.fields[&field.id], "Acme");
            let label = project.labels.iter().find(|l| l.name == "Phone").unwrap();
            assert_eq!(found.labels, [label.id]);
        }
    }

    #[test]
    fn a_repeating_card_finished_on_both_computers_goes_on_once() {
        let mut base = Board::empty();
        let home = base.add_project("Home");
        let list = base.projects[&home].column_order[0];
        let card = base.add_card(home, list, "Rent", "", 0).unwrap();
        let mut draft = base.projects[&home].cards[&card].clone();
        draft.due = chrono::NaiveDate::from_ymd_opt(2027, 1, 4);
        draft.repeat = Some(crate::model::Repeat::Weekly);
        base.save_card(home, &draft);
        let done = |mut board: Board| {
            let mut draft = board.projects[&home].cards[&card].clone();
            draft.due_done = true;
            board.save_card(home, &draft);
            board
        };
        crate::model::set_spread_ids(true);
        let mut other = base.clone();
        other.add_card(home, list, "Something else", "", 0);
        let (a, b) = (done(base.clone()), done(other));
        crate::model::set_spread_ids(false);
        for (a, b) in [(&a, &b), (&b, &a)] {
            let merged = merge(&base, a, b);
            let rents = merged.projects[&home].cards.values();
            assert_eq!(rents.filter(|card| card.title == "Rent").count(), 2);
        }
    }

    #[test]
    fn one_timer_is_left_running_after_a_sync() {
        let mut base = Board::empty();
        let home = base.add_project("Home");
        let list = base.projects[&home].column_order[0];
        let [one, two] = ["A", "B"].map(|name| base.add_card(home, list, name, "", 0).unwrap());
        let (mut a, mut b) = (base.clone(), base.clone());
        a.start_timer(home, one, 1000);
        b.start_timer(home, two, 1600);
        let merged = merge(&base, &a, &b);
        assert_eq!(merged.running_timer(), Some((home, two)));
        let log = &merged.projects[&home].cards[&one].time_log;
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].seconds, 600);
        // The first computer still has it running; it isn't counted twice.
        let again = merge(&base, &a, &merged);
        assert_eq!(again.projects[&home].cards[&one].time_log.len(), 1);
        assert_eq!(again.running_timer(), Some((home, two)));
    }
}
