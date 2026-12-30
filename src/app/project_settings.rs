//! Project settings: everything about one project in one window — its name,
//! colour and background, its labels and custom fields, and its archive.

use super::chrome::project_color;
use super::rules_ui::{RuleAsk, RuleDraft, RulePage};
use super::*;
use crate::model::{Field, FieldKind, MAX_FIELDS, MAX_LABELS};
use crate::widgets::{caption, segmented};
use crate::window::{Section, SectionedWindow};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProjectSection {
    General,
    Labels,
    Fields,
    Rules,
    Archive,
}

pub(crate) struct ProjectSettings {
    id: u64,
    section: ProjectSection,
    name: String,
    /// The name when the window opened or was last renamed here. Writing back
    /// an untouched one would undo a rename from another computer.
    name_was: String,
    label_edit: Option<LabelEdit>,
    field_edit: Option<FieldEdit>,
    rule_draft: Option<RuleDraft>,
    /// A form was just opened: its name box takes the keyboard.
    focus: bool,
    /// The search in the archive.
    query: String,
}

/// A field being added or changed.
struct FieldEdit {
    id: Option<u64>,
    name: String,
    kind: FieldKind,
    /// One option on each line, for a choice field.
    options: String,
}

fn kind_name(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Text => t().field_text,
        FieldKind::Number => t().field_number,
        FieldKind::Choice => t().field_choice,
    }
}

const KINDS: [FieldKind; 3] = [FieldKind::Text, FieldKind::Number, FieldKind::Choice];

enum Ask {
    Rename(String),
    Color(u8),
    Ground(u8),
    SaveLabel(LabelEdit),
    DeleteLabel(u64),
    SaveField(FieldEdit),
    DeleteField(u64),
    Rule(RuleAsk),
    Restore(u64),
    DeleteCard(u64),
    Template,
    Delete,
}

struct ArchivedCard {
    id: u64,
    title: String,
    from: String,
}

impl LevhaApp {
    pub(crate) fn open_project_settings(&mut self, id: u64) {
        self.open_project_section(id, ProjectSection::General);
    }

    pub(crate) fn open_project_section(&mut self, id: u64, section: ProjectSection) {
        let Some(project) = self.board.projects.get(&id) else {
            return;
        };
        self.dialog = Dialog::ProjectSettings(Box::new(ProjectSettings {
            id,
            section,
            name: project.name.clone(),
            name_was: project.name.clone(),
            label_edit: None,
            field_edit: None,
            rule_draft: None,
            focus: false,
            query: String::new(),
        }));
    }

    /// Returns false once the window should close.
    pub(super) fn project_settings_modal(
        &mut self,
        ctx: &egui::Context,
        state: &mut ProjectSettings,
    ) -> bool {
        let p = self.palette;
        let Some(project) = self.board.projects.get(&state.id) else {
            return false;
        };
        // Escape in a text box takes back what was typed there.
        if self.left_field {
            state.name = project.name.clone();
            state.label_edit = None;
            state.field_edit = None;
        }
        let color = project_color(project);
        let labels: Vec<(Label, usize)> = project
            .labels
            .iter()
            .map(|label| {
                let used = |card: &&Card| card.labels.contains(&label.id);
                (label.clone(), project.cards.values().filter(used).count())
            })
            .collect();
        let fields: Vec<(Field, usize)> = project
            .fields
            .iter()
            .map(|field| {
                let used = |card: &&Card| card.fields.contains_key(&field.id);
                (field.clone(), project.cards.values().filter(used).count())
            })
            .collect();
        let rules = RulePage::of(project);
        let archived: Vec<ArchivedCard> = project
            .archived
            .iter()
            .filter_map(|id| project.cards.get(id))
            .filter(|card| {
                let needle = crate::filter::fold(state.query.trim());
                needle.is_empty()
                    || crate::filter::fold(&card.title).contains(&needle)
                    || crate::filter::fold(&card.note).contains(&needle)
            })
            .map(|card| ArchivedCard {
                id: card.id,
                title: card.title.clone(),
                from: card
                    .archived_from
                    .and_then(|id| project.columns.get(&id))
                    .map(|column| fill(t().archived_from, &[&column.title]))
                    .unwrap_or_else(|| t().archived_from_deleted.to_owned()),
            })
            .collect();
        let total = project.archived.len();
        let look = (project.color_index(), project.ground);
        let name = project.name.clone();

        let count = |title: &str, n: usize| {
            if n > 0 {
                format!("{title} ({n})")
            } else {
                title.to_owned()
            }
        };
        let sections = [
            Section {
                id: ProjectSection::General,
                glyph: icons::SLIDERS,
                title: t().section_general.to_owned(),
            },
            Section {
                id: ProjectSection::Labels,
                glyph: icons::TAG,
                title: count(t().labels, labels.len()),
            },
            Section {
                id: ProjectSection::Fields,
                glyph: icons::LAYOUT,
                title: count(t().fields, fields.len()),
            },
            Section {
                id: ProjectSection::Rules,
                glyph: icons::RULE,
                title: count(t().rules, rules.count()),
            },
            Section {
                id: ProjectSection::Archive,
                glyph: icons::ARCHIVE,
                title: count(t().archive, total),
            },
        ];
        let window = SectionedWindow {
            name: "project-settings",
            sections: &sections,
            palette: p,
        };
        let mut asks: Vec<Ask> = Vec::new();
        let mut section = state.section;
        let (response, close) = window.show(
            ctx,
            &mut section,
            |ui| {
                crate::widgets::project_swatch(ui, color, 11.0, 22.0);
                let title = RichText::new(&name).font(semibold(13.0)).color(p.ink);
                ui.add(egui::Label::new(title).truncate());
            },
            |ui, section| match section {
                ProjectSection::General => general(ui, state, look, p, &mut asks),
                ProjectSection::Labels => label_list(ui, state, &labels, p, &mut asks),
                ProjectSection::Fields => field_list(ui, state, &fields, p, &mut asks),
                ProjectSection::Rules => {
                    asks.extend(rules.show(ui, &mut state.rule_draft, p).map(Ask::Rule));
                }
                ProjectSection::Archive => archive_list(ui, state, &archived, total, p, &mut asks),
            },
        );
        if section != state.section {
            state.section = section;
            state.label_edit = None;
            state.field_edit = None;
        }
        let keep = !close && !self.modal_closes(&response);
        // A name typed but not yet confirmed still counts on close.
        if !keep {
            asks.push(Ask::Rename(state.name.clone()));
        }

        let id = state.id;
        let mut changed = false;
        let mut done = None;
        for ask in asks {
            match ask {
                Ask::Rename(name) => {
                    if !name.trim().is_empty() && name != state.name_was {
                        state.name_was.clone_from(&name);
                        changed |= self.board.rename_project(id, &name);
                    }
                }
                Ask::Color(color) => changed |= self.board.set_project_color(id, color),
                Ask::Ground(ground) => changed |= self.board.set_ground(id, ground),
                Ask::SaveLabel(edit) => {
                    changed |= match edit.id {
                        Some(label) => self.board.update_label(id, label, &edit.name, edit.color),
                        None => self.board.add_label(id, &edit.name, edit.color).is_some(),
                    }
                }
                Ask::DeleteLabel(label) => {
                    if self.board.delete_label(id, label) {
                        done = Some(t().label_deleted);
                    }
                }
                Ask::SaveField(edit) => {
                    changed |= match edit.id {
                        Some(field) => {
                            self.board
                                .update_field(id, field, &edit.name, &edit.options)
                        }
                        None => self
                            .board
                            .add_field(id, &edit.name, edit.kind, &edit.options)
                            .is_some(),
                    }
                }
                Ask::DeleteField(field) => {
                    if self.board.delete_field(id, field) {
                        done = Some(t().field_deleted);
                    }
                }
                Ask::Rule(RuleAsk::Add(when, then)) => {
                    changed |= self.board.add_rule(id, when, then).is_some();
                }
                Ask::Rule(RuleAsk::Remove(rule)) => {
                    if self.board.remove_rule(id, rule) {
                        done = Some(t().rule_deleted);
                    }
                }
                Ask::Restore(card) => changed |= self.board.restore_card(id, card),
                Ask::DeleteCard(card) => {
                    if self.board.delete_card(id, card) {
                        done = Some(t().card_deleted);
                    }
                }
                Ask::Template | Ask::Delete => {
                    if changed {
                        self.touch();
                    }
                    self.dialog = if matches!(ask, Ask::Delete) {
                        Dialog::DeleteProject { id }
                    } else {
                        Dialog::SaveTemplate {
                            id,
                            name: state.name.clone(),
                        }
                    };
                    return true;
                }
            }
        }
        if let Some(text) = done {
            self.note_undo(ctx, text);
            changed = true;
        }
        if changed {
            self.touch();
        }
        keep
    }
}

fn general(
    ui: &mut egui::Ui,
    state: &mut ProjectSettings,
    (color, ground): (u8, u8),
    p: Palette,
    asks: &mut Vec<Ask>,
) {
    overline(ui, t().project_name, p);
    let field = ui.add(
        TextEdit::singleline(&mut state.name)
            // Its own undo history for each project.
            .id_salt(("project-name", state.id))
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(10, 7)),
    );
    if field.lost_focus() {
        asks.push(Ask::Rename(state.name.clone()));
    }
    ui.add_space(16.0);
    overline(ui, t().project_color, p);
    color_dots(ui, color, p, |pick| asks.push(Ask::Color(pick)));
    ui.add_space(16.0);

    overline(ui, t().board_ground, p);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 8.0);
        for index in 0..BACKGROUND_COUNT {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                let on = index == ground;
                if ground_swatch(ui, index, p, vec2(96.0, 48.0), on).clicked() {
                    asks.push(Ask::Ground(index));
                }
                let color = if on { p.ink } else { p.text_secondary };
                ui.label(
                    RichText::new(t().ground_names[index as usize])
                        .size(12.0)
                        .color(color),
                );
            });
        }
    });
    ui.add_space(18.0);
    ui.separator();
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if outline_icon_button(ui, icons::LAYOUT, t().save_as_template, p).clicked() {
            asks.push(Ask::Template);
        }
        let delete = Button::new((
            icon(icons::TRASH, 14.0, p.danger),
            RichText::new(t().delete_project_menu).color(p.danger),
        ))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, p.line))
        .min_size(vec2(32.0, 30.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add(delete).clicked() {
                asks.push(Ask::Delete);
            }
        });
    });
}

/// The ten colours in one row, the chosen one ringed.
fn color_dots(ui: &mut egui::Ui, selected: u8, p: Palette, mut pick: impl FnMut(u8)) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        for (index, color) in crate::theme::LABEL_COLORS.iter().enumerate() {
            let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
            let on = index == selected as usize;
            let radius = if on || response.hovered() { 9.5 } else { 11.0 };
            ui.painter().circle_filled(rect.center(), radius, *color);
            if on || response.hovered() {
                let ring = if on { p.ink } else { p.line_strong };
                ui.painter()
                    .circle_stroke(rect.center(), 13.0, Stroke::new(1.5, ring));
            }
            let response = response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(t().color_names[index]);
            if response.clicked() {
                pick(index as u8);
            }
        }
    });
}

/// A row of a list: a dot or nothing, a name, a note at the right, and a
/// pencil while the pointer is on it.
fn list_row(
    ui: &mut egui::Ui,
    dot: Option<Color32>,
    name: &str,
    detail: &str,
    p: Palette,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 6, p.hover);
    }
    let y = rect.center().y;
    let mut left = rect.left() + 10.0;
    if let Some(color) = dot {
        painter.circle_filled(pos2(left + 5.0, y), 5.0, color);
        left += 20.0;
    }
    let font = egui::FontId::proportional(12.0);
    let note = painter.layout_no_wrap(detail.to_owned(), font, p.text_secondary);
    let right = rect.right() - 36.0 - note.size().x;
    painter.galley(pos2(right, y - note.size().y / 2.0), note, p.text_secondary);
    let title = crate::widgets::one_line(
        painter,
        name,
        egui::FontId::proportional(13.5),
        p.ink,
        right - left - 12.0,
    );
    painter.galley(pos2(left, y - title.size().y / 2.0), title, p.ink);
    let pencil = if response.hovered() {
        p.ink
    } else {
        p.text_tertiary
    };
    painter.text(
        pos2(rect.right() - 16.0, y),
        egui::Align2::CENTER_CENTER,
        icons::PENCIL,
        icons::font(13.0),
        pencil,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The box around a form that stands in place of its row.
fn form_frame(p: Palette) -> Frame {
    Frame::new()
        .fill(p.chip)
        .corner_radius(8)
        .inner_margin(Margin::same(12))
}

enum FormEnd {
    Save,
    Cancel,
    Delete,
}

/// Delete at the left, cancel and save at the right.
fn form_buttons(ui: &mut egui::Ui, ready: bool, can_delete: bool, p: Palette) -> Option<FormEnd> {
    let mut end = None;
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if can_delete && quiet_button(ui, t().delete, p.danger).clicked() {
            end = Some(FormEnd::Delete);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let save = ui
                .add_enabled_ui(ready, |ui| accent_button(ui, t().save, p))
                .inner;
            if save.clicked() {
                end = Some(FormEnd::Save);
            }
            if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                end = Some(FormEnd::Cancel);
            }
        });
    });
    end
}

fn label_list(
    ui: &mut egui::Ui,
    state: &mut ProjectSettings,
    labels: &[(Label, usize)],
    p: Palette,
    asks: &mut Vec<Ask>,
) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let editing = state.label_edit.as_ref().map(|edit| edit.id);
    let mut open = None;
    for (label, used) in labels {
        if editing == Some(Some(label.id)) {
            label_form(ui, state, p, asks);
            continue;
        }
        let name = if label.name.is_empty() {
            t().color_names[label.color as usize]
        } else {
            &label.name
        };
        let detail = fill(t().on_cards, &[used]);
        if list_row(ui, Some(label_color(label.color)), name, &detail, p).clicked() {
            open = Some(LabelEdit {
                id: Some(label.id),
                name: label.name.clone(),
                color: label.color,
            });
        }
    }
    ui.add_space(6.0);
    if editing == Some(None) {
        label_form(ui, state, p, asks);
    } else if labels.len() < MAX_LABELS
        && outline_icon_button(ui, icons::PLUS, t().new_label, p).clicked()
    {
        open = Some(LabelEdit {
            id: None,
            name: String::new(),
            color: (labels.len() % crate::theme::LABEL_COLORS.len()) as u8,
        });
    }
    if open.is_some() {
        state.label_edit = open;
        state.focus = true;
    }
}

fn label_form(ui: &mut egui::Ui, state: &mut ProjectSettings, p: Palette, asks: &mut Vec<Ask>) {
    let Some(edit) = &mut state.label_edit else {
        return;
    };
    let focus = std::mem::take(&mut state.focus);
    let mut end = None;
    form_frame(p).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        let field = ui.add(
            TextEdit::singleline(&mut edit.name)
                .hint_text(t().name)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 6)),
        );
        if focus {
            field.request_focus();
        }
        color_dots(ui, edit.color, p, |color| edit.color = color);
        end = form_buttons(ui, true, edit.id.is_some(), p);
        if field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
            end = Some(FormEnd::Save);
        }
    });
    if let Some(end) = end
        && let Some(edit) = state.label_edit.take()
    {
        match (end, edit.id) {
            (FormEnd::Save, _) => asks.push(Ask::SaveLabel(edit)),
            (FormEnd::Delete, Some(id)) => asks.push(Ask::DeleteLabel(id)),
            _ => {}
        }
    }
}

fn field_list(
    ui: &mut egui::Ui,
    state: &mut ProjectSettings,
    fields: &[(Field, usize)],
    p: Palette,
    asks: &mut Vec<Ask>,
) {
    caption(ui, t().fields_hint, p);
    ui.add_space(6.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    let editing = state.field_edit.as_ref().map(|edit| edit.id);
    let mut open = None;
    for (field, used) in fields {
        if editing == Some(Some(field.id)) {
            field_form(ui, state, p, asks);
            continue;
        }
        let detail = format!(
            "{} · {}",
            kind_name(field.kind),
            fill(t().on_cards, &[used])
        );
        if list_row(ui, None, &field.name, &detail, p).clicked() {
            open = Some(FieldEdit {
                id: Some(field.id),
                name: field.name.clone(),
                kind: field.kind,
                options: field.options.join("\n"),
            });
        }
    }
    ui.add_space(6.0);
    if editing == Some(None) {
        field_form(ui, state, p, asks);
    } else if fields.len() < MAX_FIELDS
        && outline_icon_button(ui, icons::PLUS, t().new_field, p).clicked()
    {
        open = Some(FieldEdit {
            id: None,
            name: String::new(),
            kind: FieldKind::Text,
            options: String::new(),
        });
    }
    if open.is_some() {
        state.field_edit = open;
        state.focus = true;
    }
}

fn field_form(ui: &mut egui::Ui, state: &mut ProjectSettings, p: Palette, asks: &mut Vec<Ask>) {
    let Some(edit) = &mut state.field_edit else {
        return;
    };
    let focus = std::mem::take(&mut state.focus);
    let mut end = None;
    form_frame(p).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        let field = ui.add(
            TextEdit::singleline(&mut edit.name)
                .hint_text(t().name)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 6)),
        );
        if focus {
            field.request_focus();
        }
        ui.add_space(4.0);
        if edit.id.is_none() {
            let names = KINDS.map(kind_name);
            let mut chosen = KINDS.iter().position(|k| *k == edit.kind).unwrap_or(0) as u8;
            if segmented(ui, &names, &mut chosen, p) {
                edit.kind = KINDS[chosen as usize];
            }
        } else {
            let text = format!("{} · {}", kind_name(edit.kind), t().field_kind_fixed);
            caption(ui, &text, p);
        }
        if edit.kind == FieldKind::Choice {
            ui.add_space(4.0);
            overline(ui, t().field_options, p);
            ui.add(
                TextEdit::multiline(&mut edit.options)
                    .hint_text(t().one_option_per_line)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(10, 6)),
            );
        }
        let ready = !edit.name.trim().is_empty()
            && (edit.kind != FieldKind::Choice || !edit.options.trim().is_empty());
        end = form_buttons(ui, ready, edit.id.is_some(), p);
        if ready && field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
            end = Some(FormEnd::Save);
        }
    });
    if let Some(end) = end
        && let Some(edit) = state.field_edit.take()
    {
        match (end, edit.id) {
            (FormEnd::Save, _) => asks.push(Ask::SaveField(edit)),
            (FormEnd::Delete, Some(id)) => asks.push(Ask::DeleteField(id)),
            _ => {}
        }
    }
}

fn archive_list(
    ui: &mut egui::Ui,
    state: &mut ProjectSettings,
    cards: &[ArchivedCard],
    total: usize,
    p: Palette,
    asks: &mut Vec<Ask>,
) {
    caption(ui, t().archive_hint, p);
    ui.add_space(8.0);
    if total == 0 {
        ui.label(RichText::new(t().archive_empty).color(p.text_secondary));
        return;
    }
    ui.add(
        TextEdit::singleline(&mut state.query)
            .hint_text(t().archive_search)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(10, 6)),
    );
    ui.add_space(6.0);
    if cards.is_empty() {
        ui.label(RichText::new(t().archive_no_match).color(p.text_secondary));
        return;
    }
    ui.spacing_mut().item_spacing.y = 4.0;
    for card in cards {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
        let ground = if response.contains_pointer() {
            p.hover
        } else {
            p.chip
        };
        ui.painter().rect_filled(rect, 8, ground);
        // The buttons first: the text gets the width they leave.
        let mut row = ui.new_child(
            UiBuilder::new()
                .max_rect(rect.shrink2(vec2(10.0, 0.0)))
                .layout(Layout::right_to_left(Align::Center)),
        );
        if quiet_icon(&mut row, icons::TRASH, p)
            .on_hover_text(t().delete)
            .clicked()
        {
            asks.push(Ask::DeleteCard(card.id));
        }
        if outline_icon_button(&mut row, icons::RESTORE, t().restore, p).clicked() {
            asks.push(Ask::Restore(card.id));
        }
        let left = rect.left() + 12.0;
        let width = row.min_rect().left() - left - 12.0;
        let painter = ui.painter();
        let font = egui::FontId::proportional(13.5);
        let title = crate::widgets::one_line(painter, &card.title, font, p.ink, width);
        painter.galley(pos2(left, rect.top() + 8.0), title, p.ink);
        let font = egui::FontId::proportional(12.0);
        let from = crate::widgets::one_line(painter, &card.from, font, p.text_secondary, width);
        painter.galley(pos2(left, rect.top() + 27.0), from, p.text_secondary);
    }
}
