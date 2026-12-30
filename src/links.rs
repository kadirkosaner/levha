//! Cards that belong together: one waiting for another, a card that is part
//! of a bigger one, the cards picked for today, and moving a card with all
//! of this to another project. Card ids are unique over the whole board, so
//! links work across projects.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;

use crate::model::{Activity, Board, Card, Label, MAX_FIELDS, MAX_LABELS};

pub const MAX_LINKS: usize = 50;
pub const MAX_MY_DAY: usize = 200;

/// Drops links to cards that are gone, to the card itself and in circles.
pub(crate) fn tidy(board: &mut Board) {
    let ids: BTreeSet<u64> = board
        .projects
        .values()
        .flat_map(|project| project.cards.keys().copied())
        .collect();
    let mut parents: BTreeMap<u64, u64> = BTreeMap::new();
    for card in board
        .projects
        .values_mut()
        .flat_map(|project| project.cards.values_mut())
    {
        let own = card.id;
        let mut seen = BTreeSet::new();
        card.blocked_by
            .retain(|id| *id != own && ids.contains(id) && seen.insert(*id));
        card.blocked_by.truncate(MAX_LINKS);
        card.parent = card
            .parent
            .filter(|parent| ids.contains(parent) && !leads_to(&parents, *parent, own));
        if let Some(parent) = card.parent {
            parents.insert(own, parent);
        }
    }
    let mut seen = BTreeSet::new();
    board
        .my_day
        .retain(|id| ids.contains(id) && seen.insert(*id));
}

/// Whether going up from `from` through its parents reaches `target`.
fn leads_to(parents: &BTreeMap<u64, u64>, from: u64, target: u64) -> bool {
    let mut at = Some(from);
    // As many steps as there are links; a circle would go on for ever.
    for _ in 0..=parents.len() + 1 {
        match at {
            Some(id) if id == target => return true,
            Some(id) => at = parents.get(&id).copied(),
            None => return false,
        }
    }
    true
}

impl Board {
    /// A card anywhere on the board, with its project's id.
    pub fn find_card(&self, id: u64) -> Option<(u64, &Card)> {
        self.projects
            .values()
            .find_map(|project| Some((project.id, project.cards.get(&id)?)))
    }

    /// Whether a card counts as finished for what waits on it.
    fn is_finished(&self, id: u64) -> bool {
        self.find_card(id).is_none_or(|(project, card)| {
            card.due_done || self.projects[&project].archived.contains(&id)
        })
    }

    /// The unfinished cards this one waits for.
    pub fn waiting_for(&self, card: &Card) -> Vec<u64> {
        card.blocked_by
            .iter()
            .copied()
            .filter(|id| !self.is_finished(*id))
            .collect()
    }

    /// Cards that are part of this one, in project and board order.
    pub fn parts_of(&self, id: u64) -> Vec<(u64, u64)> {
        self.projects
            .values()
            .flat_map(|project| {
                project
                    .cards
                    .values()
                    .filter(move |card| card.parent == Some(id))
                    .map(move |card| (project.id, card.id))
            })
            .collect()
    }

    /// Done and total parts, or `None` for a card without any.
    pub fn parts_progress(&self, id: u64) -> Option<(usize, usize)> {
        let parts = self.parts_of(id);
        let done = parts
            .iter()
            .filter(|(_, card)| self.is_finished(*card))
            .count();
        (!parts.is_empty()).then_some((done, parts.len()))
    }

    /// Makes a card wait for another. Two cards can't wait for each other,
    /// also not through others in between.
    pub fn add_blocker(&mut self, project: u64, card: u64, blocker: u64) -> bool {
        if self.find_card(blocker).is_none() || self.waits_on(blocker, card) {
            return false;
        }
        let Some(card) = self.card_mut(project, card) else {
            return false;
        };
        if card.blocked_by.contains(&blocker) || card.blocked_by.len() >= MAX_LINKS {
            return false;
        }
        card.blocked_by.push(blocker);
        true
    }

    /// Whether `from` is `target` or waits for it, directly or not.
    fn waits_on(&self, from: u64, target: u64) -> bool {
        let mut seen = BTreeSet::new();
        let mut open = vec![from];
        while let Some(id) = open.pop() {
            if id == target {
                return true;
            }
            if seen.insert(id)
                && let Some((_, card)) = self.find_card(id)
            {
                open.extend(&card.blocked_by);
            }
        }
        false
    }

    pub fn remove_blocker(&mut self, project: u64, card: u64, blocker: u64) -> bool {
        let Some(card) = self.card_mut(project, card) else {
            return false;
        };
        let before = card.blocked_by.len();
        card.blocked_by.retain(|id| *id != blocker);
        card.blocked_by.len() != before
    }

    /// Makes a card part of another, or of none.
    pub fn set_parent(&mut self, project: u64, card: u64, parent: Option<u64>) -> bool {
        if let Some(parent) = parent {
            let parents: BTreeMap<u64, u64> = self
                .projects
                .values()
                .flat_map(|project| project.cards.values())
                .filter_map(|card| Some((card.id, card.parent?)))
                .collect();
            if self.find_card(parent).is_none() || leads_to(&parents, parent, card) {
                return false;
            }
        }
        match self.card_mut(project, card) {
            Some(card) if card.parent != parent => {
                card.parent = parent;
                true
            }
            _ => false,
        }
    }

    /// A new card right below `card`, as a part of it.
    pub fn add_part(
        &mut self,
        project: u64,
        card: u64,
        title: &str,
        due: Option<NaiveDate>,
    ) -> Option<u64> {
        let home = self.projects.get(&project)?;
        let column = home
            .column_of(card)
            .or_else(|| home.column_order.first().copied())?;
        let place = home.columns[&column]
            .card_ids
            .iter()
            .position(|id| *id == card)
            .map_or(usize::MAX, |at| at + 1);
        let id = self.add_card(project, column, title, "", crate::store::now_unix())?;
        self.place_card(project, id, column, place);
        self.set_due(project, id, due);
        self.set_parent(project, id, Some(card));
        Some(id)
    }

    /// Moves a card to the end of a list in another project. Labels and
    /// fields go along by name; missing ones are added there while they fit.
    pub fn move_to_project(&mut self, from: u64, card_id: u64, to: u64, column: u64) -> bool {
        if from == to {
            return false;
        }
        let fits = |board: &Board| {
            let source = board.projects.get(&from)?;
            let list = &source.columns[&source.column_of(card_id)?].title;
            board.projects.get(&to)?.columns.get(&column)?;
            Some((source.labels.clone(), source.fields.clone(), list.clone()))
        };
        let Some((labels, fields, from_list)) = fits(self) else {
            return false;
        };
        let mut card = self
            .projects
            .get_mut(&from)
            .and_then(|project| project.cards.remove(&card_id))
            .expect("in a list of this project");
        for list in self
            .projects
            .get_mut(&from)
            .expect("checked above")
            .columns
            .values_mut()
        {
            list.card_ids.retain(|id| *id != card_id);
        }
        let old = std::mem::take(&mut card.labels);
        for label in labels.iter().filter(|label| old.contains(&label.id)) {
            let there = self.projects[&to]
                .labels
                .iter()
                .find(|other| same_label(other, label))
                .map(|other| other.id);
            let room = self.projects[&to].labels.len() < MAX_LABELS;
            let id = match there {
                Some(id) => Some(id),
                None if room => self.add_label(to, &label.name, label.color),
                None => None,
            };
            card.labels.extend(id);
        }
        let values = std::mem::take(&mut card.fields);
        for field in &fields {
            let Some(value) = values.get(&field.id) else {
                continue;
            };
            let there = self.projects[&to]
                .fields
                .iter()
                .find(|other| other.name == field.name && other.kind == field.kind)
                .map(|other| other.id);
            let id = match there {
                Some(id) => Some(id),
                None if self.projects[&to].fields.len() < MAX_FIELDS => {
                    self.add_field(to, &field.name, field.kind, &field.options.join(","))
                }
                None => None,
            };
            if let Some(id) = id {
                card.fields.insert(id, value.clone());
            }
        }
        // In the history like any other move, so "days in a list" starts anew.
        card.log(Activity::Moved {
            at: crate::store::now_unix(),
            from: format!("{} · {from_list}", self.projects[&from].name),
            to: self.projects[&to].columns[&column].title.clone(),
            to_id: Some(column),
        });
        let project = self.projects.get_mut(&to).expect("checked above");
        project.cards.insert(card_id, card);
        project
            .columns
            .get_mut(&column)
            .expect("checked above")
            .card_ids
            .push(card_id);
        true
    }

    /// Puts a card on today's list, or takes it off.
    pub fn toggle_my_day(&mut self, card: u64) -> bool {
        if self.my_day.contains(&card) {
            self.my_day.retain(|id| *id != card);
            return true;
        }
        if self.my_day.len() >= MAX_MY_DAY || self.find_card(card).is_none() {
            return false;
        }
        self.my_day.push(card);
        true
    }

    /// Puts a card at `index` on today's list, counted without the card.
    pub fn place_in_my_day(&mut self, card: u64, index: usize) -> bool {
        if self.find_card(card).is_none() {
            return false;
        }
        let before = self.my_day.clone();
        self.my_day.retain(|id| *id != card);
        self.my_day.insert(index.min(self.my_day.len()), card);
        self.my_day != before
    }

    /// On a new day what was finished leaves the list; the rest stays, so
    /// nothing planned is forgotten. Returns whether the board changed.
    pub fn start_my_day(&mut self, today: NaiveDate) -> bool {
        if self.my_day_on.is_some_and(|day| day >= today) {
            return false;
        }
        let left: Vec<u64> = self
            .my_day
            .iter()
            .copied()
            .filter(|id| !self.is_finished(*id))
            .collect();
        self.my_day_on = Some(today);
        // An empty list stays empty: not worth writing the file for.
        let changed = left != self.my_day;
        self.my_day = left;
        changed
    }
}

pub(crate) fn same_label(a: &Label, b: &Label) -> bool {
    a.name == b.name && (!a.name.trim().is_empty() || a.color == b.color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FieldKind, normalize};

    fn board() -> (Board, u64, Vec<u64>) {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let cards = ["A", "B", "C"].map(|name| board.add_card(id, todo, name, "", 0).unwrap());
        (board, id, cards.to_vec())
    }

    #[test]
    fn cards_cannot_wait_in_a_circle() {
        let (mut board, id, c) = board();
        assert!(board.add_blocker(id, c[0], c[1]));
        assert!(board.add_blocker(id, c[1], c[2]));
        assert!(!board.add_blocker(id, c[2], c[0]));
        assert!(!board.add_blocker(id, c[0], c[0]));
        let waiting = |board: &Board| board.waiting_for(board.card(id, c[0]).unwrap());
        assert_eq!(waiting(&board), [c[1]]);
        board.archive_card(id, c[1]);
        assert!(waiting(&board).is_empty());
    }

    #[test]
    fn parts_count_and_circles_are_refused_and_repaired() {
        let (mut board, id, c) = board();
        assert!(board.set_parent(id, c[1], Some(c[0])));
        assert!(board.set_parent(id, c[2], Some(c[1])));
        assert!(!board.set_parent(id, c[0], Some(c[2])));
        assert_eq!(board.parts_progress(c[0]), Some((0, 1)));
        board.card_mut(id, c[0]).unwrap().parent = Some(c[2]);
        let board = normalize(board);
        let left = c
            .iter()
            .filter(|card| board.card(id, **card).unwrap().parent.is_some())
            .count();
        assert_eq!(left, 2);
    }

    #[test]
    fn moving_to_another_project_takes_labels_and_fields_along() {
        let (mut board, id, c) = board();
        let other = board.add_project("Home");
        let to = board.projects[&other].column_order[1];
        let own = board.add_label(id, "Mine", 3).unwrap();
        let field = board.add_field(id, "Cost", FieldKind::Number, "").unwrap();
        let shared = board.projects[&id].labels[0].id;
        let mut draft = board.card(id, c[0]).unwrap().clone();
        draft.labels = vec![shared, own];
        draft.fields.insert(field, "12".into());
        board.save_card(id, &draft);
        board.add_blocker(id, c[0], c[1]);
        assert!(board.move_to_project(id, c[0], other, to));
        assert!(board.card(id, c[0]).is_none());
        let board = normalize(board);
        let project = &board.projects[&other];
        let card = &project.cards[&c[0]];
        assert_eq!(project.columns[&to].card_ids, [c[0]]);
        assert_eq!(card.labels.len(), 2);
        assert!(
            card.labels
                .iter()
                .all(|id| project.labels.iter().any(|l| l.id == *id))
        );
        assert_eq!(card.fields.values().next().unwrap(), "12");
        assert_eq!(card.blocked_by, [c[1]]);
    }

    #[test]
    fn my_day_keeps_what_is_not_finished() {
        let (mut board, id, c) = board();
        let day = NaiveDate::from_ymd_opt(2027, 1, 4).unwrap();
        board.toggle_my_day(c[0]);
        board.toggle_my_day(c[1]);
        assert!(board.place_in_my_day(c[1], 0));
        assert!(!board.start_my_day(day));
        board.card_mut(id, c[1]).unwrap().due_done = true;
        assert!(!board.start_my_day(day));
        assert!(board.start_my_day(day.succ_opt().unwrap()));
        assert_eq!(board.my_day, [c[0]]);
    }
}
