//! Custom fields in the card window: this card's value for each of the
//! project's fields. The fields themselves are changed in project settings.

use eframe::egui::{self, Align, Layout, RichText, Stroke, TextEdit, vec2};

use crate::app::CardEditor;
use crate::i18n::{fill, t};
use crate::model::{Field, FieldKind, parse_number};
use crate::theme::Palette;
use crate::widgets::{heading, quiet_button};

/// The card's value for each of the project's fields.
pub(crate) fn values(ui: &mut egui::Ui, ed: &mut CardEditor, fields: &[Field], p: Palette) {
    // Fields that were empty when the card opened wait behind a button, so
    // they don't push the comments down.
    let filled = |ed: &CardEditor, id: u64| {
        let value = ed.draft.fields.get(&id);
        value.is_some_and(|value| !value.trim().is_empty())
    };
    if ed.fields_shown.is_none() {
        let few = fields.len() <= 3;
        let shown = fields.iter().filter(|field| few || filled(ed, field.id));
        ed.fields_shown = Some(shown.map(|field| field.id).collect());
    }
    let shown = ed.fields_shown.clone().unwrap_or_default();
    heading(ui, t().fields, p);
    ui.add_space(2.0);
    let mut hidden = 0;
    for field in fields {
        if !shown.contains(&field.id) && !filled(ed, field.id) {
            hidden += 1;
            continue;
        }
        ui.horizontal(|ui| {
            ui.set_min_height(28.0);
            ui.allocate_ui_with_layout(
                vec2(160.0, 24.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_width(160.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(&field.name)
                                .size(13.0)
                                .color(p.text_secondary),
                        )
                        .truncate(),
                    );
                },
            );
            match field.kind {
                FieldKind::Choice => {
                    let current = ed.draft.fields.get(&field.id).cloned();
                    let mut choice = current.clone();
                    egui::ComboBox::from_id_salt(("field-choice", field.id))
                        .selected_text(choice.clone().unwrap_or_else(|| "—".into()))
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut choice, None, "—");
                            for option in &field.options {
                                ui.selectable_value(&mut choice, Some(option.clone()), option);
                            }
                        });
                    if choice != current {
                        match choice {
                            Some(value) => {
                                ed.draft.fields.insert(field.id, value);
                            }
                            None => {
                                ed.draft.fields.remove(&field.id);
                            }
                        }
                    }
                }
                FieldKind::Text | FieldKind::Number => {
                    let value = ed.draft.fields.entry(field.id).or_default();
                    let wrong = field.kind == FieldKind::Number
                        && !value.trim().is_empty()
                        && parse_number(value).is_none();
                    let mut edit = TextEdit::singleline(value).desired_width(260.0);
                    if field.kind == FieldKind::Number {
                        edit = edit.hint_text("0");
                    }
                    let response = ui.add(edit);
                    if wrong {
                        ui.painter().rect_stroke(
                            response.rect,
                            4,
                            Stroke::new(1.5, p.danger),
                            egui::StrokeKind::Outside,
                        );
                        response.on_hover_text(t().field_not_number);
                    }
                }
            }
        });
    }
    if hidden > 0
        && quiet_button(
            ui,
            &format!("+ {}", fill(t().empty_fields, &[&hidden])),
            p.text_secondary,
        )
        .clicked()
    {
        ed.fields_shown = Some(fields.iter().map(|field| field.id).collect());
    }
}
