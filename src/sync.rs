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

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Map, Value};

use crate::model::{Board, normalize};

/// Three-way merge of the board: `base` is the version both sides started
/// from, `ours` this computer's, `theirs` the one that just arrived.
pub fn merge(base: &Board, ours: &Board, theirs: &Board) -> Board {
    merge_values(&to_value(base), ours, theirs)
}

/// Merges a conflicted copy into this computer's board, adding what it has
/// and this one doesn't.
pub fn merge_copy(ours: &Board, copy: &Board) -> Board {
    merge_values(&Value::Null, ours, copy)
}

fn merge_values(base: &Value, ours: &Board, theirs: &Board) -> Board {
    let merged = merge_value(base, &to_value(ours), &to_value(theirs));
    let Ok(mut board) = serde_json::from_value::<Board>(merged) else {
        return ours.clone();
    };
    // Which project is open is this computer's business.
    board.active_project_id = ours
        .active_project_id
        .filter(|id| board.projects.contains_key(id))
        .or_else(|| board.project_order.first().copied());
    board.next_id = board.next_id.max(ours.next_id).max(theirs.next_id);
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
        })
        .collect();
    copies.sort();
    copies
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
}
