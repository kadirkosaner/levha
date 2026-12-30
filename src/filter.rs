//! Search and filter for the open project. Only matching cards are shown.

use chrono::NaiveDate;

use crate::model::{Card, DueState, Label};

#[derive(Default)]
pub struct Filter {
    pub text: String,
    pub labels: Vec<u64>,
    pub due: Option<DueState>,
    /// Only cards without a due date; takes the place of `due`.
    pub undated: bool,
    /// Only cards without a label; takes the place of `labels`.
    pub unlabelled: bool,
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

/// What a card is checked against besides itself: its project's labels and
/// the name of the list it is in.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    pub labels: &'a [Label],
    pub list: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Term {
    Text(String),
    Label(String),
    List(String),
    Date(DateWord),
    NoDate,
    NoLabel,
    HasAttachment,
    HasComment,
    NoAttachment,
    NoComment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DateWord {
    Overdue,
    Today,
    Tomorrow,
    /// Today and the six days after it.
    Week,
    Done,
    /// Today or tomorrow, like the filter's choice.
    Soon,
}

/// The search box text split into terms; every term has to match. A term
/// starting with "-" has to not match. Keys work in English and Turkish.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    terms: Vec<(bool, Term)>,
}

/// Splits on spaces, keeping "quoted words" together.
fn tokens(text: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let mut out = Vec::new();
    let mut start = None;
    let mut quoted = false;
    let mut current = String::new();
    for (index, c) in text.char_indices() {
        if c == '"' {
            quoted = !quoted;
            start.get_or_insert(index);
            continue;
        }
        if c.is_whitespace() && !quoted {
            if let Some(from) = start.take() {
                out.push((from..index, std::mem::take(&mut current)));
            }
            continue;
        }
        start.get_or_insert(index);
        current.push(c);
    }
    if let Some(from) = start {
        out.push((from..text.len(), current));
    }
    out
}

fn date_word(value: &str) -> Option<DateWord> {
    Some(match value {
        "overdue" | "late" | "gecikti" | "geciken" | "gecikmiş" | "gecikmis" => DateWord::Overdue,
        "today" | "bugün" | "bugun" => DateWord::Today,
        "tomorrow" | "yarın" | "yarin" => DateWord::Tomorrow,
        "week" | "this-week" | "hafta" | "bu-hafta" => DateWord::Week,
        "soon" | "yakında" | "yakinda" | "yakin" => DateWord::Soon,
        "done" | "bitti" | "tamam" | "tamamlandı" | "tamamlandi" => DateWord::Done,
        _ => return None,
    })
}

/// Reads one token; `None` means it is plain text.
fn term(token: &str) -> Option<Term> {
    let (key, value) = token.split_once(':')?;
    let (key, value) = (fold(key), fold(value));
    if value.is_empty() {
        return None;
    }
    let is_date = |v: &str| matches!(v, "date" | "due" | "tarih");
    let is_label = |v: &str| matches!(v, "label" | "etiket");
    let is_attachment =
        |v: &str| matches!(v, "attachment" | "attachments" | "file" | "ek" | "dosya");
    let is_comment = |v: &str| matches!(v, "comment" | "comments" | "yorum");
    Some(match key.as_str() {
        "label" | "etiket" => Term::Label(value),
        "list" | "liste" => Term::List(value),
        "date" | "due" | "tarih" => Term::Date(date_word(&value)?),
        "has" | "var" if is_attachment(&value) => Term::HasAttachment,
        "has" | "var" if is_comment(&value) => Term::HasComment,
        "no" | "yok" if is_date(&value) => Term::NoDate,
        "no" | "yok" if is_label(&value) => Term::NoLabel,
        "no" | "yok" if is_attachment(&value) => Term::NoAttachment,
        "no" | "yok" if is_comment(&value) => Term::NoComment,
        _ => return None,
    })
}

impl Query {
    pub fn parse(text: &str) -> Self {
        let terms = tokens(text)
            .into_iter()
            .filter_map(|(_, token)| {
                let (negated, body) = match token.strip_prefix('-') {
                    Some(rest) if !rest.is_empty() => (true, rest),
                    _ => (false, token.as_str()),
                };
                let term = term(body).unwrap_or_else(|| Term::Text(fold(body)));
                (!matches!(&term, Term::Text(t) if t.is_empty())).then_some((negated, term))
            })
            .collect();
        Self { terms }
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    pub fn matches(&self, card: &Card, today: NaiveDate, context: Context) -> bool {
        self.terms.iter().all(|(negated, term)| {
            let hit = match term {
                Term::Text(needle) => {
                    text_contains(card, needle)
                        || card.labels.iter().any(|id| {
                            context.labels.iter().any(|label| {
                                label.id == *id && fold(&label.name).contains(needle.as_str())
                            })
                        })
                }
                Term::Label(name) => card.labels.iter().any(|id| {
                    context
                        .labels
                        .iter()
                        .any(|label| label.id == *id && fold(&label.name).contains(name.as_str()))
                }),
                Term::List(name) => fold(context.list).contains(name.as_str()),
                Term::Date(word) => date_matches(card, *word, today),
                Term::NoDate => card.due.is_none(),
                Term::NoLabel => card.labels.is_empty(),
                Term::HasAttachment => !card.attachments.is_empty(),
                Term::HasComment => !card.comments.is_empty(),
                Term::NoAttachment => card.attachments.is_empty(),
                Term::NoComment => card.comments.is_empty(),
            };
            hit != *negated
        })
    }
}

fn text_contains(card: &Card, needle: &str) -> bool {
    fold(&card.title).contains(needle)
        || fold(&card.note).contains(needle)
        || card
            .checklist
            .iter()
            .any(|item| fold(&item.text).contains(needle))
        || card
            .comments
            .iter()
            .any(|comment| fold(&comment.text).contains(needle))
        || card
            .attachments
            .iter()
            .any(|attachment| fold(&attachment.name).contains(needle))
        || card
            .fields
            .values()
            .any(|value| fold(value).contains(needle))
}

fn date_matches(card: &Card, word: DateWord, today: NaiveDate) -> bool {
    let Some(due) = card.due else {
        return false;
    };
    match word {
        DateWord::Done => card.due_done,
        _ if card.due_done => false,
        DateWord::Overdue => due < today,
        DateWord::Today => due == today,
        DateWord::Soon => due == today || due == today + chrono::Duration::days(1),
        DateWord::Tomorrow => due == today + chrono::Duration::days(1),
        DateWord::Week => due >= today && due <= today + chrono::Duration::days(6),
    }
}

/// Which parts of the search text are recognised `key:value` terms, for
/// colouring them in the search box.
pub fn recognised_spans(text: &str) -> Vec<std::ops::Range<usize>> {
    tokens(text)
        .into_iter()
        .filter(|(_, token)| term(token.strip_prefix('-').unwrap_or(token)).is_some())
        .map(|(range, _)| range)
        .collect()
}

impl Filter {
    pub fn is_active(&self) -> bool {
        !self.text.trim().is_empty() || self.choice_count() > 0
    }

    /// How many filter choices (not counting the search text) are on.
    pub fn choice_count(&self) -> usize {
        self.labels.len()
            + usize::from(self.due.is_some())
            + usize::from(self.undated)
            + usize::from(self.unlabelled)
    }

    /// The search text and the choices as one search, e.g. to save it.
    pub fn as_query(&self, labels: &[Label]) -> String {
        let mut parts = vec![self.text.trim().to_owned()];
        // A label without a name can't be searched for.
        let named = |label: &&Label| !label.name.trim().is_empty();
        for label in labels
            .iter()
            .filter(|l| self.labels.contains(&l.id))
            .filter(named)
        {
            parts.push(format!("label:\"{}\"", label.name));
        }
        parts.push(
            match self.due {
                Some(DueState::Overdue) => "date:overdue",
                Some(DueState::Soon) => "date:soon",
                Some(DueState::Done) => "date:done",
                _ => "",
            }
            .to_owned(),
        );
        if self.undated {
            parts.push("no:date".to_owned());
        }
        if self.unlabelled {
            parts.push("no:label".to_owned());
        }
        parts.retain(|part| !part.is_empty());
        parts.join(" ")
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn matches(&self, card: &Card, today: NaiveDate, context: Context) -> bool {
        // Several chosen labels mean every one must be on the card (AND).
        let label_ok =
            self.labels.is_empty() || self.labels.iter().all(|id| card.labels.contains(id));
        let due_ok = self
            .due
            .is_none_or(|want| card.due_state(today) == Some(want));
        let none_ok =
            !(self.undated && card.due.is_some() || self.unlabelled && !card.labels.is_empty());
        label_ok && due_ok && none_ok && Query::parse(&self.text).matches(card, today, context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Board;

    const NONE: Context = Context {
        labels: &[],
        list: "",
    };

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
        assert!(search("iş").matches(&card("İş planı"), today, NONE));
        assert!(search("ışık").matches(&card("IŞIK AL"), today, NONE));
        assert!(search("idea").matches(&card("Idea board"), today, NONE));
        assert!(!search("iş").matches(&card("Ev planı"), today, NONE));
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
            assert!(filter.matches(card, today, NONE), "{text}");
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
        assert!(filter.matches(&late, today, NONE));
        late.due_done = true;
        assert!(!filter.matches(&late, today, NONE));
        assert_eq!(filter.choice_count(), 2);
    }

    #[test]
    fn query_terms_in_english_and_turkish() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        let labels = [
            Label {
                id: 1,
                name: "Acil".into(),
                color: 3,
            },
            Label {
                id: 2,
                name: "Idea".into(),
                color: 4,
            },
        ];
        let doing = Context {
            labels: &labels,
            list: "Sürüyor",
        };
        let mut late = card("Pay the gas bill");
        late.labels = vec![1];
        late.due = NaiveDate::from_ymd_opt(2026, 11, 20);
        let mut week = card("Order tiles");
        week.labels = vec![2];
        week.due = NaiveDate::from_ymd_opt(2026, 11, 28);
        let bare = card("Plain card");

        let hits = |text: &str, card: &Card| Query::parse(text).matches(card, today, doing);
        assert!(hits("label:acil", &late) && hits("etiket:ACİL", &late));
        assert!(!hits("label:acil", &week));
        assert!(hits("date:overdue", &late) && hits("tarih:gecikti", &late));
        assert!(hits("date:week", &week) && hits("tarih:bu-hafta", &week));
        assert!(!hits("date:week", &late));
        assert!(hits("no:date", &bare) && hits("yok:etiket", &bare));
        assert!(hits("liste:sür gas", &late));
        assert!(!hits("list:done", &late));
        assert!(hits("-label:acil", &week) && !hits("-label:acil", &late));
        assert!(hits("label:\"idea\" tiles", &week));
        // Unknown keys and empty values are plain text.
        assert!(hits("foo:bar", &card("see foo:bar")));
        assert!(hits("label:", &card("about label:")));
    }

    #[test]
    fn has_attachment_and_comment_terms() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let mut board = Board::empty();
        let id = board.add_project("Test");
        let column = board.projects[&id].column_order[0];
        let bare_id = board.add_card(id, column, "Bare", "", 0).unwrap();
        let rich_id = board.add_card(id, column, "Rich", "", 0).unwrap();
        board.add_comment(id, rich_id, "note");
        board.add_attachment(id, rich_id, "a.pdf", "1/a.pdf", 1);
        let bare = board.card(id, bare_id).unwrap();
        let rich = board.card(id, rich_id).unwrap();
        assert!(Query::parse("has:attachment").matches(rich, today, NONE));
        assert!(Query::parse("var:ek").matches(rich, today, NONE));
        assert!(!Query::parse("has:attachment").matches(bare, today, NONE));
        assert!(Query::parse("has:comment").matches(rich, today, NONE));
        assert!(Query::parse("yok:yorum").matches(bare, today, NONE));
        assert!(Query::parse("no:file").matches(bare, today, NONE));
    }

    #[test]
    fn sidebar_labels_use_and() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let mut both = card("Both");
        both.labels = vec![1, 2];
        let only = card("One");
        let mut one = only;
        one.labels = vec![1];
        let filter = Filter {
            labels: vec![1, 2],
            ..Filter::default()
        };
        assert!(filter.matches(&both, today, NONE));
        assert!(!filter.matches(&one, today, NONE));
    }

    #[test]
    fn recognised_terms_are_marked_for_colouring() {
        let text = "gas label:acil -date:today x:y";
        let spans: Vec<&str> = recognised_spans(text)
            .into_iter()
            .map(|r| &text[r])
            .collect();
        assert_eq!(spans, ["label:acil", "-date:today"]);
    }

    #[test]
    fn a_filter_reads_the_same_as_a_saved_search() {
        let today = NaiveDate::from_ymd_opt(2026, 11, 23).unwrap();
        let labels = [Label {
            id: 4,
            name: "Çok acil".into(),
            color: 0,
        }];
        let context = Context {
            labels: &labels,
            list: "",
        };
        let mut late = card("late");
        late.labels = vec![4];
        late.due = today.pred_opt();
        let mut soon = card("soon");
        soon.due = Some(today);
        let plain = card("plain");
        for (filter, hits) in [
            (
                Filter {
                    labels: vec![4],
                    due: Some(DueState::Overdue),
                    ..Filter::default()
                },
                [true, false, false],
            ),
            (
                Filter {
                    due: Some(DueState::Soon),
                    unlabelled: true,
                    ..Filter::default()
                },
                [false, true, false],
            ),
            (
                Filter {
                    undated: true,
                    ..Filter::default()
                },
                [false, false, true],
            ),
        ] {
            let query = filter.as_query(&labels);
            let saved = Filter {
                text: query.clone(),
                ..Filter::default()
            };
            let found = |f: &Filter| [&late, &soon, &plain].map(|c| f.matches(c, today, context));
            assert_eq!(found(&filter), hits, "{query}");
            assert_eq!(found(&saved), hits, "{query}");
        }
    }
}
