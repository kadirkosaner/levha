use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const DEFAULT_COLUMNS: [&str; 3] = ["Yapılacak", "Sürüyor", "Bitti"];
pub const MAX_COLUMNS: usize = 16;
const MAX_TITLE: usize = 80;
const MAX_NOTE: usize = 2000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Card {
    pub id: u64,
    pub title: String,
    pub note: String,
    pub created_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Column {
    pub id: u64,
    pub title: String,
    pub card_ids: Vec<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub column_order: Vec<u64>,
    pub columns: BTreeMap<u64, Column>,
    pub cards: BTreeMap<u64, Card>,
    pub sample: bool,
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
        let id = board.add_project("Ev işleri");
        if let Some(project) = board.projects.get_mut(&id) {
            project.sample = true;
        }
        let columns = board.projects[&id].column_order.clone();
        let specs = [
            (
                columns[0],
                "Market listesini çıkar",
                "Süt, yumurta, ekmek ve domates.",
                2,
            ),
            (columns[0], "Perde boyunu ölç", "Salon penceresi.", 1),
            (columns[1], "Dolap kapağını sık", "Sol menteşe gevşek.", 0),
            (columns[2], "Antre ampulünü değiştir", "", 5),
        ];
        for (column_id, title, note, age) in specs {
            board.add_card(id, column_id, title, note, now - age * 86_400);
        }
        board
    }

    pub fn add_project(&mut self, name: &str) -> u64 {
        let id = self.alloc();
        let mut column_order = Vec::new();
        let mut columns = BTreeMap::new();
        for title in DEFAULT_COLUMNS {
            let column_id = self.alloc();
            column_order.push(column_id);
            columns.insert(
                column_id,
                Column {
                    id: column_id,
                    title: title.to_owned(),
                    card_ids: Vec::new(),
                },
            );
        }
        self.projects.insert(
            id,
            Project {
                id,
                name: clean_title(name, "Adsız proje"),
                column_order,
                columns,
                cards: BTreeMap::new(),
                sample: false,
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
        project.columns.insert(
            id,
            Column {
                id,
                title,
                card_ids: Vec::new(),
            },
        );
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
        project.cards.insert(
            id,
            Card {
                id,
                title,
                note,
                created_at,
            },
        );
        project.columns.get_mut(&column_id)?.card_ids.push(id);
        Some(id)
    }

    pub fn update_card(&mut self, project_id: u64, card_id: u64, title: &str, note: &str) -> bool {
        let title = title.trim();
        if title.is_empty() {
            return false;
        }
        let Some(card) = self
            .projects
            .get_mut(&project_id)
            .and_then(|project| project.cards.get_mut(&card_id))
        else {
            return false;
        };
        let title = trim_chars(title, MAX_TITLE);
        let note = trim_chars(note.trim(), MAX_NOTE);
        if card.title == title && card.note == note {
            return false;
        }
        card.title = title;
        card.note = note;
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
        true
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
        project.cards.retain(|id, card| {
            max_id = max_id.max(*id);
            card.id = *id;
            used.contains(id)
        });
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

pub fn format_date(unix: i64) -> String {
    const MONTHS: [&str; 12] = [
        "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara",
    ];
    let (year, month, day) = civil_date(unix);
    let _ = year;
    format!(
        "{day} {}",
        MONTHS[(month.saturating_sub(1) as usize).min(11)]
    )
}

fn civil_date(unix: i64) -> (i32, u32, u32) {
    let z = unix.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    (year as i32, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_project_starts_with_three_columns() {
        let mut board = Board::empty();
        let id = board.add_project("Mutfak");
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
        let id = board.add_project("Okul");
        assert!(board.insert_column(id, 1, "Beklemede").is_some());
        let project = &board.projects[&id];
        let titles: Vec<_> = project
            .column_order
            .iter()
            .map(|column_id| project.columns[column_id].title.as_str())
            .collect();
        assert_eq!(titles, ["Yapılacak", "Beklemede", "Sürüyor", "Bitti"]);
    }

    #[test]
    fn cards_move_across_columns_and_reorder() {
        let mut board = Board::empty();
        let id = board.add_project("İş");
        let todo = board.projects[&id].column_order[0];
        let doing = board.projects[&id].column_order[1];
        let first = board.add_card(id, todo, "Bir", "", 0).unwrap();
        let second = board.add_card(id, todo, "İki", "", 0).unwrap();
        assert!(board.relocate(id, first, doing, None));
        assert_eq!(board.projects[&id].columns[&todo].card_ids, vec![second]);
        assert_eq!(board.projects[&id].columns[&doing].card_ids, vec![first]);
        let third = board.add_card(id, todo, "Üç", "", 0).unwrap();
        assert!(board.relocate(id, third, todo, Some(second)));
        assert_eq!(
            board.projects[&id].columns[&todo].card_ids,
            vec![third, second]
        );
    }

    #[test]
    fn a_card_dropped_on_the_next_card_moves_down_one_place() {
        let mut board = Board::empty();
        let id = board.add_project("İş");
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
        let id = board.add_project("İş");
        let columns = board.projects[&id].column_order.clone();
        let card = board.add_card(id, columns[0], "Bir", "", 0).unwrap();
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
    fn the_last_column_cannot_be_deleted() {
        let mut board = Board::empty();
        let id = board.add_project("İş");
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
        let id = board.add_project("İş");
        for index in 0..20 {
            board.insert_column(id, 1, &format!("Ara {index}"));
        }
        assert_eq!(board.projects[&id].column_order.len(), MAX_COLUMNS);
    }

    #[test]
    fn removing_the_open_project_selects_a_neighbor() {
        let mut board = Board::empty();
        let first = board.add_project("Bir");
        let second = board.add_project("İki");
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
        assert_eq!(format_date(1_795_132_800), "20 Kas");
    }
}
