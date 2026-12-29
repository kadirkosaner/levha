//! Custom fields in the card window: the values of this card, and the
//! popup where the project's fields are added, changed and removed.

use eframe::egui::{
    self, Align, Button, Layout, PopupCloseBehavior, RichText, Stroke, TextEdit, vec2,
};

use crate::app::CardEditor;
use crate::i18n::t;
use crate::model::{Field, FieldKind, MAX_FIELDS, parse_number};
use crate::theme::Palette;
use crate::widgets::{accent_button, caption, danger_button, heading, overline, quiet_button};

/// A field being added or changed in the popup.
pub(crate) struct FieldEdit {
    pub id: Option<u64>,
    pub name: String,
    pub kind: FieldKind,
    /// "Low, Medium, High" for a choice field.
    pub options: String,
}

pub(crate) enum FieldOp {
    Save {
        id: Option<u64>,
        name: String,
        kind: FieldKind,
        options: String,
    },
    Delete(u64),
}

pub(crate) fn kind_name(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Text => t().field_text,
        FieldKind::Number => t().field_number,
        FieldKind::Choice => t().field_choice,
    }
}

/// The card's value for each of the project's fields.
pub(crate) fn values(ui: &mut egui::Ui, ed: &mut CardEditor, fields: &[Field], p: Palette) {
    overline(ui, t().fields, p);
    for field in fields {
        ui.horizontal(|ui| {
            ui.set_min_height(28.0);
            ui.allocate_ui_with_layout(
                vec2(130.0, 24.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_width(130.0);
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
    ui.add_space(14.0);
}

/// Adding, changing and removing the project's fields.
pub(crate) fn manage_popup(
    response: &egui::Response,
    ed: &mut CardEditor,
    fields: &[Field],
    p: Palette,
    ops: &mut Vec<FieldOp>,
) {
    egui::Popup::from_toggle_button_response(response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(4.0)
        .width(280.0)
        .show(|ui| {
            ui.set_width(280.0);
            match &mut ed.field_edit {
                None => {
                    heading(ui, t().fields, p);
                    if fields.is_empty() {
                        caption(ui, t().fields_hint, p);
                    }
                    for field in fields {
                        let text = format!("{}  ·  {}", field.name, kind_name(field.kind));
                        if ui
                            .add(
                                Button::new(RichText::new(text).color(p.ink))
                                    .frame(false)
                                    .min_size(vec2(ui.available_width(), 26.0)),
                            )
                            .on_hover_text(t().edit_field)
                            .clicked()
                        {
                            ed.field_edit = Some(FieldEdit {
                                id: Some(field.id),
                                name: field.name.clone(),
                                kind: field.kind,
                                options: field.options.join(", "),
                            });
                        }
                    }
                    ui.add_space(4.0);
                    if fields.len() < MAX_FIELDS
                        && ui
                            .add(
                                Button::new(RichText::new(t().new_field).color(p.ink))
                                    .fill(p.chip)
                                    .stroke(Stroke::NONE)
                                    .min_size(vec2(ui.available_width(), 30.0)),
                            )
                            .clicked()
                    {
                        ed.field_edit = Some(FieldEdit {
                            id: None,
                            name: String::new(),
                            kind: FieldKind::Text,
                            options: String::new(),
                        });
                    }
                }
                Some(edit) => {
                    let mut done = false;
                    heading(
                        ui,
                        if edit.id.is_some() {
                            t().edit_field
                        } else {
                            t().new_field
                        },
                        p,
                    );
                    overline(ui, t().name, p);
                    ui.add(TextEdit::singleline(&mut edit.name).desired_width(f32::INFINITY));
                    overline(ui, t().field_type, p);
                    if edit.id.is_none() {
                        ui.horizontal(|ui| {
                            for kind in [FieldKind::Text, FieldKind::Number, FieldKind::Choice] {
                                ui.selectable_value(&mut edit.kind, kind, kind_name(kind));
                            }
                        });
                    } else {
                        caption(ui, kind_name(edit.kind), p);
                    }
                    if edit.kind == FieldKind::Choice {
                        overline(ui, t().field_options, p);
                        ui.add(
                            TextEdit::singleline(&mut edit.options)
                                .hint_text(t().field_options_hint)
                                .desired_width(f32::INFINITY),
                        );
                    }
                    ui.add_space(6.0);
                    let ready = !edit.name.trim().is_empty()
                        && (edit.kind != FieldKind::Choice
                            || edit.options.split(',').any(|o| !o.trim().is_empty()));
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled_ui(ready, |ui| accent_button(ui, t().save, p))
                            .inner
                            .clicked()
                        {
                            ops.push(FieldOp::Save {
                                id: edit.id,
                                name: edit.name.clone(),
                                kind: edit.kind,
                                options: edit.options.clone(),
                            });
                            done = true;
                        }
                        if quiet_button(ui, t().back, p.text_secondary).clicked() {
                            done = true;
                        }
                        if let Some(id) = edit.id {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if danger_button(ui, t().delete, p)
                                    .on_hover_text(t().field_delete_hint)
                                    .clicked()
                                {
                                    ops.push(FieldOp::Delete(id));
                                    done = true;
                                }
                            });
                        }
                    });
                    if done {
                        ed.field_edit = None;
                    }
                }
            }
        });
}
