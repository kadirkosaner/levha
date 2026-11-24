//! Search and filter for the open board. Cards that don't match are dimmed,
//! not hidden, so the layout stays put.

use chrono::NaiveDate;

use crate::model::{Card, DueState};

#[derive(Default)]
pub struct Filter {
    pub text: String,
    pub labels: Vec<u64>,
    pub due: Option<DueState>,
}

/// Lower case for matching, with the dotted and dotless i treated as one
/// letter: I, ı, İ and i all become i. Card text can be in any language, so
/// "Idea" has to match "idea" and "IŞIK" has to match "ışık". Plain
/// `str::to_lowercase` would also turn İ into "i̇" (i plus a combining dot).
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(|c| match c {
            'İ' | 'I' | 'ı' => vec!['i'],
            _ => c.to_lowercase().collect(),
        })
        .collect()
}

impl Filter {
    pub fn is_active(&self) -> bool {
        !self.text.trim().is_empty() || !self.labels.is_empty() || self.due.is_some()
    }

    /// How many filter choices (not counting the search text) are on.
    pub fn choice_count(&self) -> usize {
        self.labels.len() + usize::from(self.due.is_some())
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn matches(&self, card: &Card, today: NaiveDate) -> bool {
        let needle = fold(self.text.trim());
        let text_ok = needle.is_empty()
            || fold(&card.title).contains(&needle)
            || fold(&card.note).contains(&needle)
            || card
                .checklist
                .iter()
                .any(|item| fold(&item.text).contains(&needle))
            || card
                .comments
                .iter()
                .any(|comment| fold(&comment.text).contains(&needle))
            || card
                .attachments
                .iter()
                .any(|attachment| fold(&attachment.name).contains(&needle));
        let label_ok =
            self.labels.is_empty() || self.labels.iter().any(|id| card.labels.contains(id));
        let due_ok = self
            .due
            .is_none_or(|want| card.due_state(today) == Some(want));
        text_ok && label_ok && due_ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Board;

    fn card(title: &str) -> Card {
        let mut board = Board::empty();
        let id = board.add_project("Test");
        let column = board.projects[&id].column_order[0];
        let card_id = board.add_card(id, column, title, "", 0).unwrap();
        board.projects[&id].cards[&card_id].clone()
    }

    #[test]
    fn dotted_and_dotless_i_match_in_every_language() {
        assert_eq!(fold("İŞ IŞIK Idea"), "iş işik idea");
        let today = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let search = |text: &str| Filter {
            text: text.to_owned(),
            ..Filter::default()
        };
        assert!(search("iş").matches(&card("İş planı"), today));
        assert!(search("ışık").matches(&card("IŞIK AL"), today));
        assert!(search("idea").matches(&card("Idea board"), today));
        assert!(!search("iş").matches(&card("Ev planı"), today));
    }

    #[test]
    fn comments_and_attachment_names_are_searched() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let mut board = Board::empty();
        let id = board.add_project("Test");
        let column = board.projects[&id].column_order[0];
        let card_id = board.add_card(id, column, "Tap", "", 0).unwrap();
        board.add_comment(id, card_id, "The plumber comes Tuesday");
        board.add_attachment(id, card_id, "invoice.pdf", "1/invoice.pdf", 1);
        let card = board.card(id, card_id).unwrap();
        for text in ["plumber", "invoice"] {
            let filter = Filter {
                text: text.to_owned(),
                ..Filter::default()
            };
            assert!(filter.matches(card, today), "{text}");
        }
    }

    #[test]
    fn label_and_due_filters_combine() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let mut late = card("Fatura");
        late.labels = vec![4];
        late.due = today.pred_opt();
        let filter = Filter {
            labels: vec![4],
            due: Some(DueState::Overdue),
            ..Filter::default()
        };
        assert!(filter.matches(&late, today));
        late.due_done = true;
        assert!(!filter.matches(&late, today));
        assert_eq!(filter.choice_count(), 2);
    }
}
