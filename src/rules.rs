//! Things a project does by itself: "when a card enters Done, mark it done".
//! A rule is one cause and one effect. Rules look at what changed since the
//! last save, whichever way it was done, and their own effects don't set off
//! other rules, so they can't chase each other in circles.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::model::{Activity, Board, Card, Project, date_of};

pub const MAX_RULES: usize = 30;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rule {
    pub id: u64,
    pub when: Cause,
    pub then: Effect,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum Cause {
    /// Moved or added to the list.
    EntersList {
        list: u64,
    },
    GetsLabel {
        label: u64,
    },
    Completed,
    /// Checked once a day.
    DaysInList {
        list: u64,
        days: u16,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Effect {
    MarkDone,
    MoveToList {
        list: u64,
    },
    MoveToTop,
    AddLabel {
        label: u64,
    },
    RemoveLabel {
        label: u64,
    },
    /// Due this many days from now.
    SetDue {
        days: u16,
    },
    Archive,
}

impl Rule {
    /// Whether the lists and labels it speaks of still exist.
    pub fn is_whole(&self, project: &Project) -> bool {
        let list = |id: &u64| project.columns.contains_key(id);
        let label = |id: &u64| project.labels.iter().any(|label| label.id == *id);
        let when = match &self.when {
            Cause::EntersList { list: id } | Cause::DaysInList { list: id, .. } => list(id),
            Cause::GetsLabel { label: id } => label(id),
            Cause::Completed => true,
        };
        let then = match &self.then {
            Effect::MoveToList { list: id } => list(id),
            Effect::AddLabel { label: id } | Effect::RemoveLabel { label: id } => label(id),
            _ => true,
        };
        when && then
    }
}

/// The day a card came into the list it is in.
fn in_list_since(card: &Card) -> NaiveDate {
    let moved = card
        .activity
        .iter()
        .rev()
        .find_map(|activity| match activity {
            Activity::Moved { at, .. } | Activity::Restored { at, .. } => Some(*at),
            _ => None,
        });
    date_of(moved.unwrap_or(card.created_at))
}

/// Whether a new card is what a repeating one turned into when it was done.
fn is_next_of_repeat(card: &Card, project: &Project, old: &Project) -> bool {
    card.repeat.is_some()
        && project.cards.values().any(|other| {
            other.due_done
                && other.repeat.is_none()
                && other.title == card.title
                && old
                    .cards
                    .get(&other.id)
                    .is_some_and(|other| other.repeat.is_some())
        })
}

impl Board {
    pub fn add_rule(&mut self, project: u64, when: Cause, then: Effect) -> Option<u64> {
        let id = self.alloc();
        let project = self.projects.get_mut(&project)?;
        let rule = Rule { id, when, then };
        let known = project
            .rules
            .iter()
            .any(|other| other.when == when && other.then == then);
        if known || project.rules.len() >= MAX_RULES || !rule.is_whole(project) {
            return None;
        }
        project.rules.push(rule);
        Some(id)
    }

    pub fn remove_rule(&mut self, project: u64, rule: u64) -> bool {
        let Some(project) = self.projects.get_mut(&project) else {
            return false;
        };
        let before = project.rules.len();
        project.rules.retain(|other| other.id != rule);
        project.rules.len() != before
    }

    /// Runs the rules for what changed since `before`. Returns how many
    /// cards they changed.
    pub fn run_rules(&mut self, before: &Board, today: NaiveDate) -> usize {
        let mut work: Vec<(u64, u64, Effect)> = Vec::new();
        for project in self.projects.values().filter(|p| !p.rules.is_empty()) {
            // A project that is new here, from an import or a backup, is
            // taken as it comes.
            let Some(old) = before.projects.get(&project.id) else {
                continue;
            };
            for column in project.columns.values() {
                for id in &column.card_ids {
                    let card = &project.cards[id];
                    let was = old.cards.get(id);
                    if was == Some(card) && old.column_of(*id) == Some(column.id) {
                        continue;
                    }
                    // The next one of a repeating card is just there, it
                    // wasn't put there.
                    if was.is_none() && is_next_of_repeat(card, project, old) {
                        continue;
                    }
                    for rule in &project.rules {
                        let set_off = match rule.when {
                            Cause::EntersList { list } => {
                                list == column.id && old.column_of(*id) != Some(list)
                            }
                            Cause::GetsLabel { label } => {
                                card.labels.contains(&label)
                                    && was.is_none_or(|was| !was.labels.contains(&label))
                            }
                            Cause::Completed => {
                                card.due_done && was.is_some_and(|was| !was.due_done)
                            }
                            Cause::DaysInList { .. } => false,
                        };
                        if set_off {
                            work.push((project.id, *id, rule.then));
                        }
                    }
                }
            }
        }
        self.carry_out(work, Some(before), today)
    }

    /// Runs the rules that wait a number of days, once a day: for the cards
    /// whose day came since the last time, so nothing is done to a card twice
    /// or again after it was undone. Returns whether anything changed.
    pub fn run_daily_rules(&mut self, today: NaiveDate) -> bool {
        let mut work = Vec::new();
        let mut noted = false;
        for project in self.projects.values_mut() {
            let counts = |rule: &Rule| matches!(rule.when, Cause::DaysInList { .. });
            let on = project.rules.iter().any(counts).then_some(today);
            // A clock set back must not make the days in between count twice.
            if project.rules_on == on || (on.is_some() && project.rules_on > on) {
                continue;
            }
            let last = project.rules_on.or(today.pred_opt()).unwrap_or(today);
            project.rules_on = on;
            noted = true;
            for rule in &project.rules {
                let Cause::DaysInList { list, days } = rule.when else {
                    continue;
                };
                let Some(column) = project.columns.get(&list) else {
                    continue;
                };
                for id in &column.card_ids {
                    let day = in_list_since(&project.cards[id])
                        .checked_add_days(chrono::Days::new(days.into()));
                    if day.is_some_and(|day| day > last && day <= today) {
                        work.push((project.id, *id, rule.then));
                    }
                }
            }
        }
        self.carry_out(work, None, today) > 0 || noted
    }

    /// After going back to an older board: the days in between are past.
    pub fn rules_ran(&mut self, today: NaiveDate) {
        for project in self.projects.values_mut() {
            project.rules_on = project.rules_on.map(|day| day.max(today));
        }
    }

    fn carry_out(
        &mut self,
        work: Vec<(u64, u64, Effect)>,
        before: Option<&Board>,
        today: NaiveDate,
    ) -> usize {
        let mut changed = BTreeSet::new();
        for (project, card, effect) in work {
            let next = self.next_id;
            if !self.carry_out_one(project, card, effect, today) {
                continue;
            }
            changed.insert(card);
            // Finished by being moved to Done: the next one of a repeating
            // card waits in the list this one came from.
            let came_from = before
                .and_then(|board| board.projects.get(&project))
                .and_then(|project| project.column_of(card));
            // The number given out last, if any was, is the next card's.
            let next = (self.next_id != next).then(|| self.next_id - 1);
            if effect == Effect::MarkDone
                && let Some(next) = next.filter(|id| self.card(project, *id).is_some())
                && let Some(list) = came_from
                && self.projects[&project].column_of(next) != Some(list)
            {
                self.place_card(project, next, list, usize::MAX);
            }
        }
        changed.len()
    }

    fn carry_out_one(
        &mut self,
        project: u64,
        card_id: u64,
        effect: Effect,
        today: NaiveDate,
    ) -> bool {
        // An earlier rule may have archived it.
        let Some(column) = self
            .projects
            .get(&project)
            .and_then(|project| project.column_of(card_id))
        else {
            return false;
        };
        let has = |board: &Board, label: u64| {
            board
                .card(project, card_id)
                .is_some_and(|card| card.labels.contains(&label))
        };
        match effect {
            // Through `save_card`, so a repeating card opens its next one.
            Effect::MarkDone => {
                let Some(mut draft) = self.card(project, card_id).cloned() else {
                    return false;
                };
                draft.due_done = true;
                self.save_card(project, &draft)
            }
            Effect::MoveToList { list } => {
                list != column && self.place_card(project, card_id, list, usize::MAX)
            }
            Effect::MoveToTop => self.place_card(project, card_id, column, 0),
            Effect::AddLabel { label } => {
                !has(self, label) && self.toggle_label_on(project, &[card_id], label)
            }
            Effect::RemoveLabel { label } => {
                has(self, label) && self.toggle_label_on(project, &[card_id], label)
            }
            Effect::SetDue { days } => self.set_due(
                project,
                card_id,
                today.checked_add_days(chrono::Days::new(days.into())),
            ),
            Effect::Archive => self.archive_card(project, card_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 1, d).unwrap()
    }

    fn board() -> (Board, u64, Vec<u64>, Vec<u64>) {
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let lists = board.projects[&id].column_order.clone();
        let cards = ["A", "B"].map(|name| board.add_card(id, lists[0], name, "", 0).unwrap());
        (board, id, lists, cards.to_vec())
    }

    #[test]
    fn entering_a_list_marks_done_without_a_date() {
        let (mut board, id, lists, cards) = board();
        let done = Cause::EntersList { list: lists[2] };
        assert!(board.add_rule(id, done, Effect::MarkDone).is_some());
        assert!(board.add_rule(id, done, Effect::MarkDone).is_none());
        let before = board.clone();
        board.place_card(id, cards[0], lists[2], 0);
        assert_eq!(board.run_rules(&before, day(4)), 1);
        assert!(board.card(id, cards[0]).unwrap().due_done);
        // Nothing new happened: nothing runs.
        let before = board.clone();
        assert_eq!(board.run_rules(&before, day(4)), 0);
    }

    #[test]
    fn rules_do_not_set_each_other_off() {
        let (mut board, id, lists, cards) = board();
        for (from, to) in [(lists[1], lists[2]), (lists[2], lists[1])] {
            board.add_rule(
                id,
                Cause::EntersList { list: from },
                Effect::MoveToList { list: to },
            );
        }
        let before = board.clone();
        board.place_card(id, cards[0], lists[1], 0);
        board.run_rules(&before, day(4));
        assert_eq!(board.projects[&id].column_of(cards[0]), Some(lists[2]));
    }

    #[test]
    fn a_label_moves_a_card_to_the_top_and_gone_lists_drop_rules() {
        let (mut board, id, lists, cards) = board();
        let urgent = board.projects[&id].labels[3].id;
        board.add_rule(id, Cause::GetsLabel { label: urgent }, Effect::MoveToTop);
        board.add_rule(id, Cause::Completed, Effect::MoveToList { list: lists[1] });
        let before = board.clone();
        board.toggle_label_on(id, &[cards[1]], urgent);
        board.run_rules(&before, day(4));
        assert_eq!(
            board.projects[&id].columns[&lists[0]].card_ids,
            [cards[1], cards[0]]
        );
        board.delete_column(id, lists[1]);
        assert_eq!(crate::model::normalize(board).projects[&id].rules.len(), 1);
    }

    #[test]
    fn old_cards_in_a_list_are_archived() {
        let (mut board, id, lists, cards) = board();
        let rule = Cause::DaysInList {
            list: lists[2],
            days: 7,
        };
        board.add_rule(id, rule, Effect::Archive);
        board.place_card(id, cards[0], lists[2], 0);
        let today = date_of(chrono::Local::now().timestamp());
        board.run_daily_rules(today + chrono::Duration::days(3));
        assert!(board.projects[&id].archived.is_empty());
        // Levha was closed on the seventh day.
        assert!(board.run_daily_rules(today + chrono::Duration::days(9)));
        assert_eq!(board.projects[&id].archived, [cards[0]]);
    }

    #[test]
    fn a_rule_that_counts_days_runs_once_for_a_card() {
        let (mut board, id, lists, cards) = board();
        let rule = Cause::DaysInList {
            list: lists[2],
            days: 2,
        };
        board.add_rule(id, rule, Effect::SetDue { days: 3 });
        board.place_card(id, cards[0], lists[2], 0);
        let today = date_of(chrono::Local::now().timestamp());
        let after = |days| today + chrono::Duration::days(days);
        board.run_daily_rules(after(1));
        for days in [2, 2, 3, 6] {
            board.run_daily_rules(after(days));
            assert_eq!(board.card(id, cards[0]).unwrap().due, Some(after(5)));
        }
    }

    #[test]
    fn a_repeating_card_moved_to_done_goes_on_where_it_came_from() {
        let (mut board, id, lists, cards) = board();
        board.add_rule(id, Cause::EntersList { list: lists[2] }, Effect::MarkDone);
        let mut draft = board.card(id, cards[0]).unwrap().clone();
        draft.due = Some(day(4));
        draft.repeat = Some(crate::model::Repeat::Weekly);
        board.save_card(id, &draft);
        let before = board.clone();
        board.place_card(id, cards[0], lists[2], 0);
        assert_eq!(board.run_rules(&before, day(4)), 1);
        assert_eq!(board.projects[&id].columns[&lists[2]].card_ids, [cards[0]]);
        assert_eq!(board.projects[&id].columns[&lists[0]].card_ids.len(), 2);
        // Ticked in Done by hand, the next one isn't done as well.
        let mut board = before;
        board.projects.get_mut(&id).unwrap().rules.clear();
        board.place_card(id, cards[0], lists[2], 0);
        board.add_rule(id, Cause::EntersList { list: lists[2] }, Effect::MarkDone);
        let before = board.clone();
        let mut draft = board.card(id, cards[0]).unwrap().clone();
        draft.due_done = true;
        board.save_card(id, &draft);
        assert_eq!(board.run_rules(&before, day(4)), 0);
    }
}
