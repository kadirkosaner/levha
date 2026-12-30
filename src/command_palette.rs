//! The command palette (Ctrl+P): one search box for commands, projects and
//! cards from every project.

use eframe::egui::{
    self, Align2, Frame, Id, Key, Margin, Modifiers, RichText, ScrollArea, Sense, TextEdit, vec2,
};

use crate::app::{BoardMode, LevhaApp, View};
use crate::filter::fold;
use crate::i18n::{Lang, fill, t};
use crate::icons::{self, icon};
use crate::theme::ThemeId;
use crate::widgets::{overline, semibold};

#[derive(Default)]
pub(crate) struct PaletteState {
    pub query: String,
    pub selected: usize,
}

#[derive(Clone, Copy)]
pub(crate) enum Command {
    NewProject,
    ProjectSettings,
    QuickAdd,
    ExportCsv,
    Print,
    NewCard,
    Today,
    Archive,
    Settings,
    Shortcuts,
    ToggleSidebar,
    ToggleCompact,
    ImportTrello,
    ExportBoard,
    RestoreFile,
    Undo,
    Redo,
    Mode(BoardMode),
    SavedSearch(usize),
    Theme(ThemeId),
    Language(Lang),
    OpenProject(u64),
    NewList,
    OpenList(u64),
    OpenCard(u64, u64),
    ApplyCardTemplate(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Projects,
    Commands,
    Cards,
}

struct Entry {
    group: Group,
    glyph: &'static str,
    title: String,
    detail: String,
    command: Command,
}

const MAX_RESULTS: usize = 60;

impl LevhaApp {
    fn palette_entries(&self) -> Vec<Entry> {
        let s = t();
        let command = |glyph, title: &str, detail: &str, command| Entry {
            group: Group::Commands,
            glyph,
            title: title.to_owned(),
            detail: detail.to_owned(),
            command,
        };
        let mut entries = vec![
            command(icons::PLUS, s.cmd_new_card, "N", Command::NewCard),
            command(icons::PROJECT, s.new_project, "", Command::NewProject),
            command(icons::LIST_TODO, s.new_quick_list, "", Command::NewList),
            command(
                icons::SETTINGS,
                s.project_settings,
                "",
                Command::ProjectSettings,
            ),
            command(
                icons::PLUS,
                s.quick_add,
                "Ctrl+Alt+Space",
                Command::QuickAdd,
            ),
            command(icons::TABLE, s.csv_button, "", Command::ExportCsv),
            command(icons::PRINT, s.print, "", Command::Print),
            command(icons::TODAY, s.today, "", Command::Today),
            command(
                icons::BOARD,
                s.ribbon_board,
                "",
                Command::Mode(BoardMode::Lists),
            ),
            command(
                icons::CALENDAR,
                s.calendar,
                "",
                Command::Mode(BoardMode::Calendar),
            ),
            command(
                icons::TIMELINE,
                s.timeline,
                "",
                Command::Mode(BoardMode::Timeline),
            ),
            command(icons::TABLE, s.table, "", Command::Mode(BoardMode::Table)),
            command(
                icons::CHART,
                s.summary,
                "",
                Command::Mode(BoardMode::Summary),
            ),
            command(icons::ARCHIVE, s.archive, "", Command::Archive),
            command(
                icons::UNDO,
                s.undo_menu.split("  ").next().unwrap_or_default(),
                "Ctrl+Z",
                Command::Undo,
            ),
            command(
                icons::REDO,
                s.redo_menu.split("  ").next().unwrap_or_default(),
                "Ctrl+Y",
                Command::Redo,
            ),
            command(
                icons::SIDEBAR,
                s.cmd_toggle_sidebar,
                "Ctrl+B",
                Command::ToggleSidebar,
            ),
            command(
                icons::LAYOUT,
                s.cmd_toggle_compact,
                "",
                Command::ToggleCompact,
            ),
            command(icons::SETTINGS, s.settings, "Ctrl+,", Command::Settings),
            command(icons::DOWNLOAD, s.import_trello, "", Command::ImportTrello),
            command(icons::FILE, s.export_button, "", Command::ExportBoard),
            command(icons::RESTORE, s.restore_file, "", Command::RestoreFile),
            command(icons::KEYBOARD, s.shortcuts_title, "?", Command::Shortcuts),
        ];
        for theme in ThemeId::ALL {
            entries.push(command(
                icons::APPEARANCE,
                &fill(s.cmd_theme, &[&theme.label()]),
                "",
                Command::Theme(theme),
            ));
        }
        for language in Lang::ALL {
            entries.push(command(
                icons::LANGUAGES,
                &fill(s.cmd_language, &[&language.native_name()]),
                "",
                Command::Language(language),
            ));
        }
        for project in self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
        {
            entries.push(Entry {
                group: Group::Projects,
                glyph: icons::PROJECT,
                title: project.name.clone(),
                detail: fill(
                    s.board_meta,
                    &[
                        &project.column_order.len(),
                        &crate::model::Board::card_count(project),
                    ],
                ),
                command: Command::OpenProject(project.id),
            });
            for column in project
                .column_order
                .iter()
                .filter_map(|id| project.columns.get(id))
            {
                for card in column
                    .card_ids
                    .iter()
                    .filter_map(|id| project.cards.get(id))
                {
                    entries.push(Entry {
                        group: Group::Cards,
                        glyph: icons::CARD,
                        title: card.title.clone(),
                        detail: format!("{} · {}", project.name, column.title),
                        command: Command::OpenCard(project.id, card.id),
                    });
                }
            }
        }
        for list in &self.board.lists {
            entries.push(Entry {
                group: Group::Projects,
                glyph: icons::LIST_TODO,
                title: list.name.clone(),
                detail: s.lists.to_owned(),
                command: Command::OpenList(list.id),
            });
        }
        for (index, saved) in self.board.saved_searches.iter().enumerate() {
            entries.push(command(
                icons::BOOKMARK,
                &saved.name,
                &saved.query,
                Command::SavedSearch(index),
            ));
        }
        for (index, template) in self.board.card_templates.iter().enumerate() {
            entries.push(command(
                icons::BOOKMARK,
                &template.name,
                s.new_from_card_template,
                Command::ApplyCardTemplate(index),
            ));
        }
        entries
    }

    /// Returns false once the palette should close.
    pub(crate) fn palette_modal(&mut self, ctx: &egui::Context, state: &mut PaletteState) -> bool {
        let p = self.palette;
        let needles: Vec<String> = fold(&state.query)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        // With terms such as "label:urgent", only cards are searched, the
        // same way as in the board's search box.
        let query = crate::filter::Query::parse(&state.query);
        let advanced = !crate::filter::recognised_spans(&state.query).is_empty();
        let results: Vec<Entry> = self
            .palette_entries()
            .into_iter()
            .filter(|entry| {
                if advanced {
                    return match entry.command {
                        Command::OpenCard(project_id, card_id) => {
                            self.card_matches(&query, project_id, card_id)
                        }
                        _ => false,
                    };
                }
                if needles.is_empty() || query.is_empty() {
                    // Without a query, cards, themes and languages would
                    // flood the list.
                    return entry.group != Group::Cards
                        && !matches!(entry.command, Command::Theme(_) | Command::Language(_));
                }
                let haystack = fold(&format!("{} {}", entry.title, entry.detail));
                needles.iter().all(|needle| haystack.contains(needle))
            })
            .collect();
        // Projects, then commands, then cards, each under one heading, before
        // the cut-off, so a long list of cards can't push projects out.
        let mut results = results;
        results.sort_by_key(|entry| entry.group as u8);
        results.truncate(MAX_RESULTS);
        if state.selected >= results.len() {
            state.selected = results.len().saturating_sub(1);
        }

        // Keys are read before the text field so it doesn't act on them too.
        let (down, up, enter) = ctx.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::ArrowDown),
                input.consume_key(Modifiers::NONE, Key::ArrowUp),
                input.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        if down && !results.is_empty() {
            state.selected = (state.selected + 1) % results.len();
        }
        if up && !results.is_empty() {
            state.selected = (state.selected + results.len() - 1) % results.len();
        }
        let mut run = if enter {
            results.get(state.selected).map(|entry| entry.command)
        } else {
            None
        };

        let mut typed = false;
        let id = Id::unique("command-palette");
        let response = egui::Modal::new(id)
            .area(egui::Modal::default_area(id).anchor(Align2::CENTER_TOP, vec2(0.0, 90.0)))
            .frame(crate::widgets::modal_frame(p, 0))
            .show(ctx, |ui| {
                ui.set_width(620.0);
                Frame::new()
                    .inner_margin(Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(icon(icons::SEARCH, 17.0, p.text_secondary));
                            let edit = ui.add(
                                TextEdit::singleline(&mut state.query)
                                    .id_salt("palette-query")
                                    .hint_text(t().palette_hint)
                                    .frame(Frame::NONE)
                                    .font(egui::FontId::proportional(15.0))
                                    .desired_width(f32::INFINITY),
                            );
                            edit.request_focus();
                            typed = edit.changed();
                            if typed {
                                state.selected = 0;
                            }
                        });
                    });
                let top = ui.cursor().top();
                ui.painter()
                    .hline(ui.max_rect().x_range(), top, egui::Stroke::new(1.0, p.line));
                Frame::new()
                    .inner_margin(Margin::symmetric(8, 8))
                    .show(ui, |ui| {
                        ScrollArea::vertical()
                            .max_height(380.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                if results.is_empty() {
                                    ui.add_space(10.0);
                                    ui.horizontal(|ui| {
                                        ui.add_space(10.0);
                                        ui.label(
                                            RichText::new(t().palette_empty)
                                                .color(p.text_secondary),
                                        );
                                    });
                                    ui.add_space(10.0);
                                }
                                let mut last_group = None;
                                for (index, entry) in results.iter().enumerate() {
                                    if last_group != Some(entry.group) {
                                        last_group = Some(entry.group);
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            ui.add_space(10.0);
                                            overline(
                                                ui,
                                                match entry.group {
                                                    Group::Commands => t().palette_commands,
                                                    Group::Projects => t().projects,
                                                    Group::Cards => t().palette_cards,
                                                },
                                                p,
                                            );
                                        });
                                        ui.add_space(2.0);
                                    }
                                    let selected = index == state.selected;
                                    let row = result_row(ui, entry, selected, p);
                                    if selected && (down || up || typed) {
                                        row.scroll_to_me(None);
                                    }
                                    if row.hovered()
                                        && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                                    {
                                        state.selected = index;
                                    }
                                    if row.clicked() {
                                        run = Some(entry.command);
                                    }
                                }
                            });
                    });
                let top = ui.cursor().top();
                ui.painter()
                    .hline(ui.max_rect().x_range(), top, egui::Stroke::new(1.0, p.line));
                Frame::new()
                    .inner_margin(Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(t().palette_footer)
                                .size(11.5)
                                .color(p.text_tertiary),
                        );
                    });
            });

        if let Some(command) = run {
            self.run_command(ctx, command);
            return false;
        }
        !response.should_close()
    }

    fn card_matches(&self, query: &crate::filter::Query, project_id: u64, card_id: u64) -> bool {
        let Some(project) = self.board.projects.get(&project_id) else {
            return false;
        };
        let (Some(card), Some(column)) = (
            project.cards.get(&card_id),
            project
                .column_of(card_id)
                .and_then(|id| project.columns.get(&id)),
        ) else {
            return false;
        };
        query.matches(
            card,
            self.today,
            crate::filter::Context {
                labels: &project.labels,
                list: &column.title,
            },
        )
    }

    pub(crate) fn run_command(&mut self, ctx: &egui::Context, command: Command) {
        match command {
            Command::NewProject => self.open_new_project(),
            Command::ProjectSettings => {
                if let Some(id) = self.board.active_project_id {
                    self.open_project_settings(id);
                }
            }
            Command::QuickAdd => self.open_quick_add(false),
            Command::ExportCsv => self.start_csv_export(ctx),
            Command::Print => {
                if let Some(id) = self.board.active_project_id {
                    self.print_project(ctx, id);
                }
            }
            Command::NewCard => self.start_new_card(),
            Command::Today => self.show_today(),
            Command::Archive => self.open_archive(),
            Command::Settings => self.open_settings(),
            Command::Shortcuts => self.open_shortcuts(),
            Command::ToggleSidebar => self.toggle_sidebar(),
            Command::ImportTrello => self.start_import(ctx),
            Command::ExportBoard => self.start_export(ctx),
            Command::RestoreFile => {
                let _ = self.start_restore_file(ctx);
            }
            Command::ToggleCompact => {
                self.prefs.compact = !self.prefs.compact;
                self.touch();
            }
            Command::Undo => self.undo(ctx),
            Command::Redo => self.redo(ctx),
            Command::Mode(mode) => {
                self.view = View::Board;
                self.board_mode = mode;
                self.picked.clear();
            }
            Command::SavedSearch(index) => {
                if let Some(saved) = self.board.saved_searches.get(index) {
                    self.view = View::Board;
                    // The summary has nothing to search.
                    if self.board_mode == BoardMode::Summary {
                        self.board_mode = BoardMode::Lists;
                    }
                    self.filter.clear();
                    self.filter.text = saved.query.clone();
                }
            }
            Command::Theme(theme) => self.set_theme(ctx, theme),
            Command::Language(language) => self.set_language(ctx, language),
            Command::OpenProject(id) => self.open_project(id),
            Command::NewList => self.open_new_list(),
            Command::OpenList(id) => self.show_list(id),
            Command::OpenCard(project_id, card_id) => {
                self.open_project(project_id);
                self.open_card(card_id);
            }
            Command::ApplyCardTemplate(index) => self.apply_card_template(ctx, index, None),
        }
    }
}

fn result_row(
    ui: &mut egui::Ui,
    entry: &Entry,
    selected: bool,
    p: crate::theme::Palette,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 6.0, p.hover);
    }
    let painter = ui.painter();
    let left = rect.left() + 12.0;
    painter.text(
        egui::pos2(left + 8.0, rect.center().y),
        Align2::CENTER_CENTER,
        entry.glyph,
        icons::font(15.0),
        if selected { p.ink } else { p.text_secondary },
    );
    let title_font = if selected {
        semibold(13.5)
    } else {
        egui::FontId::proportional(13.5)
    };
    let detail = crate::widgets::one_line(
        painter,
        &entry.detail,
        egui::FontId::proportional(12.0),
        p.text_tertiary,
        rect.width() * 0.45,
    );
    let detail_x = rect.right() - 12.0 - detail.size().x;
    let title_room = (detail_x - (left + 28.0) - 12.0).max(40.0);
    let title = crate::widgets::one_line(painter, &entry.title, title_font, p.ink, title_room);
    painter.galley(
        egui::pos2(left + 28.0, rect.center().y - title.size().y / 2.0),
        title,
        p.ink,
    );
    painter.galley(
        egui::pos2(detail_x, rect.center().y - detail.size().y / 2.0),
        detail,
        p.text_tertiary,
    );
    response
}
