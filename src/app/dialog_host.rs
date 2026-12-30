//! Shows whichever window is open: settings, a card, a confirmation…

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
                    } else if self.board.saved_searches.len() >= crate::model::MAX_SAVED_SEARCHES {
                        self.note(ctx, t().limit_reached);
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
                    } else {
                        self.note(ctx, t().limit_reached);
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
                    } else {
                        self.note(ctx, t().limit_reached);
                    }
                    false
                }
            },
            Dialog::Card(editor) => self.card_modal(ctx, editor),
            Dialog::NewProject { name, template } => self.new_project_modal(ctx, name, template),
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
            Dialog::NewQuickList { name } => match text_modal(
                ctx,
                p,
                t().new_quick_list,
                t().new_quick_list_hint,
                t().quick_list_name,
                "",
                name,
                t().create,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if let Some(id) = self.board.add_quick_list(name) {
                        self.touch();
                        self.show_list(id);
                    } else {
                        self.note(ctx, t().limit_reached);
                    }
                    false
                }
            },
            Dialog::RenameQuickList { id, name } => match text_modal(
                ctx,
                p,
                t().rename_quick_list,
                "",
                t().quick_list_name,
                "",
                name,
                t().save,
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if self.board.rename_quick_list(*id, name) {
                        self.touch();
                    }
                    false
                }
            },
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
}
