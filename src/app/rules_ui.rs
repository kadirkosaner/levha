//! The Rules page of the project settings: the rules as sentences, a few
//! ready-made ones to add with a click, and two choices that make a new one.

use super::*;
use crate::model::Project;
use crate::rules::{Cause, Effect, MAX_RULES, Rule};
use crate::widgets::caption;

/// A rule being put together. Every choice keeps its own list, label and
/// number, so switching back and forth loses nothing.
pub(super) struct RuleDraft {
    cause: usize,
    effect: usize,
    when_list: u64,
    when_label: u64,
    when_days: u16,
    then_list: u64,
    then_label: u64,
    then_days: u16,
}

impl RuleDraft {
    fn new(lists: &[(u64, String)], labels: &[Label]) -> Self {
        let last = lists.last().map_or(0, |(id, _)| *id);
        let label = labels.first().map_or(0, |label| label.id);
        Self {
            cause: 0,
            effect: 0,
            when_list: last,
            when_label: label,
            when_days: 7,
            then_list: last,
            then_label: label,
            then_days: 7,
        }
    }

    fn when(&self) -> Cause {
        match self.cause {
            0 => Cause::EntersList {
                list: self.when_list,
            },
            1 => Cause::GetsLabel {
                label: self.when_label,
            },
            2 => Cause::Completed,
            _ => Cause::DaysInList {
                list: self.when_list,
                days: self.when_days,
            },
        }
    }

    fn then(&self) -> Effect {
        match self.effect {
            0 => Effect::MarkDone,
            1 => Effect::MoveToList {
                list: self.then_list,
            },
            2 => Effect::MoveToTop,
            3 => Effect::AddLabel {
                label: self.then_label,
            },
            4 => Effect::RemoveLabel {
                label: self.then_label,
            },
            5 => Effect::SetDue {
                days: self.then_days,
            },
            _ => Effect::Archive,
        }
    }
}

pub(super) enum RuleAsk {
    Add(Cause, Effect),
    Remove(u64),
}

/// What the page shows of the project.
pub(super) struct RulePage {
    rules: Vec<Rule>,
    lists: Vec<(u64, String)>,
    labels: Vec<Label>,
}

impl RulePage {
    pub(super) fn of(project: &Project) -> Self {
        let lists = project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .map(|column| (column.id, column.title.clone()))
            .collect();
        Self {
            rules: project.rules.clone(),
            lists,
            labels: project.labels.clone(),
        }
    }

    pub(super) fn count(&self) -> usize {
        self.rules.len()
    }

    fn list(&self, id: u64) -> &str {
        self.lists
            .iter()
            .find(|(list, _)| *list == id)
            .map_or("", |(_, title)| title)
    }

    fn label(&self, id: u64) -> &str {
        self.labels
            .iter()
            .find(|label| label.id == id)
            .map_or("", label_name)
    }

    /// "Card enters “Done” → mark it completed".
    fn sentence(&self, when: Cause, then: Effect) -> String {
        let [enters, gets, completed, stays] = t().cause_texts;
        let when = match when {
            Cause::EntersList { list } => fill(enters, &[&self.list(list)]),
            Cause::GetsLabel { label } => fill(gets, &[&self.label(label)]),
            Cause::Completed => completed.to_owned(),
            Cause::DaysInList { list, days } => fill(stays, &[&self.list(list), &days]),
        };
        let [done, to_list, top, add, remove, due, archive] = t().effect_texts;
        let then = match then {
            Effect::MarkDone => done.to_owned(),
            Effect::MoveToList { list } => fill(to_list, &[&self.list(list)]),
            Effect::MoveToTop => top.to_owned(),
            Effect::AddLabel { label } => fill(add, &[&self.label(label)]),
            Effect::RemoveLabel { label } => fill(remove, &[&self.label(label)]),
            Effect::SetDue { days } => fill(due, &[&days]),
            Effect::Archive => archive.to_owned(),
        };
        format!("{when} → {then}")
    }

    /// Rules most boards want, made for this one. The last list is where
    /// finished cards go.
    fn ready_made(&self) -> Vec<(Cause, Effect)> {
        let mut ready = Vec::new();
        if let Some((list, _)) = self.lists.last().filter(|_| self.lists.len() > 1) {
            let list = *list;
            ready.push((Cause::EntersList { list }, Effect::MarkDone));
            ready.push((Cause::Completed, Effect::MoveToList { list }));
            ready.push((Cause::DaysInList { list, days: 7 }, Effect::Archive));
        }
        // "Urgent" among the labels a new project starts with.
        let urgent = t().default_labels[3];
        if let Some(label) = self.labels.iter().find(|label| label.name == urgent) {
            let label = label.id;
            ready.push((Cause::GetsLabel { label }, Effect::MoveToTop));
        }
        ready.retain(|(when, then)| !self.has(*when, *then));
        ready
    }

    fn has(&self, when: Cause, then: Effect) -> bool {
        self.rules
            .iter()
            .any(|rule| rule.when == when && rule.then == then)
    }

    pub(super) fn show(
        &self,
        ui: &mut egui::Ui,
        draft: &mut Option<RuleDraft>,
        p: Palette,
    ) -> Option<RuleAsk> {
        let mut ask = None;
        caption(ui, t().rules_hint, p);
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        for rule in &self.rules {
            let text = self.sentence(rule.when, rule.then);
            let (rect, _) = sentence_row(ui, &text, 36.0, p.chip, p.ink, p);
            if chrome::row_close(ui, rect, ("rule-remove", rule.id), p)
                .on_hover_text(t().delete)
                .clicked()
            {
                ask = Some(RuleAsk::Remove(rule.id));
            }
        }
        if self.rules.len() >= MAX_RULES {
            return ask;
        }
        let ready = self.ready_made();
        if !ready.is_empty() {
            ui.add_space(10.0);
            overline(ui, t().rules_ready, p);
            for (when, then) in ready {
                let text = self.sentence(when, then);
                let ground = Color32::TRANSPARENT;
                let (rect, response) = sentence_row(ui, &text, 0.0, ground, p.text_secondary, p);
                ui.painter().text(
                    pos2(rect.left() + 18.0, rect.center().y),
                    egui::Align2::CENTER_CENTER,
                    icons::PLUS,
                    icons::font(13.0),
                    p.text_secondary,
                );
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    ask = Some(RuleAsk::Add(when, then));
                }
            }
        }
        ui.add_space(10.0);
        overline(ui, t().new_rule, p);
        let draft = draft.get_or_insert_with(|| RuleDraft::new(&self.lists, &self.labels));
        // What was chosen may have been deleted since.
        for list in [&mut draft.when_list, &mut draft.then_list] {
            if self.lists.iter().all(|(id, _)| id != list) {
                *list = self.lists.last().map_or(0, |(id, _)| *id);
            }
        }
        for label in [&mut draft.when_label, &mut draft.then_label] {
            if self.labels.iter().all(|other| other.id != *label) {
                *label = self.labels.first().map_or(0, |label| label.id);
            }
        }
        Frame::new()
            .fill(p.chip)
            .corner_radius(8)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                caption(ui, t().rule_when, p);
                ui.horizontal_wrapped(|ui| {
                    pick(ui, "cause", &t().cause_names, &mut draft.cause);
                    match draft.cause {
                        0 => self.pick_list(ui, "when-list", &mut draft.when_list),
                        1 => self.pick_label(ui, "when-label", &mut draft.when_label),
                        3 => {
                            self.pick_list(ui, "when-list", &mut draft.when_list);
                            days(ui, &mut draft.when_days, 1, p);
                        }
                        _ => {}
                    }
                });
                ui.add_space(6.0);
                caption(ui, t().rule_then, p);
                ui.horizontal_wrapped(|ui| {
                    pick(ui, "effect", &t().effect_names, &mut draft.effect);
                    match draft.effect {
                        1 => self.pick_list(ui, "then-list", &mut draft.then_list),
                        3 | 4 => self.pick_label(ui, "then-label", &mut draft.then_label),
                        5 => days(ui, &mut draft.then_days, 0, p),
                        _ => {}
                    }
                });
                ui.add_space(8.0);
                let (when, then) = (draft.when(), draft.then());
                let ready = !self.has(when, then)
                    && (draft.cause != 1 || !self.labels.is_empty())
                    && (!matches!(draft.effect, 3 | 4) || !self.labels.is_empty())
                    && (matches!(draft.cause, 1 | 2) || !self.lists.is_empty());
                ui.add_enabled_ui(ready, |ui| {
                    if accent_button(ui, t().add, p).clicked() {
                        ask = Some(RuleAsk::Add(when, then));
                    }
                });
            });
        ask
    }

    fn pick_list(&self, ui: &mut egui::Ui, id: &str, chosen: &mut u64) {
        egui::ComboBox::from_id_salt(("rule", id))
            .selected_text(self.list(*chosen))
            .width(170.0)
            .truncate()
            .show_ui(ui, |ui| {
                for (list, title) in &self.lists {
                    ui.selectable_value(chosen, *list, title);
                }
            });
    }

    fn pick_label(&self, ui: &mut egui::Ui, id: &str, chosen: &mut u64) {
        egui::ComboBox::from_id_salt(("rule", id))
            .selected_text(self.label(*chosen))
            .width(170.0)
            .truncate()
            .show_ui(ui, |ui| {
                for label in &self.labels {
                    ui.selectable_value(chosen, label.id, label_name(label));
                }
            });
    }
}

fn label_name(label: &Label) -> &str {
    if label.name.is_empty() {
        t().color_names[usize::from(label.color)]
    } else {
        &label.name
    }
}

fn pick(ui: &mut egui::Ui, id: &str, names: &[&str], chosen: &mut usize) {
    egui::ComboBox::from_id_salt(("rule", id))
        .selected_text(names[*chosen])
        .width(220.0)
        .truncate()
        .show_ui(ui, |ui| {
            for (index, name) in names.iter().enumerate() {
                ui.selectable_value(chosen, index, *name);
            }
        });
}

fn days(ui: &mut egui::Ui, days: &mut u16, from: u16, p: Palette) {
    ui.add(egui::DragValue::new(days).range(from..=365).speed(0.2));
    caption(ui, t().days_label, p);
}

/// A sentence on a rounded row, on as many lines as it takes.
fn sentence_row(
    ui: &mut egui::Ui,
    text: &str,
    right: f32,
    ground: Color32,
    ink: Color32,
    p: Palette,
) -> (Rect, egui::Response) {
    let left = if right > 0.0 { 12.0 } else { 34.0 };
    let width = ui.available_width();
    let font = egui::FontId::proportional(13.0);
    let room = width - left - right.max(12.0);
    let words = ui.painter().layout(text.to_owned(), font, ink, room);
    let size = vec2(width, words.size().y + 16.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let ground = if response.hovered() && right == 0.0 {
        p.hover
    } else {
        ground
    };
    ui.painter().rect_filled(rect, 8, ground);
    ui.painter().galley(rect.min + vec2(left, 8.0), words, ink);
    (rect, response)
}
