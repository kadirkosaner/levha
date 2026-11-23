use std::sync::Arc;

use chrono::{Datelike, NaiveDate};
use eframe::egui::{
    self, Align, Button, Color32, FontData, FontDefinitions, FontFamily, Frame, Id, Key,
    KeyboardShortcut, Layout, Margin, Modifiers, PopupCloseBehavior, Pos2, Rect, RichText,
    ScrollArea, Sense, Shape, Stroke, TextEdit, UiBuilder, pos2, vec2,
};

use crate::filter::Filter;
use crate::history::History;
use crate::i18n::{self, Lang, fill, t};
use crate::model::{
    BACKGROUND_COUNT, Board, Card, DueState, Label, MAX_COLUMNS, format_day, format_long,
};
use crate::store::{self, now_unix};
use crate::theme::{Palette, ThemeId, label_color, mix};
use crate::widgets::{
    accent_button, brand, card_badges, count_pill, danger_button, danger_menu_item, due_colors,
    due_icon, ground_swatch, has_badges, label_chip, medium, modal_frame, outline_button,
    overflow_menu, overline, quiet_button, quiet_icon, semibold, top_rounded,
};

const SIDEBAR_WIDTH: f32 = 240.0;
const LIST_WIDTH: f32 = 272.0;
const LIST_INNER: f32 = LIST_WIDTH - 16.0;
const COLLAPSED_WIDTH: f32 = 40.0;

const FIND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
const REDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
const REDO_SHIFT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const SIDEBAR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::B);

#[derive(Clone, Copy)]
struct CardDrag {
    card_id: u64,
}

/// Where a dragged card would land: a list and a position in it,
/// counted without the dragged card. Kept between frames in egui memory.
#[derive(Clone, Copy, PartialEq)]
struct DropSlot {
    column_id: u64,
    index: usize,
    height: f32,
}

struct Composer {
    column_id: u64,
    title: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Board,
    Today,
}

/// The open card window keeps an editable copy of the card.
/// Every change is written back to the board as it happens.
pub(crate) struct CardEditor {
    pub id: u64,
    pub draft: Card,
    pub new_item: String,
    pub show_checklist: bool,
    pub focus_new_item: bool,
    pub month: NaiveDate,
    pub label_edit: Option<LabelEdit>,
    pub confirm_delete: bool,
}

impl CardEditor {
    fn new(card: Card, today: NaiveDate) -> Self {
        let month = card.due.unwrap_or(today).with_day(1).unwrap_or(today);
        Self {
            id: card.id,
            show_checklist: !card.checklist.is_empty(),
            draft: card,
            new_item: String::new(),
            focus_new_item: false,
            month,
            label_edit: None,
            confirm_delete: false,
        }
    }
}

pub(crate) struct LabelEdit {
    pub id: Option<u64>,
    pub name: String,
    pub color: u8,
}

pub(crate) enum Dialog {
    None,
    NewProject { name: String },
    RenameProject { id: u64, name: String },
    NewColumn { index: usize, name: String },
    RenameColumn { id: u64, name: String },
    ListLimit { id: u64, value: String },
    Card(Box<CardEditor>),
    DeleteProject { id: u64 },
    DeleteColumn { id: u64 },
    Archive,
    Shortcuts,
    Settings,
}

enum BoardAction {
    InsertColumn(usize),
    RenameColumn(u64, String),
    DeleteColumn(u64),
    ShiftColumn(u64, i32),
    Collapse(u64, bool),
    Limit(u64),
    ArchiveAll(u64),
    PlaceCard(u64, u64, usize),
    OpenCard(u64),
}

enum Outcome {
    Open,
    Close,
    Confirm,
}

struct TodayItem {
    project_id: u64,
    project: String,
    column: String,
    card: Card,
    state: DueState,
}

pub struct LevhaApp {
    pub(crate) board: Board,
    path: std::path::PathBuf,
    theme: ThemeId,
    compact: bool,
    language: Option<Lang>,
    pub(crate) palette: Palette,
    dirty: bool,
    history: History,
    /// The board as last written to disk, to record undo steps against.
    saved_board: Board,
    dialog: Dialog,
    view: View,
    composer: Option<Composer>,
    list_composer: Option<String>,
    filter: Filter,
    focus_search: bool,
    selected: Option<u64>,
    sidebar_hidden: bool,
    notice: Option<(String, f64)>,
    pub(crate) today: NaiveDate,
}

impl LevhaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let path = store::data_path().join("levha.json");
        let today = chrono::Local::now().date_naive();
        // A copy a day, before anything is written.
        let _ = store::daily_backup(&path, today);
        // The computer's language until the person picks one. Set before loading,
        // so a first-run sample board is written in it.
        i18n::set(Lang::from_system());
        let loaded = store::load(&path);
        if let Some(language) = loaded.language {
            i18n::set(language);
        }
        let palette = loaded.theme.palette();
        palette.apply(&cc.egui_ctx);
        // The notice stays up for the first minute when the save file had to be set aside.
        let notice = loaded
            .backup
            .map(|backup| (fill(t().save_file_unreadable, &[&backup.display()]), 60.0));
        Self {
            saved_board: loaded.board.clone(),
            board: loaded.board,
            path,
            theme: loaded.theme,
            compact: loaded.compact,
            language: loaded.language,
            palette,
            dirty: !loaded.from_disk,
            history: History::new(),
            dialog: Dialog::None,
            view: View::Board,
            composer: None,
            list_composer: None,
            filter: Filter::default(),
            focus_search: false,
            selected: None,
            sidebar_hidden: false,
            notice,
            today,
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, theme: ThemeId) {
        if self.theme == theme {
            return;
        }
        self.theme = theme;
        self.palette = theme.palette();
        self.palette.apply(ctx);
        self.touch();
    }

    fn set_language(&mut self, language: Lang) {
        if self.language == Some(language) && i18n::current() == language {
            return;
        }
        i18n::set(language);
        self.language = Some(language);
        self.touch();
    }

    pub(crate) fn touch(&mut self) {
        self.dirty = true;
    }

    fn note(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.notice = Some((text.into(), ctx.input(|input| input.time) + 4.0));
    }

    fn undo(&mut self, ctx: &egui::Context) {
        if self.history.undo(&mut self.board) {
            self.after_history_step();
        } else {
            self.note(ctx, t().nothing_to_undo);
        }
    }

    fn redo(&mut self, ctx: &egui::Context) {
        if self.history.redo(&mut self.board) {
            self.after_history_step();
        } else {
            self.note(ctx, t().nothing_to_redo);
        }
    }

    fn after_history_step(&mut self) {
        // The restored board is written as is; it is not a new undo step.
        self.saved_board = self.board.clone();
        self.dirty = true;
        self.composer = None;
        if self
            .selected
            .is_some_and(|id| self.board.active().and_then(|p| p.column_of(id)).is_none())
        {
            self.selected = None;
        }
    }
}

impl eframe::App for LevhaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.today = chrono::Local::now().date_naive();
        if let Some((_, until)) = self.notice
            && ctx.input(|input| input.time) > until
        {
            self.notice = None;
        }
        if matches!(self.dialog, Dialog::None) {
            self.keyboard(&ctx);
        }

        if !self.sidebar_hidden {
            self.side_panel(ui);
        }
        match self.view {
            View::Board => self.board_panel(ui),
            View::Today => self.today_panel(ui),
        }
        self.show_dialog(&ctx);

        if self.dirty {
            if self.board != self.saved_board {
                let now = ctx.input(|input| input.time);
                self.history.record(&self.saved_board, now);
                self.saved_board = self.board.clone();
            }
            let prefs = store::Prefs {
                theme: self.theme,
                compact: self.compact,
                language: self.language,
            };
            if store::save(&self.path, &self.board, prefs).is_err() {
                self.note(&ctx, t().save_failed);
            }
            self.dirty = false;
        }
    }
}

impl LevhaApp {
    /// Shortcuts that work while no window is open. Single keys and arrows only
    /// act when no text field has the keyboard.
    fn keyboard(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let (find, redo, undo, sidebar) = ctx.input_mut(|input| {
            (
                input.consume_shortcut(&FIND),
                input.consume_shortcut(&REDO) || input.consume_shortcut(&REDO_SHIFT),
                !typing && input.consume_shortcut(&UNDO),
                input.consume_shortcut(&SIDEBAR),
            )
        });
        if find {
            self.view = View::Board;
            self.focus_search = true;
        }
        if undo {
            self.undo(ctx);
        }
        if redo && !typing {
            self.redo(ctx);
        }
        if sidebar {
            self.sidebar_hidden = !self.sidebar_hidden;
        }
        if ctx.input(|input| input.key_pressed(Key::Escape)) {
            self.composer = None;
            self.list_composer = None;
            if !typing {
                self.selected = None;
            }
        }
        if typing || self.view != View::Board {
            return;
        }
        let help = ctx.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Text(text) if text == "?"))
        });
        if help {
            self.dialog = Dialog::Shortcuts;
            return;
        }
        let pressed = |key: Key, modifiers: Modifiers| {
            ctx.input_mut(|input| input.consume_key(modifiers, key))
        };
        if pressed(Key::N, Modifiers::NONE) {
            let column = self
                .selected
                .and_then(|id| self.board.active().and_then(|p| p.column_of(id)))
                .or_else(|| self.visible_columns().first().map(|(id, _)| *id));
            if let Some(column_id) = column {
                self.list_composer = None;
                self.composer = Some(Composer {
                    column_id,
                    title: String::new(),
                });
            }
            return;
        }
        let ctrl = Modifiers::COMMAND;
        for (key, dx, dy) in [
            (Key::ArrowUp, 0, -1),
            (Key::ArrowDown, 0, 1),
            (Key::ArrowLeft, -1, 0),
            (Key::ArrowRight, 1, 0),
        ] {
            if pressed(key, ctrl) {
                self.move_selected(dx, dy);
            } else if pressed(key, Modifiers::NONE) {
                self.step_selection(dx, dy);
            }
        }
        if let Some(card_id) = self.selected {
            if pressed(Key::Enter, Modifiers::NONE) {
                self.open_card(card_id);
            } else if pressed(Key::Delete, Modifiers::NONE) {
                let next = self.neighbour_of(card_id);
                if let Some(project_id) = self.board.active_project_id
                    && self.board.archive_card(project_id, card_id)
                {
                    self.selected = next;
                    self.touch();
                    self.note(ctx, t().card_archived);
                }
            }
        }
    }

    /// Open, non-collapsed lists of the active project with their cards.
    fn visible_columns(&self) -> Vec<(u64, Vec<u64>)> {
        let Some(project) = self.board.active() else {
            return Vec::new();
        };
        project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .filter(|column| !column.collapsed)
            .map(|column| (column.id, column.card_ids.clone()))
            .collect()
    }

    fn position_of(&self, card_id: u64) -> Option<(usize, usize)> {
        self.visible_columns()
            .iter()
            .enumerate()
            .find_map(|(x, (_, cards))| cards.iter().position(|id| *id == card_id).map(|y| (x, y)))
    }

    fn step_selection(&mut self, dx: i32, dy: i32) {
        let columns = self.visible_columns();
        let Some((x, y)) = self.selected.and_then(|id| self.position_of(id)) else {
            self.selected = columns.iter().find_map(|(_, cards)| cards.first().copied());
            return;
        };
        if dy != 0 {
            let cards = &columns[x].1;
            let y = (y as i32 + dy).clamp(0, cards.len() as i32 - 1) as usize;
            self.selected = Some(cards[y]);
            return;
        }
        // Sideways: the next list that has cards, at the closest height.
        let mut next = x as i32 + dx;
        while next >= 0 && (next as usize) < columns.len() {
            let cards = &columns[next as usize].1;
            if !cards.is_empty() {
                self.selected = Some(cards[y.min(cards.len() - 1)]);
                return;
            }
            next += dx;
        }
    }

    fn move_selected(&mut self, dx: i32, dy: i32) {
        let Some(card_id) = self.selected else {
            return;
        };
        let Some(project_id) = self.board.active_project_id else {
            return;
        };
        let columns = self.visible_columns();
        let Some((x, y)) = self.position_of(card_id) else {
            return;
        };
        let moved = if dy != 0 {
            let target = (y as i32 + dy).max(0) as usize;
            self.board
                .place_card(project_id, card_id, columns[x].0, target)
        } else {
            let next = x as i32 + dx;
            if next < 0 || next as usize >= columns.len() {
                return;
            }
            self.board
                .place_card(project_id, card_id, columns[next as usize].0, y)
        };
        if moved {
            self.touch();
        }
    }

    fn neighbour_of(&self, card_id: u64) -> Option<u64> {
        let columns = self.visible_columns();
        let (x, y) = self.position_of(card_id)?;
        let cards = &columns[x].1;
        cards
            .get(y + 1)
            .or_else(|| y.checked_sub(1).and_then(|y| cards.get(y)))
            .copied()
    }

    fn open_card(&mut self, card_id: u64) {
        let card = self
            .board
            .active()
            .and_then(|project| project.cards.get(&card_id))
            .cloned();
        if let Some(card) = card {
            self.composer = None;
            self.selected = Some(card_id);
            self.dialog = Dialog::Card(Box::new(CardEditor::new(card, self.today)));
        }
    }

    fn today_items(&self) -> Vec<TodayItem> {
        let mut items = Vec::new();
        for project in self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
        {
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
                    if let Some(state @ (DueState::Overdue | DueState::Soon)) =
                        card.due_state(self.today)
                    {
                        items.push(TodayItem {
                            project_id: project.id,
                            project: project.name.clone(),
                            column: column.title.clone(),
                            card: card.clone(),
                            state,
                        });
                    }
                }
            }
        }
        items.sort_by_key(|item| item.card.due);
        items
    }
}

impl LevhaApp {
    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        egui::Panel::left("projects")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.line))
                    .inner_margin(Margin::symmetric(12, 14)),
            )
            .show(ui, |ui| self.side_panel_contents(ui));
    }

    fn side_panel_contents(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        brand(ui, p);
        ui.add_space(14.0);

        let due_count = self.today_items().len();
        let today_active = self.view == View::Today;
        let today = Frame::new()
            .fill(if today_active {
                p.sidebar_active
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if today_active && !p.dark {
                Stroke::new(1.0, p.line)
            } else {
                Stroke::NONE
            })
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    let width = ui.available_width();
                    let mut button = Button::new(
                        RichText::new(format!("🕒  {}", t().today))
                            .size(13.0)
                            .color(p.ink),
                    )
                    .frame(false)
                    .min_size(vec2(width, 28.0));
                    if due_count > 0 {
                        button = button.right_text(
                            RichText::new(due_count.to_string())
                                .font(semibold(11.0))
                                .color(p.danger),
                        );
                    }
                    ui.add(button).on_hover_text(t().today_hint).clicked()
                })
                .inner
            });
        if today.inner {
            self.view = View::Today;
            self.selected = None;
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, t().projects, p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if quiet_icon(ui, "+", p)
                    .on_hover_text(t().new_project)
                    .clicked()
                {
                    self.dialog = Dialog::NewProject {
                        name: String::new(),
                    };
                }
            });
        });
        ui.add_space(2.0);
        let projects: Vec<(u64, String, usize, bool)> = self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
            .map(|project| {
                (
                    project.id,
                    project.name.clone(),
                    Board::card_count(project),
                    self.view == View::Board && self.board.active_project_id == Some(project.id),
                )
            })
            .collect();
        let footer = 44.0;
        let list_height = (ui.available_height() - footer).max(48.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), list_height),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_min_height(list_height);
                ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if projects.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            ui.label(RichText::new(t().no_projects).color(p.text_secondary));
                        });
                    }
                    for (id, name, count, active) in projects {
                        self.project_row(ui, id, &name, count, active);
                    }
                });
            },
        );
        let settings = Button::new(RichText::new(t().appearance_button).color(p.text_secondary))
            .frame_when_inactive(false)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(ui.available_width(), 32.0));
        if ui.add(settings).clicked() {
            self.dialog = Dialog::Settings;
        }
    }

    fn project_row(&mut self, ui: &mut egui::Ui, id: u64, name: &str, count: usize, active: bool) {
        let p = self.palette;
        let hover_id = Id::unique(("project-row-hover", id));
        let hovered = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hover_id))
            .unwrap_or(false);
        let row = Frame::new()
            .fill(if active {
                p.sidebar_active
            } else if hovered {
                p.hover
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if active && !p.dark {
                Stroke::new(1.0, p.line)
            } else {
                Stroke::NONE
            })
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 2));
        let response = row
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 28.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 4.0, project_color(id));
                    let name_width = (ui.available_width() - 32.0).max(40.0);
                    let text = if active {
                        RichText::new(name).font(medium(13.0)).color(p.ink)
                    } else {
                        RichText::new(name).size(13.0).color(p.ink)
                    };
                    let button = Button::new(text)
                        .right_text(
                            RichText::new(count.to_string())
                                .size(12.0)
                                .color(p.text_tertiary),
                        )
                        .truncate()
                        .frame(false)
                        .min_size(vec2(name_width, 28.0));
                    let clicked = ui
                        .allocate_ui(vec2(name_width, 28.0), |ui| {
                            ui.set_max_width(name_width);
                            ui.add(button).on_hover_text(name).clicked()
                        })
                        .inner;
                    if clicked {
                        self.open_project(id);
                    }
                    if active || hovered {
                        overflow_menu(ui, p, |ui| {
                            if ui.button(t().rename).clicked() {
                                self.dialog = Dialog::RenameProject {
                                    id,
                                    name: name.to_owned(),
                                };
                                ui.close();
                            }
                            ui.separator();
                            if danger_menu_item(ui, t().delete_project_menu, p).clicked() {
                                self.dialog = Dialog::DeleteProject { id };
                                ui.close();
                            }
                        });
                    }
                });
            })
            .response;
        let now_hovered = ui.rect_contains_pointer(response.rect);
        ui.ctx().data_mut(|d| d.insert_temp(hover_id, now_hovered));
    }

    fn open_project(&mut self, id: u64) {
        if self.board.active_project_id != Some(id) {
            self.filter.clear();
            self.selected = None;
        }
        self.board.active_project_id = Some(id);
        self.view = View::Board;
        self.composer = None;
        self.list_composer = None;
    }

    fn board_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let ground = self
            .board
            .active()
            .map(|project| project.ground)
            .unwrap_or(0);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.background(ground))
                    .inner_margin(Margin {
                        left: 24,
                        right: 0,
                        top: 12,
                        bottom: 12,
                    }),
            )
            .show(ui, |ui| {
                let Some(project_id) = self.board.active_project_id else {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                };
                if !self.board.projects.contains_key(&project_id) {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                }
                self.project_header(ui, project_id);
                self.notice_strip(ui);
                self.columns(ui, project_id);
            });
    }

    fn notice_strip(&self, ui: &mut egui::Ui) {
        let p = self.palette;
        if let Some((text, _)) = &self.notice {
            Frame::new()
                .fill(p.chip)
                .corner_radius(6)
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.label(RichText::new(text).size(12.0).color(p.ink));
                });
            ui.add_space(6.0);
        }
    }

    fn sidebar_toggle(&mut self, ui: &mut egui::Ui) {
        if self.sidebar_hidden
            && quiet_icon(ui, "☰", self.palette)
                .on_hover_text(t().show_sidebar)
                .clicked()
        {
            self.sidebar_hidden = false;
        }
    }

    fn project_header(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let name = project.name.clone();
        let column_count = project.column_order.len();
        let cards = Board::card_count(project);
        let archived = project.archived.len();
        let sample = project.sample;
        let current_ground = project.ground;
        let labels = project.labels.clone();
        let mut chosen_ground = None;
        ui.horizontal(|ui| {
            ui.set_height(40.0);
            self.sidebar_toggle(ui);
            let title = Button::new(RichText::new(&name).font(semibold(18.0)).color(p.ink))
                .frame(false)
                .truncate();
            if ui.add(title).on_hover_text(t().rename_hint).clicked() {
                self.dialog = Dialog::RenameProject {
                    id: project_id,
                    name: name.clone(),
                };
            }
            ui.label(
                RichText::new(fill(t().board_meta, &[&column_count, &cards]))
                    .size(12.0)
                    .color(p.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(24.0);
                overflow_menu(ui, p, |ui| {
                    if ui.button(t().rename).clicked() {
                        self.dialog = Dialog::RenameProject {
                            id: project_id,
                            name: name.clone(),
                        };
                        ui.close();
                    }
                    if ui.button(fill(t().archive_count, &[&archived])).clicked() {
                        self.dialog = Dialog::Archive;
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.history.can_undo(), Button::new(t().undo_menu))
                        .clicked()
                    {
                        self.undo(ui.ctx());
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.history.can_redo(), Button::new(t().redo_menu))
                        .clicked()
                    {
                        self.redo(ui.ctx());
                        ui.close();
                    }
                    if ui.button(t().shortcuts_menu).clicked() {
                        self.dialog = Dialog::Shortcuts;
                        ui.close();
                    }
                    ui.separator();
                    if danger_menu_item(ui, t().delete_project_menu, p).clicked() {
                        self.dialog = Dialog::DeleteProject { id: project_id };
                        ui.close();
                    }
                });

                let ground_button = outline_button(ui, t().ground, p);
                egui::Popup::from_toggle_button_response(&ground_button)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .show(|ui| {
                        overline(ui, t().board_ground, p);
                        ui.horizontal(|ui| {
                            for index in 0..BACKGROUND_COUNT {
                                if ground_swatch(
                                    ui,
                                    index,
                                    p,
                                    vec2(52.0, 36.0),
                                    index == current_ground,
                                )
                                .clicked()
                                {
                                    chosen_ground = Some(index);
                                }
                            }
                        });
                    });

                let choices = self.filter.choice_count();
                let filter_text = if choices > 0 {
                    fill(t().filter_count, &[&choices])
                } else {
                    t().filter.to_owned()
                };
                let filter_button = outline_button(ui, &filter_text, p);
                egui::Popup::from_toggle_button_response(&filter_button)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .width(240.0)
                    .show(|ui| self.filter_popup(ui, &labels));

                let search_width = if self.filter.text.is_empty() {
                    200.0
                } else {
                    240.0
                };
                let search = ui.add(
                    TextEdit::singleline(&mut self.filter.text)
                        .id_salt("board-search")
                        .hint_text(t().search_hint)
                        .desired_width(search_width)
                        .margin(Margin::symmetric(10, 6)),
                );
                if self.focus_search {
                    search.request_focus();
                    self.focus_search = false;
                }
            });
        });
        if let Some(index) = chosen_ground
            && self.board.set_ground(project_id, index)
        {
            self.touch();
        }
        if sample {
            ui.add_space(2.0);
            let mut dismiss = false;
            Frame::new()
                .fill(p.chip)
                .corner_radius(6)
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(t().sample_tip)
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        dismiss = ui
                            .add(
                                Button::new(
                                    RichText::new(t().got_it)
                                        .font(medium(12.0))
                                        .underline()
                                        .color(p.ink),
                                )
                                .frame(false),
                            )
                            .clicked();
                    });
                });
            if dismiss && self.board.dismiss_sample(project_id) {
                self.touch();
            }
        }
        ui.add_space(12.0);
    }

    fn filter_popup(&mut self, ui: &mut egui::Ui, labels: &[Label]) {
        let p = self.palette;
        ui.set_width(240.0);
        overline(ui, t().label, p);
        for label in labels {
            ui.horizontal(|ui| {
                let mut on = self.filter.labels.contains(&label.id);
                let was = on;
                ui.checkbox(&mut on, "");
                if label_chip(ui, label, p, false, None, Sense::click()).clicked() {
                    on = !on;
                }
                if on != was {
                    if on {
                        self.filter.labels.push(label.id);
                    } else {
                        self.filter.labels.retain(|id| *id != label.id);
                    }
                }
            });
        }
        ui.add_space(4.0);
        overline(ui, t().due_date, p);
        let due = &mut self.filter.due;
        ui.radio_value(due, None, t().all);
        ui.radio_value(due, Some(DueState::Overdue), t().overdue_cards);
        ui.radio_value(due, Some(DueState::Soon), t().due_today_or_tomorrow);
        ui.radio_value(due, Some(DueState::Done), t().done_cards);
        ui.add_space(4.0);
        if self.filter.is_active() && quiet_button(ui, t().clear_filter, p.text_secondary).clicked()
        {
            self.filter.clear();
        }
    }

    fn columns(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let project = &self.board.projects[&project_id];
        let labels = project.labels.clone();
        let order = project.column_order.clone();
        let views: Vec<ColumnView> = order
            .iter()
            .enumerate()
            .filter_map(|(index, column_id)| {
                let column = project.columns.get(column_id)?;
                let cards = column
                    .card_ids
                    .iter()
                    .filter_map(|card_id| project.cards.get(card_id))
                    .cloned()
                    .collect();
                Some(ColumnView {
                    id: column.id,
                    title: column.title.clone(),
                    index,
                    cards,
                    collapsed: column.collapsed,
                    limit: column.limit,
                    over_limit: column.over_limit(),
                    can_move_left: index > 0,
                    can_move_right: index + 1 < order.len(),
                    can_delete: order.len() > 1,
                })
            })
            .collect();

        let slot_id = Id::unique("drop-slot");
        let dragging =
            egui::DragAndDrop::payload::<CardDrag>(ui.ctx()).map(|payload| payload.card_id);
        let slot: Option<DropSlot> = if dragging.is_some() {
            ui.ctx().data(|d| d.get_temp(slot_id)).flatten()
        } else {
            None
        };
        let mut next_slot = None;
        let mut actions = Vec::new();
        let height = ui.available_height().max(240.0);
        ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    for column in &views {
                        if column.collapsed {
                            self.collapsed_column_ui(ui, column, &mut actions);
                        } else {
                            let drag = DragState {
                                dragging,
                                slot: slot.filter(|slot| slot.column_id == column.id),
                            };
                            self.column_ui(
                                ui,
                                column,
                                &labels,
                                height,
                                drag,
                                &mut next_slot,
                                &mut actions,
                            );
                        }
                    }
                    self.add_list_ui(ui, project_id, views.len());
                    ui.add_space(8.0);
                });
            });
        ui.ctx()
            .data_mut(|d| d.insert_temp::<Option<DropSlot>>(slot_id, next_slot));

        for action in actions {
            match action {
                BoardAction::InsertColumn(index) => {
                    if order.len() >= MAX_COLUMNS {
                        self.note(ui.ctx(), t().too_many_lists);
                    } else {
                        self.dialog = Dialog::NewColumn {
                            index,
                            name: String::new(),
                        };
                    }
                }
                BoardAction::RenameColumn(id, name) => {
                    self.dialog = Dialog::RenameColumn { id, name };
                }
                BoardAction::DeleteColumn(id) => self.dialog = Dialog::DeleteColumn { id },
                BoardAction::ShiftColumn(id, direction) => {
                    if self.board.shift_column(project_id, id, direction) {
                        self.touch();
                    }
                }
                BoardAction::Collapse(id, collapsed) => {
                    if self.board.set_collapsed(project_id, id, collapsed) {
                        self.touch();
                    }
                }
                BoardAction::Limit(id) => {
                    let current = self.board.projects[&project_id]
                        .columns
                        .get(&id)
                        .and_then(|column| column.limit)
                        .map(|limit| limit.to_string())
                        .unwrap_or_default();
                    self.dialog = Dialog::ListLimit { id, value: current };
                }
                BoardAction::ArchiveAll(id) => {
                    let count = self.board.archive_column_cards(project_id, id);
                    if count > 0 {
                        self.touch();
                        self.note(ui.ctx(), fill(t().cards_archived, &[&count]));
                    }
                }
                BoardAction::PlaceCard(card_id, to_column, index) => {
                    if self.board.place_card(project_id, card_id, to_column, index) {
                        self.touch();
                    }
                    self.selected = Some(card_id);
                }
                BoardAction::OpenCard(card_id) => self.open_card(card_id),
            }
        }
    }

    /// A folded list: a narrow strip with the title on its side.
    /// Clicking opens it again; a card dropped on it goes to the end.
    fn collapsed_column_ui(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        let height = ui.available_height().min(320.0);
        let (rect, response) =
            ui.allocate_exact_size(vec2(COLLAPSED_WIDTH, height), Sense::click());
        let dropping = response.dnd_hover_payload::<CardDrag>().is_some();
        let fill = if response.hovered() || dropping {
            mix(p.column, p.ink, 0.05)
        } else {
            p.column
        };
        ui.painter().rect_filled(rect, 12.0, fill);
        if dropping {
            ui.painter().rect_stroke(
                rect,
                12.0,
                Stroke::new(1.5, p.line_strong),
                egui::StrokeKind::Inside,
            );
        }
        let count = column.cards.len().to_string();
        let count_galley = ui
            .painter()
            .layout_no_wrap(count, semibold(11.0), p.text_secondary);
        ui.painter().galley(
            pos2(
                rect.center().x - count_galley.size().x / 2.0,
                rect.top() + 12.0,
            ),
            count_galley,
            p.text_secondary,
        );
        let title = ui
            .painter()
            .layout_no_wrap(column.title.clone(), semibold(13.0), p.ink);
        // A quarter turn clockwise; the text then grows to the left of `pos`.
        let pos = pos2(rect.center().x + title.size().y / 2.0, rect.top() + 34.0);
        ui.painter().add(
            egui::epaint::TextShape::new(pos, title, p.ink).with_angle(std::f32::consts::FRAC_PI_2),
        );
        if let Some(payload) = response.dnd_release_payload::<CardDrag>() {
            actions.push(BoardAction::PlaceCard(
                payload.card_id,
                column.id,
                usize::MAX,
            ));
        }
        if response.on_hover_text(t().expand_list).clicked() {
            actions.push(BoardAction::Collapse(column.id, false));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn column_ui(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        labels: &[Label],
        height: f32,
        drag: DragState,
        next_slot: &mut Option<DropSlot>,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        let frame = Frame::new()
            .fill(p.column)
            .corner_radius(12)
            .inner_margin(Margin {
                left: 8,
                right: 8,
                top: 4,
                bottom: 6,
            });
        // Card middles with the drop slot taken out, to place the next slot.
        let mut middles: Vec<f32> = Vec::new();
        ui.allocate_ui_with_layout(
            vec2(LIST_WIDTH, height),
            Layout::top_down(Align::Min),
            |ui| {
                let list = frame.show(ui, |ui| {
                    ui.set_width(LIST_INNER);
                    self.column_header(ui, column, actions);
                    let composer_open = self
                        .composer
                        .as_ref()
                        .is_some_and(|composer| composer.column_id == column.id);
                    let footer = if composer_open { 112.0 } else { 40.0 };
                    let list_max = (ui.available_height() - footer).max(60.0);
                    ui.scope(|ui| {
                        ui.set_width(LIST_INNER);
                        ui.set_min_height(if column.cards.is_empty() { 24.0 } else { 2.0 });
                        ScrollArea::vertical()
                            .id_salt(("cards", column.id))
                            .max_height(list_max)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                let spacing = 8.0;
                                ui.spacing_mut().item_spacing.y = spacing;
                                ui.add_space(2.0);
                                let mut shift = 0.0;
                                let mut visible = 0;
                                for card in &column.cards {
                                    if drag.dragging == Some(card.id) {
                                        // Drawn off the layout, so its old place closes up.
                                        self.card_ui(ui, card, labels, true, actions);
                                        continue;
                                    }
                                    if let Some(slot) = drag.slot
                                        && slot.index == visible
                                    {
                                        drop_slot(ui, slot.height, p);
                                        shift = slot.height + spacing;
                                    }
                                    let dim = self.filter.is_active()
                                        && !self.filter.matches(card, self.today);
                                    let rect = ui
                                        .scope(|ui| {
                                            if dim {
                                                ui.multiply_opacity(0.3);
                                            }
                                            self.card_ui(ui, card, labels, false, actions)
                                        })
                                        .inner;
                                    middles.push(rect.center().y - shift);
                                    visible += 1;
                                }
                                if let Some(slot) = drag.slot
                                    && slot.index >= visible
                                {
                                    drop_slot(ui, slot.height, p);
                                }
                            });
                    });
                    ui.add_space(2.0);
                    self.composer_ui(ui, column.id);
                });
                let response = list.response;
                if let Some(card_id) = drag.dragging {
                    let pointer = ui.ctx().pointer_hover_pos();
                    if let Some(pos) = pointer
                        && response.rect.contains(pos)
                    {
                        let index = middles.iter().filter(|middle| **middle < pos.y).count();
                        let height = ui
                            .ctx()
                            .data(|d| d.get_temp::<f32>(Id::unique(("card-height", card_id))))
                            .unwrap_or(60.0);
                        *next_slot = Some(DropSlot {
                            column_id: column.id,
                            index,
                            height,
                        });
                    }
                }
                if let Some(payload) = response.dnd_release_payload::<CardDrag>() {
                    let index = next_slot
                        .filter(|slot| slot.column_id == column.id)
                        .map(|slot| slot.index)
                        .unwrap_or(usize::MAX);
                    actions.push(BoardAction::PlaceCard(payload.card_id, column.id, index));
                }
            },
        );
    }

    fn column_header(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        ui.horizontal(|ui| {
            ui.set_width(LIST_INNER);
            ui.set_min_height(36.0);
            ui.add_space(4.0);
            let title = Button::new(
                RichText::new(&column.title)
                    .font(semibold(13.0))
                    .color(p.ink),
            )
            .frame(false)
            .truncate();
            if ui.add(title).on_hover_text(t().rename_hint).clicked() {
                actions.push(BoardAction::RenameColumn(column.id, column.title.clone()));
            }
            let count = match column.limit {
                Some(limit) => format!("{} / {limit}", column.cards.len()),
                None => column.cards.len().to_string(),
            };
            if column.over_limit {
                count_pill(ui, &count, p.danger, p.danger_bg);
            } else {
                count_pill(ui, &count, p.text_secondary, mix(p.column, p.ink, 0.07));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                overflow_menu(ui, p, |ui| {
                    if ui.button(t().rename).clicked() {
                        actions.push(BoardAction::RenameColumn(column.id, column.title.clone()));
                        ui.close();
                    }
                    if ui.button(t().collapse_list).clicked() {
                        actions.push(BoardAction::Collapse(column.id, true));
                        ui.close();
                    }
                    if ui.button(t().card_limit_menu).clicked() {
                        actions.push(BoardAction::Limit(column.id));
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(t().add_list_left).clicked() {
                        actions.push(BoardAction::InsertColumn(column.index));
                        ui.close();
                    }
                    if ui.button(t().add_list_right).clicked() {
                        actions.push(BoardAction::InsertColumn(column.index + 1));
                        ui.close();
                    }
                    if ui
                        .add_enabled(column.can_move_left, Button::new(t().move_left))
                        .clicked()
                    {
                        actions.push(BoardAction::ShiftColumn(column.id, -1));
                        ui.close();
                    }
                    if ui
                        .add_enabled(column.can_move_right, Button::new(t().move_right))
                        .clicked()
                    {
                        actions.push(BoardAction::ShiftColumn(column.id, 1));
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(!column.cards.is_empty(), Button::new(t().archive_all))
                        .clicked()
                    {
                        actions.push(BoardAction::ArchiveAll(column.id));
                        ui.close();
                    }
                    if column.can_delete && danger_menu_item(ui, t().delete_list_menu, p).clicked()
                    {
                        actions.push(BoardAction::DeleteColumn(column.id));
                        ui.close();
                    }
                });
            });
        });
    }

    /// Draws one card and returns its rectangle. A card being dragged is drawn
    /// off the layout, so the list closes up behind it.
    fn card_ui(
        &self,
        ui: &mut egui::Ui,
        card: &Card,
        labels: &[Label],
        lifted: bool,
        actions: &mut Vec<BoardAction>,
    ) -> Rect {
        let p = self.palette;
        let drag_id = Id::unique(("card", card.id));
        let hover_id = drag_id.with("hover");
        let hovered = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hover_id))
            .unwrap_or(false);
        let selected = self.selected == Some(card.id);
        let (offset, blur, alpha) = match (lifted, hovered) {
            (true, _) => (10, 28, if p.dark { 160 } else { 46 }),
            (false, true) => (2, 6, if p.dark { 110 } else { 18 }),
            _ => (1, 2, if p.dark { 90 } else { 10 }),
        };
        let stroke = if selected {
            Stroke::new(2.0, p.focus)
        } else if hovered {
            Stroke::new(1.0, p.line_strong)
        } else {
            Stroke::new(1.0, p.line)
        };
        let (margin_x, margin_y) = if self.compact { (10, 6) } else { (12, 10) };
        let frame = Frame::new()
            .fill(p.card)
            .stroke(stroke)
            .corner_radius(8)
            .inner_margin(Margin::symmetric(margin_x, margin_y))
            .shadow(egui::Shadow {
                offset: [0, offset],
                blur,
                spread: 0,
                color: Color32::from_black_alpha(alpha),
            });
        let compact = self.compact;
        let today = self.today;
        let draw = |ui: &mut egui::Ui| {
            ui.dnd_drag_source(drag_id, CardDrag { card_id: card.id }, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = if compact { 4.0 } else { 6.0 };
                    if let Some(color) = card.cover {
                        let band_height = if compact { 6.0 } else { 18.0 };
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), band_height),
                            Sense::hover(),
                        );
                        let band = Rect::from_min_max(
                            pos2(rect.min.x - margin_x as f32, rect.min.y - margin_y as f32),
                            pos2(rect.max.x + margin_x as f32, rect.max.y),
                        );
                        ui.painter()
                            .rect_filled(band, top_rounded(8), p.cover(color));
                    }
                    let worn: Vec<&Label> = card
                        .labels
                        .iter()
                        .filter_map(|id| labels.iter().find(|label| label.id == *id))
                        .collect();
                    if !worn.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                            for label in worn {
                                if compact {
                                    let (dot, _) =
                                        ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                                    ui.painter().circle_filled(
                                        dot.center(),
                                        4.0,
                                        label_color(label.color),
                                    );
                                } else {
                                    label_chip(ui, label, p, false, None, Sense::hover());
                                }
                            }
                        });
                    }
                    let size = if compact { 13.0 } else { 14.0 };
                    ui.label(RichText::new(&card.title).size(size).color(p.ink));
                    if has_badges(card) {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 4.0);
                            card_badges(ui, card, today, p);
                        });
                    }
                });
            })
            .response
        };
        let response = if lifted {
            let area = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 400.0));
            let mut child = ui.new_child(UiBuilder::new().max_rect(area));
            draw(&mut child)
        } else {
            draw(ui)
        };
        ui.ctx().data_mut(|d| {
            d.insert_temp(hover_id, response.hovered());
            if !lifted {
                d.insert_temp(Id::unique(("card-height", card.id)), response.rect.height());
            }
        });
        // A drag source only senses drags, so a click shows up as a drag
        // that ends where it began.
        if response.drag_stopped() && ui.input(|input| input.pointer.any_click()) {
            actions.push(BoardAction::OpenCard(card.id));
        }
        response.rect
    }

    fn composer_ui(&mut self, ui: &mut egui::Ui, column_id: u64) {
        let p = self.palette;
        let open = self
            .composer
            .as_ref()
            .is_some_and(|composer| composer.column_id == column_id);
        if !open {
            let add = Button::new(RichText::new(t().add_card_button).color(p.text_secondary))
                .frame_when_inactive(false)
                .stroke(Stroke::NONE)
                .min_size(vec2(ui.available_width(), 32.0))
                .corner_radius(6);
            if ui.add(add).clicked() {
                self.list_composer = None;
                self.composer = Some(Composer {
                    column_id,
                    title: String::new(),
                });
            }
            return;
        }
        let mut submit = false;
        let mut cancel = false;
        if let Some(composer) = &mut self.composer {
            // Enter adds; Shift+Enter starts a new line. Several lines make several cards.
            let edit = TextEdit::multiline(&mut composer.title)
                .hint_text(t().card_title_hint)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))
                .margin(Margin::symmetric(10, 8));
            let response = ui.add(edit);
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            if response.has_focus()
                && ui.input(|input| input.key_pressed(Key::Enter) && !input.modifiers.shift)
            {
                submit = true;
            }
            ui.horizontal(|ui| {
                submit |= accent_button(ui, t().add_card, p).clicked();
                cancel = quiet_button(ui, t().cancel, p.text_secondary).clicked();
                if composer
                    .title
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                    .count()
                    > 1
                {
                    ui.label(
                        RichText::new(t().one_card_per_line)
                            .size(11.0)
                            .color(p.text_tertiary),
                    );
                }
            });
        }
        if cancel {
            self.composer = None;
        } else if submit {
            let text = self
                .composer
                .as_ref()
                .map(|composer| composer.title.clone())
                .unwrap_or_default();
            let Some(project_id) = self.board.active_project_id else {
                return;
            };
            let mut added = 0;
            for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
                if self
                    .board
                    .add_card(project_id, column_id, line, "", now_unix())
                    .is_some()
                {
                    added += 1;
                }
            }
            if added > 0 {
                self.touch();
            }
            if let Some(composer) = &mut self.composer {
                composer.title.clear();
            }
        }
    }

    /// The outlined box after the last list.
    fn add_list_ui(&mut self, ui: &mut egui::Ui, project_id: u64, count: usize) {
        let p = self.palette;
        let open = self.list_composer.is_some();
        let mut submit = false;
        let mut cancel = false;
        ui.allocate_ui_with_layout(
            vec2(LIST_WIDTH, 120.0),
            Layout::top_down(Align::Min),
            |ui| {
                Frame::new()
                    .fill(if open { p.column } else { Color32::TRANSPARENT })
                    .stroke(if open {
                        Stroke::NONE
                    } else {
                        Stroke::new(1.0, p.line_strong)
                    })
                    .corner_radius(12)
                    .inner_margin(Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width(LIST_WIDTH - 12.0);
                        match &mut self.list_composer {
                            None => {
                                let button = Button::new(
                                    RichText::new(t().add_list_button).color(p.text_secondary),
                                )
                                .frame_when_inactive(false)
                                .stroke(Stroke::NONE)
                                .corner_radius(8)
                                .min_size(vec2(LIST_WIDTH - 12.0, 32.0));
                                if ui.add(button).clicked() {
                                    self.composer = None;
                                    self.list_composer = Some(String::new());
                                }
                            }
                            Some(name) => {
                                let response = ui.add(
                                    TextEdit::singleline(name)
                                        .hint_text(t().list_name)
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(10, 8)),
                                );
                                if ui.memory(|memory| memory.focused().is_none()) {
                                    response.request_focus();
                                }
                                if response.lost_focus()
                                    && ui.input(|input| input.key_pressed(Key::Enter))
                                {
                                    submit = true;
                                }
                                ui.horizontal(|ui| {
                                    submit |= accent_button(ui, t().add_list, p).clicked();
                                    cancel =
                                        quiet_button(ui, t().cancel, p.text_secondary).clicked();
                                });
                            }
                        }
                    });
            },
        );
        if cancel {
            self.list_composer = None;
        } else if submit {
            let name = self.list_composer.clone().unwrap_or_default();
            if name.trim().is_empty() {
                return;
            }
            if count >= MAX_COLUMNS {
                self.note(ui.ctx(), t().too_many_lists);
            } else if self.board.insert_column(project_id, count, &name).is_some() {
                self.touch();
                self.list_composer = Some(String::new());
            }
        }
    }

    /// Late and close cards from every project, in date order.
    fn today_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let items = self.today_items();
        let mut open = None;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.board).inner_margin(Margin {
                left: 24,
                right: 24,
                top: 12,
                bottom: 12,
            }))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(40.0);
                    self.sidebar_toggle(ui);
                    ui.label(RichText::new(t().today).font(semibold(18.0)).color(p.ink));
                    ui.label(
                        RichText::new(format_long(self.today))
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });
                self.notice_strip(ui);
                ui.add_space(8.0);
                if items.is_empty() {
                    ui.add_space(60.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(t().today_empty)
                                .font(semibold(15.0))
                                .color(p.ink),
                        );
                        ui.label(RichText::new(t().today_empty_hint).color(p.text_secondary));
                    });
                    return;
                }
                ScrollArea::vertical().show(ui, |ui| {
                    ui.set_max_width(680.0);
                    let tomorrow = self.today.succ_opt().unwrap_or(self.today);
                    let sections = [
                        (t().overdue_cards, DueState::Overdue, None),
                        (t().today, DueState::Soon, Some(self.today)),
                        (t().tomorrow, DueState::Soon, Some(tomorrow)),
                    ];
                    for (title, state, day) in sections {
                        let rows: Vec<&TodayItem> = items
                            .iter()
                            .filter(|item| {
                                item.state == state
                                    && day.is_none_or(|day| item.card.due == Some(day))
                            })
                            .collect();
                        if rows.is_empty() {
                            continue;
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            overline(ui, title, p);
                            count_pill(ui, &rows.len().to_string(), p.text_secondary, p.chip);
                        });
                        for item in rows {
                            if today_row(ui, item, self.today, p) {
                                open = Some((item.project_id, item.card.id));
                            }
                        }
                    }
                });
            });
        if let Some((project_id, card_id)) = open {
            self.open_project(project_id);
            self.open_card(card_id);
        }
    }

    fn show_dialog(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let mut dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        let project_id = self.board.active_project_id;
        let keep = match &mut dialog {
            Dialog::None => false,
            Dialog::Settings => self.settings_modal(ctx),
            Dialog::Shortcuts => shortcuts_modal(ctx, p),
            Dialog::Archive => self.archive_modal(ctx),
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

    fn archive_modal(&mut self, ctx: &egui::Context) -> bool {
        let p = self.palette;
        let Some(project_id) = self.board.active_project_id else {
            return false;
        };
        let Some(project) = self.board.projects.get(&project_id) else {
            return false;
        };
        let rows: Vec<(u64, String, String)> = project
            .archived
            .iter()
            .filter_map(|id| project.cards.get(id))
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
                if rows.is_empty() {
                    ui.label(RichText::new(t().archive_empty).color(p.text_secondary));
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
                                                if outline_button(ui, t().restore, p).clicked() {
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
        keep
    }

    fn settings_modal(&mut self, ctx: &egui::Context) -> bool {
        let p = self.palette;
        let current = self.theme;
        let mut chosen = None;
        let mut keep = true;
        let mut compact = self.compact;
        let mut chosen_language = None;
        let folder = self
            .path
            .parent()
            .map(|path| path.to_path_buf())
            .unwrap_or_default();
        let response = egui::Modal::new(Id::unique("settings"))
            .frame(modal_frame(p, 24))
            .show(ctx, |ui| {
                ui.set_width(492.0);
                ui.label(
                    RichText::new(t().appearance)
                        .font(semibold(18.0))
                        .color(p.ink),
                );
                ui.label(
                    RichText::new(t().stays_here)
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(10.0);
                egui::Grid::new("themes")
                    .num_columns(2)
                    .spacing(vec2(12.0, 12.0))
                    .show(ui, |ui| {
                        for (index, theme) in ThemeId::ALL.into_iter().enumerate() {
                            if theme_choice(ui, p, theme, theme == current, 240.0).clicked() {
                                chosen = Some(theme);
                            }
                            if index % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(12.0);
                ui.checkbox(&mut compact, RichText::new(t().compact_view).color(p.ink));
                ui.add_space(12.0);
                overline(ui, t().language, p);
                ui.horizontal(|ui| {
                    for language in Lang::ALL {
                        let selected = i18n::current() == language;
                        let button =
                            Button::new(RichText::new(language.native_name()).color(if selected {
                                p.on_accent
                            } else {
                                p.ink
                            }))
                            .fill(if selected { p.accent } else { p.chip })
                            .stroke(Stroke::NONE)
                            .corner_radius(6)
                            .min_size(vec2(96.0, 30.0));
                        if ui.add(button).clicked() {
                            chosen_language = Some(language);
                        }
                    }
                });
                ui.add_space(12.0);
                overline(ui, t().saving, p);
                ui.label(
                    RichText::new(fill(t().saving_body, &[&store::BACKUPS_KEPT]))
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.label(
                    RichText::new(folder.display().to_string())
                        .size(12.0)
                        .color(p.text_tertiary),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if outline_button(ui, t().open_folder, p).clicked() {
                        open_folder(&folder);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if accent_button(ui, t().close, p).clicked() {
                            keep = false;
                        }
                    });
                });
            });
        if response.should_close() {
            keep = false;
        }
        if compact != self.compact {
            self.compact = compact;
            self.touch();
        }
        if let Some(language) = chosen_language {
            self.set_language(language);
        }
        if let Some(theme) = chosen {
            self.set_theme(ctx, theme);
        }
        keep
    }
}

struct ColumnView {
    id: u64,
    title: String,
    index: usize,
    cards: Vec<Card>,
    collapsed: bool,
    limit: Option<u32>,
    over_limit: bool,
    can_move_left: bool,
    can_move_right: bool,
    can_delete: bool,
}

#[derive(Clone, Copy)]
struct DragState {
    /// The card being dragged, if any.
    dragging: Option<u64>,
    /// Where it would land in this list, from the previous frame.
    slot: Option<DropSlot>,
}

/// The opening a dragged card would fill: a dashed outline the card's height.
fn drop_slot(ui: &mut egui::Ui, height: f32, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(rect, 8.0, p.hover);
    let r = rect.shrink(1.0);
    let points: Vec<Pos2> = vec![
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    ui.painter().extend(Shape::dashed_line(
        &points,
        Stroke::new(1.5, p.line_strong),
        6.0,
        4.0,
    ));
}

/// One line in the Bugün view. Returns true when clicked.
fn today_row(ui: &mut egui::Ui, item: &TodayItem, today: NaiveDate, p: Palette) -> bool {
    let response = Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(due) = item.card.due {
                    let (fill, color) = due_colors(item.state, p);
                    Frame::new()
                        .fill(fill)
                        .corner_radius(4)
                        .inner_margin(Margin::symmetric(6, 1))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    due_icon(item.state),
                                    format_day(due, today)
                                ))
                                .size(12.0)
                                .color(color),
                            );
                        });
                }
                ui.label(RichText::new(&item.card.title).size(14.0).color(p.ink));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} · {}", item.project, item.column))
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });
            });
        })
        .response
        .interact(Sense::click());
    ui.add_space(4.0);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// A steady color per project, used for the small dot in the sidebar.
fn project_color(id: u64) -> Color32 {
    label_color((id % 10) as u8)
}

fn open_folder(path: &std::path::Path) {
    let _ = std::fs::create_dir_all(path);
    #[cfg(target_os = "windows")]
    let program = "explorer";
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let program = "xdg-open";
    let _ = std::process::Command::new(program).arg(path).spawn();
}

#[allow(clippy::too_many_arguments)]
fn text_modal(
    ctx: &egui::Context,
    p: Palette,
    title: &str,
    description: &str,
    label: &str,
    hint: &str,
    value: &mut String,
    confirm: &str,
) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique(("text-modal", title)))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(17.0)).color(p.ink));
            if !description.is_empty() {
                ui.label(
                    RichText::new(description)
                        .size(13.0)
                        .color(p.text_secondary),
                );
            }
            ui.add_space(6.0);
            overline(ui, label, p);
            let response = ui.add(
                TextEdit::singleline(value)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(10, 8)),
            );
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            let submit = ui.input(|input| input.key_pressed(Key::Enter));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if (accent_button(ui, confirm, p).clicked() || submit) && !value.trim().is_empty() {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

fn limit_modal(ctx: &egui::Context, p: Palette, value: &mut String) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique("limit-modal"))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(
                RichText::new(t().card_limit)
                    .font(semibold(17.0))
                    .color(p.ink),
            );
            ui.label(
                RichText::new(t().card_limit_body)
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(6.0);
            let response = ui.add(
                TextEdit::singleline(value)
                    .hint_text(t().card_limit_example)
                    .desired_width(120.0)
                    .margin(Margin::symmetric(10, 8)),
            );
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            let submit = ui.input(|input| input.key_pressed(Key::Enter));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if accent_button(ui, t().save, p).clicked() || submit {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

fn confirm_modal(
    ctx: &egui::Context,
    p: Palette,
    title: &str,
    description: &str,
    confirm: &str,
) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique(("confirm-modal", title)))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(17.0)).color(p.ink));
            ui.label(
                RichText::new(description)
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if danger_button(ui, confirm, p).clicked() {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, t().cancel, p.text_secondary).clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

/// Returns false once the window should close.
fn shortcuts_modal(ctx: &egui::Context, p: Palette) -> bool {
    let mut keep = true;
    let rows = t().shortcuts;
    let response = egui::Modal::new(Id::unique("shortcuts"))
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(
                RichText::new(t().shortcuts_title)
                    .font(semibold(18.0))
                    .color(p.ink),
            );
            ui.add_space(10.0);
            egui::Grid::new("shortcut-grid")
                .num_columns(2)
                .spacing(vec2(18.0, 8.0))
                .show(ui, |ui| {
                    for (keys, what) in rows {
                        Frame::new()
                            .fill(p.chip)
                            .stroke(Stroke::new(1.0, p.line))
                            .corner_radius(4)
                            .inner_margin(Margin::symmetric(6, 1))
                            .show(ui, |ui| {
                                ui.label(RichText::new(keys).font(medium(12.0)).color(p.ink));
                            });
                        ui.label(RichText::new(what).size(13.0).color(p.text_secondary));
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.label(
                RichText::new(t().shortcuts_note)
                    .size(12.0)
                    .color(p.text_tertiary),
            );
            ui.add_space(6.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if accent_button(ui, t().close, p).clicked() {
                    keep = false;
                }
            });
        });
    if response.should_close() {
        keep = false;
    }
    keep
}

fn empty_state(ui: &mut egui::Ui, dialog: &mut Dialog, p: Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(120.0);
        ui.label(
            RichText::new(t().first_project)
                .font(semibold(22.0))
                .color(p.ink),
        );
        ui.add_space(6.0);
        ui.label(RichText::new(t().first_project_body).color(p.text_secondary));
        ui.add_space(14.0);
        if accent_button(ui, t().create_project, p).clicked() {
            *dialog = Dialog::NewProject {
                name: String::new(),
            };
        }
    });
}

/// A theme tile: a tiny board drawn in the theme's own colors, then its name.
fn theme_choice(
    ui: &mut egui::Ui,
    active: Palette,
    theme: ThemeId,
    selected: bool,
    width: f32,
) -> egui::Response {
    let sample = theme.palette();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 132.0), Sense::click());
    let painter = ui.painter().clone();
    let stroke = if selected {
        Stroke::new(1.5, active.ink)
    } else if response.hovered() {
        Stroke::new(1.0, active.line_strong)
    } else {
        Stroke::new(1.0, active.line)
    };

    let preview = Rect::from_min_size(rect.min, vec2(width, 80.0));
    painter.rect_filled(preview, top_rounded(10), sample.board);
    let side = Rect::from_min_size(preview.min, vec2(52.0, 80.0));
    painter.rect_filled(
        side,
        egui::CornerRadius {
            nw: 10,
            ne: 0,
            sw: 0,
            se: 0,
        },
        sample.sidebar,
    );
    painter.vline(side.right(), side.y_range(), Stroke::new(1.0, sample.line));
    for (row, width_bar) in [(0.0, 28.0), (12.0, 22.0), (24.0, 30.0)] {
        painter.rect_filled(
            Rect::from_min_size(side.min + vec2(10.0, 16.0 + row), vec2(width_bar, 5.0)),
            2.0,
            sample.text_tertiary,
        );
    }
    for column in 0..3 {
        let list = Rect::from_min_size(
            preview.min + vec2(64.0 + column as f32 * 56.0, 12.0),
            vec2(48.0, 56.0),
        );
        painter.rect_filled(list, 5.0, sample.column);
        for card in 0..(3 - column) {
            let card_rect = Rect::from_min_size(
                list.min + vec2(4.0, 4.0 + card as f32 * 16.0),
                vec2(40.0, 13.0),
            );
            painter.rect_filled(card_rect, 3.0, sample.card);
            painter.rect_filled(
                Rect::from_min_size(card_rect.min + vec2(4.0, 4.0), vec2(22.0, 3.0)),
                1.0,
                sample.ink.gamma_multiply(0.7),
            );
        }
    }
    let footer = Rect::from_min_max(pos2(rect.left(), preview.bottom()), rect.max);
    painter.rect_filled(
        footer,
        egui::CornerRadius {
            nw: 0,
            ne: 0,
            sw: 10,
            se: 10,
        },
        active.raised,
    );
    painter.hline(
        preview.x_range(),
        preview.bottom(),
        Stroke::new(1.0, active.line),
    );
    painter.rect_stroke(rect, 10.0, stroke, egui::StrokeKind::Inside);
    painter.text(
        pos2(rect.left() + 12.0, footer.top() + 10.0),
        egui::Align2::LEFT_TOP,
        theme.label(),
        semibold(13.0),
        active.ink,
    );
    painter.text(
        pos2(rect.left() + 12.0, footer.top() + 30.0),
        egui::Align2::LEFT_TOP,
        theme.blurb(),
        egui::FontId::proportional(11.0),
        active.text_secondary,
    );
    if selected {
        let tick = pos2(rect.right() - 18.0, footer.center().y);
        painter.circle_filled(tick, 8.0, active.accent);
        painter.text(
            tick,
            egui::Align2::CENTER_CENTER,
            "✔",
            egui::FontId::proportional(10.0),
            active.on_accent,
        );
    }
    response
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            "inter",
            include_bytes!("../assets/Inter-Regular.ttf").as_slice(),
        ),
        (
            "inter-medium",
            include_bytes!("../assets/Inter-Medium.ttf").as_slice(),
        ),
        (
            "inter-semibold",
            include_bytes!("../assets/Inter-SemiBold.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let proportional = fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .expect("proportional family");
    proportional.insert(0, "inter".to_owned());
    // Icons such as 🕒 and ☑ fall back to egui's built-in emoji fonts.
    let fallbacks: Vec<String> = fonts.families[&FontFamily::Proportional]
        .iter()
        .skip(1)
        .cloned()
        .collect();
    for (family, face) in [("semibold", "inter-semibold"), ("medium", "inter-medium")] {
        let mut stack = vec![face.to_owned()];
        stack.extend(fallbacks.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family.into()), stack);
    }
    ctx.set_fonts(fonts);
}
