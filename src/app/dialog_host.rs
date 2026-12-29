//! Shows whichever window is open (settings, a card, a confirmation…) and
//! the archive.

use super::*;

impl LevhaApp {
    pub(super) fn show_dialog(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let mut dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        let project_id = self.board.active_project_id;
        let keep = match &mut dialog {
            Dialog::None => false,
            Dialog::Settings(section) => self.settings_modal(ctx, section),
            Dialog::Palette(state) => self.palette_modal(ctx, state),
            Dialog::Shortcuts => shortcuts_modal(ctx, p),
            Dialog::Archive => self.archive_modal(ctx),
            Dialog::Import(state) => self.import_modal(ctx, state),
            Dialog::Welcome(choice) => self.welcome_modal(ctx, choice),
            Dialog::QuickAdd(state) => self.quick_add_modal(ctx, state),
            Dialog::ProjectSettings(state) => self.project_settings_modal(ctx, state),
            Dialog::SaveSearch { name, query } => match text_modal(
                ctx,
                p,
                t().save_search,
                t().save_search_hint,
                t().search_name,
                query,
                name,
                t().save,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if self.board.save_search(name, query) {
                        self.touch();
                    }
                    false
                }
            },
            Dialog::SaveTemplate { id, name } => match text_modal(
                ctx,
                p,
                t().save_as_template,
                t().save_template_hint,
                t().search_name,
                "",
                name,
                t().save,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if self.board.save_project_as_template(*id, name) {
                        self.note(ctx, t().template_saved);
                        self.touch();
                    }
                    false
                }
            },
            Dialog::NewFromTemplate { index, name } => match text_modal(
                ctx,
                p,
                t().new_from_template,
                t().new_project_hint,
                t().project_name,
                t().project_name_example,
                name,
                t().create,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if let Some(id) = self.board.add_project_from_template(*index, name) {
                        self.composer = None;
                        self.list_composer = None;
                        self.filter.clear();
                        self.selected = None;
                        self.show_new_project(id);
                        self.touch();
                    }
                    false
                }
            },
            Dialog::SaveCardTemplate {
                project_id,
                card_id,
                name,
            } => match text_modal(
                ctx,
                p,
                t().save_as_card_template,
                t().save_card_template_hint,
                t().search_name,
                "",
                name,
                t().save,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if self
                        .board
                        .save_card_as_template(*project_id, *card_id, name)
                    {
                        self.note(ctx, t().card_template_saved);
                        self.touch();
                    }
                    false
                }
            },
            Dialog::Card(editor) => self.card_modal(ctx, editor),
            Dialog::NewProject { name } => match text_modal(
                ctx,
                p,
                t().new_project,
                t().new_project_hint,
                t().project_name,
                t().project_name_example,
                name,
                t().create,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    self.board.add_project(name);
                    self.composer = None;
                    self.list_composer = None;
                    self.filter.clear();
                    self.selected = None;
                    self.view = View::Board;
                    self.touch();
                    false
                }
            },
            Dialog::RenameProject { id, name } => {
                match text_modal(
                    ctx,
                    p,
                    t().rename_project,
                    "",
                    t().project_name,
                    "",
                    name,
                    t().save,
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if self.board.rename_project(*id, name) {
                            self.touch();
                        }
                        false
                    }
                }
            }
            Dialog::NewColumn { index, name } => match text_modal(
                ctx,
                p,
                t().add_list,
                t().add_list_hint,
                t().list_name,
                t().list_name_example,
                name,
                t().add,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if let Some(project_id) = project_id
                        && self.board.insert_column(project_id, *index, name).is_some()
                    {
                        self.touch();
                    }
                    false
                }
            },
            Dialog::RenameColumn { id, name } => {
                match text_modal(
                    ctx,
                    p,
                    t().rename_list,
                    "",
                    t().list_name,
                    "",
                    name,
                    t().save,
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if let Some(project_id) = project_id
                            && self.board.rename_column(project_id, *id, name)
                        {
                            self.touch();
                        }
                        false
                    }
                }
            }
            Dialog::ListLimit { id, value } => {
                value.retain(|c| c.is_ascii_digit());
                match limit_modal(ctx, p, value) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        let limit = value.parse::<u32>().ok();
                        if let Some(project_id) = project_id
                            && self.board.set_limit(project_id, *id, limit)
                        {
                            self.touch();
                        }
                        false
                    }
                }
            }
            Dialog::DeleteProject { id } => {
                let name = self
                    .board
                    .projects
                    .get(id)
                    .map(|project| project.name.clone())
                    .unwrap_or_default();
                match confirm_modal(
                    ctx,
                    p,
                    t().delete_project_title,
                    &fill(t().delete_project_body, &[&name]),
                    t().delete_project,
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if self.board.remove_project(*id) {
                            self.composer = None;
                            self.list_composer = None;
                            self.filter.clear();
                            self.selected = None;
                            self.touch();
                        }
                        false
                    }
                }
            }
            Dialog::DeleteColumn { id } => {
                let (title, count) = self
                    .board
                    .active()
                    .and_then(|project| project.columns.get(id))
                    .map(|column| (column.title.clone(), column.card_ids.len()))
                    .unwrap_or_else(|| (t().list_fallback.to_owned(), 0));
                match confirm_modal(
                    ctx,
                    p,
                    t().delete_list_title,
                    &fill(t().delete_list_body, &[&title, &count]),
                    t().delete_list,
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if let Some(project_id) = project_id
                            && self.board.delete_column(project_id, *id)
                        {
                            self.touch();
                        }
                        false
                    }
                }
            }
        };
        if keep && matches!(self.dialog, Dialog::None) {
            self.dialog = dialog;
        }
    }

    pub(super) fn archive_modal(&mut self, ctx: &egui::Context) -> bool {
        let p = self.palette;
        let Some(project_id) = self.board.active_project_id else {
            return false;
        };
        let Some(project) = self.board.projects.get(&project_id) else {
            return false;
        };
        let query_id = Id::unique("archive-query");
        let mut query: String = ctx.data_mut(|data| data.get_temp(query_id).unwrap_or_default());
        let needle = crate::filter::fold(query.trim());
        let total = project.archived.len();
        let rows: Vec<(u64, String, String)> = project
            .archived
            .iter()
            .filter_map(|id| project.cards.get(id))
            .filter(|card| {
                needle.is_empty()
                    || crate::filter::fold(&card.title).contains(&needle)
                    || crate::filter::fold(&card.note).contains(&needle)
            })
            .map(|card| {
                let from = card
                    .archived_from
                    .and_then(|id| project.columns.get(&id))
                    .map(|column| fill(t().archived_from, &[&column.title]))
                    .unwrap_or_else(|| t().archived_from_deleted.to_owned());
                (card.id, card.title.clone(), from)
            })
            .collect();
        let mut keep = true;
        let mut restore = None;
        let mut delete = None;
        let response = egui::Modal::new(Id::unique("archive"))
            .frame(modal_frame(p, 24))
            .show(ctx, |ui| {
                ui.set_width(480.0);
                ui.label(RichText::new(t().archive).font(semibold(18.0)).color(p.ink));
                ui.label(
                    RichText::new(t().archive_hint)
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(10.0);
                if total > 0 {
                    let field = ui.add(
                        TextEdit::singleline(&mut query)
                            .hint_text(t().archive_search)
                            .desired_width(f32::INFINITY)
                            .margin(Margin::symmetric(10, 6)),
                    );
                    if ui.memory(|memory| memory.focused().is_none()) {
                        field.request_focus();
                    }
                    ui.add_space(8.0);
                }
                if total == 0 {
                    ui.label(RichText::new(t().archive_empty).color(p.text_secondary));
                } else if rows.is_empty() {
                    ui.label(RichText::new(t().archive_no_match).color(p.text_secondary));
                } else {
                    ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                        for (id, title, from) in &rows {
                            Frame::new()
                                .fill(p.chip)
                                .corner_radius(8)
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(title).color(p.ink));
                                            ui.label(
                                                RichText::new(from)
                                                    .size(12.0)
                                                    .color(p.text_secondary),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if quiet_button(ui, t().delete, p.danger).clicked()
                                                {
                                                    delete = Some(*id);
                                                }
                                                if outline_icon_button(
                                                    ui,
                                                    icons::RESTORE,
                                                    t().restore,
                                                    p,
                                                )
                                                .clicked()
                                                {
                                                    restore = Some(*id);
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });
                }
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if accent_button(ui, t().close, p).clicked() {
                        keep = false;
                    }
                });
            });
        if response.should_close() {
            keep = false;
        }
        if let Some(id) = restore
            && self.board.restore_card(project_id, id)
        {
            self.touch();
        }
        if let Some(id) = delete
            && self.board.delete_card(project_id, id)
        {
            self.touch();
        }
        // The search starts empty the next time the archive opens.
        ctx.data_mut(|data| {
            if keep {
                data.insert_temp(query_id, query);
            } else {
                data.remove::<String>(query_id);
            }
        });
        keep
    }
}
