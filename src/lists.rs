//! Short lists of things to tick off, such as shopping. They stand beside the
//! projects and have no cards, dates or columns: a line, a box, done.

use serde::{Deserialize, Serialize};

use crate::model::{Board, clean_title, trim_chars};

pub const MAX_LISTS: usize = 50;
pub const MAX_ITEMS: usize = 500;
pub const MAX_ITEM_TEXT: usize = 200;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuickList {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub items: Vec<QuickItem>,
}

/// Items have ids, so ones added on two computers both stay after a sync.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuickItem {
    pub id: u64,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

impl QuickList {
    /// How many are still to do.
    pub fn open(&self) -> usize {
        self.items.iter().filter(|item| !item.done).count()
    }
}

/// Cleans lists read from a file and returns the highest id in them.
pub(crate) fn tidy(lists: &mut Vec<QuickList>) -> u64 {
    let mut seen = std::collections::BTreeSet::new();
    lists.retain(|list| seen.insert(list.id));
    for list in lists.iter_mut() {
        list.name = clean_title(&list.name, "?");
        let mut items = std::collections::BTreeSet::new();
        list.items
            .retain(|item| !item.text.trim().is_empty() && items.insert(item.id));
        seen.extend(items);
    }
    seen.last().copied().unwrap_or(0)
}

impl Board {
    pub fn quick_list(&self, id: u64) -> Option<&QuickList> {
        self.lists.iter().find(|list| list.id == id)
    }

    fn quick_list_mut(&mut self, id: u64) -> Option<&mut QuickList> {
        self.lists.iter_mut().find(|list| list.id == id)
    }

    pub fn add_quick_list(&mut self, name: &str) -> Option<u64> {
        let name = clean_title(name, "");
        if name.is_empty() || self.lists.len() >= MAX_LISTS {
            return None;
        }
        let id = self.alloc();
        self.lists.push(QuickList {
            id,
            name,
            items: Vec::new(),
        });
        Some(id)
    }

    pub fn rename_quick_list(&mut self, id: u64, name: &str) -> bool {
        let name = clean_title(name, "");
        match self.quick_list_mut(id) {
            Some(list) if !name.is_empty() && list.name != name => {
                list.name = name;
                true
            }
            _ => false,
        }
    }

    pub fn remove_quick_list(&mut self, id: u64) -> bool {
        let before = self.lists.len();
        self.lists.retain(|list| list.id != id);
        self.lists.len() != before
    }

    /// Adds each line as an item, after the ones still to do. Something that
    /// was ticked off before comes back instead of being listed twice.
    /// Returns how many lines went in.
    pub fn add_quick_items(&mut self, list: u64, text: &str) -> usize {
        let mut added = 0;
        for line in text.lines() {
            let line = trim_chars(line.trim(), MAX_ITEM_TEXT);
            if line.is_empty() {
                continue;
            }
            let id = self.alloc();
            let Some(list) = self.quick_list_mut(list) else {
                return added;
            };
            let same = crate::filter::fold(&line);
            let ticked = list
                .items
                .iter()
                .position(|item| item.done && crate::filter::fold(&item.text) == same);
            let mut item = match ticked {
                Some(index) => list.items.remove(index),
                None if list.items.len() >= MAX_ITEMS => return added,
                None => QuickItem {
                    id,
                    text: line,
                    done: false,
                },
            };
            item.done = false;
            let at = list
                .items
                .iter()
                .rposition(|item| !item.done)
                .map_or(0, |index| index + 1);
            list.items.insert(at, item);
            added += 1;
        }
        added
    }

    pub fn tick_quick_item(&mut self, list: u64, item: u64) -> bool {
        let Some(item) = self
            .quick_list_mut(list)
            .and_then(|list| list.items.iter_mut().find(|other| other.id == item))
        else {
            return false;
        };
        item.done = !item.done;
        true
    }

    /// Changes an item's text; an emptied one goes away.
    pub fn edit_quick_item(&mut self, list: u64, item: u64, text: &str) -> bool {
        let text = trim_chars(text.trim(), MAX_ITEM_TEXT);
        if text.is_empty() {
            return self.remove_quick_item(list, item);
        }
        let Some(item) = self
            .quick_list_mut(list)
            .and_then(|list| list.items.iter_mut().find(|other| other.id == item))
        else {
            return false;
        };
        if item.text == text {
            return false;
        }
        item.text = text;
        true
    }

    pub fn remove_quick_item(&mut self, list: u64, item: u64) -> bool {
        let Some(list) = self.quick_list_mut(list) else {
            return false;
        };
        let before = list.items.len();
        list.items.retain(|other| other.id != item);
        list.items.len() != before
    }

    /// Puts an item in front of `before`, or last among those still to do.
    pub fn place_quick_item(&mut self, list: u64, item: u64, before: Option<u64>) -> bool {
        let Some(list) = self.quick_list_mut(list) else {
            return false;
        };
        let Some(from) = list.items.iter().position(|other| other.id == item) else {
            return false;
        };
        if before == Some(item) {
            return false;
        }
        let moved = list.items.remove(from);
        let at = before
            .and_then(|before| list.items.iter().position(|other| other.id == before))
            .unwrap_or_else(|| {
                list.items
                    .iter()
                    .rposition(|other| !other.done)
                    .map_or(0, |index| index + 1)
            });
        list.items.insert(at, moved);
        at != from
    }

    /// Takes the ticked items away. Returns how many went.
    pub fn clear_ticked(&mut self, list: u64) -> usize {
        let Some(list) = self.quick_list_mut(list) else {
            return 0;
        };
        let before = list.items.len();
        list.items.retain(|item| !item.done);
        before - list.items.len()
    }

    /// Opens every item again, for a list used each week.
    pub fn untick_all(&mut self, list: u64) -> bool {
        let Some(list) = self.quick_list_mut(list) else {
            return false;
        };
        let any = list.items.iter().any(|item| item.done);
        for item in &mut list.items {
            item.done = false;
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(board: &Board, list: u64) -> Vec<(&str, bool)> {
        let list = board.quick_list(list).unwrap();
        list.items
            .iter()
            .map(|item| (item.text.as_str(), item.done))
            .collect()
    }

    #[test]
    fn a_ticked_item_typed_again_comes_back_once() {
        let mut board = Board::empty();
        let list = board.add_quick_list(" Shopping ").unwrap();
        assert_eq!(board.add_quick_items(list, "Milk\n\n bread \nEggs"), 3);
        let milk = board.quick_list(list).unwrap().items[0].id;
        assert!(board.tick_quick_item(list, milk));
        assert_eq!(board.quick_list(list).unwrap().open(), 2);
        board.add_quick_items(list, "MILK");
        assert_eq!(
            texts(&board, list),
            [("bread", false), ("Eggs", false), ("Milk", false)]
        );
    }

    #[test]
    fn clearing_unticking_and_moving_items() {
        let mut board = Board::empty();
        let list = board.add_quick_list("Shopping").unwrap();
        board.add_quick_items(list, "A\nB\nC");
        let ids: Vec<u64> = board.lists[0].items.iter().map(|item| item.id).collect();
        assert!(board.place_quick_item(list, ids[2], Some(ids[0])));
        assert!(!board.place_quick_item(list, ids[2], Some(ids[0])));
        board.tick_quick_item(list, ids[0]);
        assert_eq!(
            texts(&board, list),
            [("C", false), ("A", true), ("B", false)]
        );
        assert!(board.untick_all(list));
        board.tick_quick_item(list, ids[1]);
        assert_eq!(board.clear_ticked(list), 1);
        assert!(board.edit_quick_item(list, ids[0], "  "));
        assert_eq!(texts(&board, list), [("C", false)]);
    }
}
