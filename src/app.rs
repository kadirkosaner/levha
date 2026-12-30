use chrono::{Datelike, NaiveDate};
use eframe::egui::{
    self, Align, Button, Color32, Frame, Id, Key, KeyboardShortcut, Layout, Margin, Modifiers,
    PopupCloseBehavior, Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, TextEdit,
    UiBuilder, pos2, vec2,
};

use crate::command_palette::PaletteState;
use crate::dialogs::{Outcome, confirm_modal, empty_state, limit_modal, text_modal};
use crate::filter::Filter;
use crate::history::History;
use crate::i18n::{self, Lang, fill, t};
use crate::icons::{self, icon};
use crate::model::{
    BACKGROUND_COUNT, Board, Card, CardOrder, DueState, Label, MAX_COLUMNS, format_day, format_long,
};
use crate::settings::SettingsSection;
use crate::store::{self, now_unix};
use crate::theme::{Palette, ThemeId, label_color, mix};
use crate::widgets::{
    accent_button, brand, card_badges, count_pill, danger_menu_item, due_colors, ground_swatch,
    has_badges, label_chip, medium, modal_frame, outline_icon_button, overflow_menu, overline,
    quiet_button, quiet_icon, semibold, small_icon, top_rounded,
};

const SIDEBAR_WIDTH: f32 = 240.0;
const RAIL_WIDTH: f32 = 44.0;
const COLLAPSED_WIDTH: f32 = 40.0;

const FIND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
const REDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
const REDO_SHIFT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const SIDEBAR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::B);
const PALETTE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::P);
const PALETTE_K: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
const SETTINGS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma);

mod board_view;
mod card_menu;
mod chrome;
mod dialog_host;
mod keys;
mod list_view;
mod project_settings;
pub(crate) use project_settings::ProjectSection;
mod quick_add;
mod rules_ui;
mod sync_host;
mod today_view;

pub(crate) use card_menu::{CardCommand, CardMenu, card_menu, due_rows, label_row};
pub(crate) use chrome::row_close;
pub(crate) use list_view::tick_box;

/// How far beyond a list's visible part cards are still drawn, so they are
/// ready as soon as they scroll in.
const OFFSCREEN_MARGIN: f32 = 300.0;

/// How long to wait before trying a failed save again.
const SAVE_RETRY_SECONDS: f64 = 5.0;
/// How often a save waits for an unreadable file before setting it aside.
const UNREADABLE_SAVES: u8 = 4;

#[derive(Clone, Copy)]
pub(crate) struct CardDrag {
    pub card_id: u64,
    /// On the calendar, the day it was picked up from.
    pub day: Option<NaiveDate>,
    /// Picked up from the hours of a day: how many minutes below its start.
    pub held: Option<i32>,
}

/// How the open project is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BoardMode {
    Lists,
    Calendar,
    Timeline,
    Table,
    Summary,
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
    /// Takes the keyboard once, when it opens.
    focus: bool,
    /// Dates and labels in the titles stay plain words.
    plain: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    Board,
    Today,
    /// A short list, by id.
    List(u64),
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
    /// The date popup's calendar sets the start date instead of the due date.
    pub pick_start: bool,
    pub label_edit: Option<LabelEdit>,
    pub focus_label: bool,
    /// Which fields have a row; decided when the card opens.
    pub fields_shown: Option<Vec<u64>>,
    /// Moves, archiving and so on among the comments.
    pub show_history: bool,
    /// The description shows as rendered Markdown until this is set.
    pub editing_note: bool,
    pub focus_note: bool,
    pub new_comment: String,
    pub links: crate::card_links::LinkTyping,
    /// The time popup was open in this frame.
    pub time_open: bool,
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
            pick_start: false,
            label_edit: None,
            focus_label: false,
            fields_shown: None,
            show_history: false,
            editing_note: false,
            focus_note: false,
            new_comment: String::new(),
            links: Default::default(),
            time_open: false,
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
    NewProject {
        name: String,
        /// The template it starts from, or an empty project.
        template: Option<usize>,
    },
    RenameProject {
        id: u64,
        name: String,
    },
    NewQuickList {
        name: String,
    },
    RenameQuickList {
        id: u64,
        name: String,
    },
    NewColumn {
        index: usize,
        name: String,
    },
    RenameColumn {
        id: u64,
        name: String,
    },
    ListLimit {
        id: u64,
        value: String,
    },
    Card(Box<CardEditor>),
    QuickAdd(quick_add::QuickAdd),
    ProjectSettings(Box<project_settings::ProjectSettings>),
    DeleteProject {
        id: u64,
    },
    DeleteColumn {
        id: u64,
    },
    Settings(SettingsSection),
    Palette(PaletteState),
    Import(Box<crate::import_dialog::ImportState>),
    /// First start: pick the interface language.
    Welcome(Lang),
    SaveSearch {
        name: String,
        query: String,
    },
    SaveTemplate {
        id: u64,
        name: String,
    },
    SaveCardTemplate {
        project_id: u64,
        card_id: u64,
        name: String,
    },
}

enum BoardAction {
    InsertColumn(usize),
    RenameColumn(u64, String),
    DeleteColumn(u64),
    ShiftColumn(u64, i32),
    /// To this place among the lists, counted without it.
    PlaceColumn(u64, usize),
    SortColumn(u64, CardOrder),
    Collapse(u64, bool),
    Limit(u64),
    ArchiveAll(u64),
    PlaceCard(u64, u64, usize),
    OpenCard(u64),
    /// Ctrl and a click.
    TogglePick(u64),
    /// Shift and a click.
    PickRange(u64),
    /// A choice from the card's right-click menu.
    Card(u64, CardCommand),
    NewCard(u64),
    FromTemplate(u64, usize),
}

/// A short message over the board.
struct Notice {
    text: String,
    /// When it goes away, in egui time.
    until: f64,
    /// Offers to undo what it is about.
    undo: bool,
    /// The change it speaks of is in the history.
    recorded: bool,
}

impl Notice {
    fn new(text: impl Into<String>, until: f64) -> Self {
        Self {
            text: text.into(),
            until,
            undo: false,
            recorded: false,
        }
    }
}

struct TodayItem {
    project_id: u64,
    color: Color32,
    project: String,
    column: String,
    card: Card,
    state: DueState,
}

pub struct LevhaApp {
    pub(crate) board: Board,
    pub(crate) path: std::path::PathBuf,
    pub(crate) prefs: store::Prefs,
    pub(crate) palette: Palette,
    dirty: bool,
    history: History,
    /// The board as last written to disk, to record undo steps against.
    saved_board: Board,
    pub(crate) dialog: Dialog,
    pub(crate) view: View,
    pub(crate) board_mode: BoardMode,
    pub(crate) table_sort: crate::table_view::TableSort,
    /// First day of the month the calendar shows.
    pub(crate) calendar_month: NaiveDate,
    /// The Monday of the week the calendar shows, when it shows weeks.
    pub(crate) calendar_week: Option<NaiveDate>,
    pub(crate) focus: Option<crate::focus::Focus>,
    pub(crate) mini: crate::mini::Mini,
    pub(crate) timeline: crate::timeline_view::Timeline,
    pub(crate) table_edit: Option<crate::table_view::CellEdit>,
    /// The board was swapped for another; rules leave its cards alone.
    board_replaced: bool,
    composer: Option<Composer>,
    list_composer: Option<String>,
    list_typing: list_view::ListTyping,
    /// Cards that have parts, gathered once a frame.
    with_parts: std::collections::HashSet<u64>,
    /// The day the rules that count days last ran.
    rules_ran: Option<NaiveDate>,
    pub(crate) filter: Filter,
    focus_search: bool,
    /// Where quick add last put a card: the project and the list.
    quick_add_last: Option<(u64, u64)>,
    /// Comments typed but not sent, kept while the app is open.
    pub(crate) comment_drafts: std::collections::HashMap<u64, String>,
    /// Where the keyboard and the menus stood when this frame began.
    typing_before: bool,
    menu_before: bool,
    /// Escape was used to leave a text box, not to close the window.
    left_field: bool,
    selected: Option<u64>,
    /// Cards picked with Ctrl or Shift and a click, for acting on together.
    pub(crate) picked: std::collections::BTreeSet<u64>,
    sidebar_hidden: bool,
    notice: Option<Notice>,
    /// Clock time of the last successful save, for the status bar.
    last_saved: Option<String>,
    pub(crate) today: NaiveDate,
    pub(crate) desktop: crate::desktop::Desktop,
    /// The board is the sample made at this start and nothing has changed
    /// it yet, so the welcome window may remake it in another language.
    pub(crate) untouched_sample: bool,
    /// The language the sample board was made in.
    pub(crate) sample_language: Lang,
    /// Set once the window has been asked to close for real.
    pub(crate) closing: bool,
    /// The save file couldn't be read or moved aside; nothing is written.
    save_blocked: bool,
    /// After a failed save: when to try again, in egui time.
    retry_save_at: Option<f64>,
    pub(crate) update_check: crate::update::UpdateCheck,
    /// The board as last read from or written to the save file.
    disk_base: Board,
    /// The save file's time and size then, to notice another computer's write.
    disk_stamp: Option<crate::sync::Stamp>,
    next_disk_check: f64,
    /// Saves put off because the file on disk couldn't be read, in a row.
    unreadable_saves: u8,
    /// The sync folder chosen but not found at start.
    pub(crate) sync_missing: Option<std::path::PathBuf>,
}

impl LevhaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // In the sync folder if one is chosen and reachable.
        let (path, sync_missing) = store::board_path();
        let syncing = sync_missing.is_none() && store::sync_folder().is_some();
        crate::model::set_spread_ids(syncing);
        let today = chrono::Local::now().date_naive();
        // A copy a day, before anything is written.
        store::migrate_backup_dir(&path);
        let _ = store::daily_backup(&path, today);
        // The computer's language until the person picks one. Set before loading,
        // so a first-run sample board is written in it.
        i18n::set(Lang::from_system());
        // Taken first: a change that arrives while loading is then noticed.
        let disk_stamp = crate::sync::stamp(&path);
        let loaded = store::load(&path);
        // Copies left behind by removed attachments or deleted cards. Only
        // for a board read from disk, and keeping whatever a backup names.
        // Not in a sync folder: another computer's new attachment can arrive
        // before the board that names it.
        if loaded.from_disk
            && !syncing
            && let Some(in_use) = store::attachments_in_use(&path, &loaded.board)
        {
            store::remove_unused_attachments(&path, &in_use);
        }
        if let Some(language) = loaded.prefs.language {
            i18n::set(language);
        }
        crate::fonts::install(&cc.egui_ctx, i18n::current());
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let palette = loaded.prefs.theme.palette();
        palette.apply(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(loaded.prefs.zoom_factor());
        let mut desktop = crate::desktop::Desktop::new(
            cc,
            // The window and single-copy files are this computer's own.
            &store::data_path(),
            loaded.prefs.notifications,
        );
        desktop.set_tray(&cc.egui_ctx, loaded.prefs.tray);
        // The notice stays up for the first minute when the save file had to be set aside.
        let notice = if let Some(folder) = &sync_missing {
            Some(Notice::new(
                fill(t().sync_missing, &[&folder.display()]),
                600.0,
            ))
        } else if loaded.blocked {
            Some(Notice::new(t().save_file_locked, 600.0))
        } else {
            loaded.backup.map(|backup| {
                Notice::new(fill(t().save_file_unreadable, &[&backup.display()]), 60.0)
            })
        };
        Self {
            saved_board: loaded.board.clone(),
            disk_base: loaded.board.clone(),
            disk_stamp,
            unreadable_saves: 0,
            next_disk_check: 0.0,
            sync_missing,
            board: loaded.board,
            path,
            prefs: loaded.prefs,
            palette,
            dirty: !loaded.from_disk && !loaded.blocked,
            history: History::new(),
            // Until a language has been chosen, ask, with the computer's
            // language already picked.
            dialog: if loaded.prefs.language.is_none() {
                Dialog::Welcome(i18n::current())
            } else {
                Dialog::None
            },
            view: if loaded.prefs.start_on_today {
                View::Today
            } else {
                View::Board
            },
            composer: None,
            list_composer: None,
            list_typing: Default::default(),
            with_parts: Default::default(),
            rules_ran: None,
            filter: Filter::default(),
            desktop,
            untouched_sample: !loaded.from_disk,
            sample_language: i18n::current(),
            closing: false,
            save_blocked: loaded.blocked,
            retry_save_at: None,
            picked: Default::default(),
            board_mode: BoardMode::Lists,
            table_sort: Default::default(),
            calendar_month: today.with_day(1).unwrap_or(today),
            calendar_week: None,
            focus: None,
            mini: Default::default(),
            timeline: Default::default(),
            table_edit: None,
            board_replaced: false,
            focus_search: false,
            selected: None,
            quick_add_last: None,
            comment_drafts: Default::default(),
            typing_before: false,
            menu_before: false,
            left_field: false,
            sidebar_hidden: false,
            notice,
            last_saved: None,
            today,
            update_check: crate::update::UpdateCheck::default(),
        }
    }

    pub(crate) fn set_theme(&mut self, ctx: &egui::Context, theme: ThemeId) {
        if self.prefs.theme == theme {
            return;
        }
        self.prefs.theme = theme;
        self.palette = theme.palette();
        self.palette.apply(ctx);
        self.touch();
    }

    pub(crate) fn set_language(&mut self, ctx: &egui::Context, language: Lang) {
        if self.prefs.language == Some(language) && i18n::current() == language {
            return;
        }
        let fonts_differ = language.is_cjk() || i18n::current().is_cjk();
        i18n::set(language);
        if fonts_differ {
            crate::fonts::install(ctx, language);
        }
        // The tray menu is rebuilt in the new language.
        self.desktop.set_tray(ctx, self.prefs.tray);
        self.prefs.language = Some(language);
        self.touch();
    }

    /// Forgets undo history and treats the board as saved, e.g. after the
    /// sample board was remade in another language.
    pub(crate) fn reset_history(&mut self) {
        self.history = History::new();
        self.saved_board = self.board.clone();
    }

    /// Puts a whole board in place, e.g. from a backup. Ctrl+Z goes back.
    pub(crate) fn replace_board(&mut self, board: Board) {
        self.board = board;
        self.board.rules_ran(self.today);
        self.board_replaced = true;
        self.selected = None;
        self.composer = None;
        self.list_composer = None;
        self.filter.clear();
        self.touch();
    }

    pub(crate) fn open_new_project(&mut self) {
        self.dialog = Dialog::NewProject {
            name: String::new(),
            template: None,
        };
    }

    /// Opens the card composer in the selected card's list, or the first list.
    pub(crate) fn start_new_card(&mut self) {
        // The composer lives in a list, so show the lists.
        self.view = View::Board;
        self.board_mode = BoardMode::Lists;
        let visible: Vec<u64> = self.visible_columns().iter().map(|(id, _)| *id).collect();
        // The selected card's list, unless it is folded away.
        let column = self
            .selected
            .and_then(|id| self.board.active().and_then(|p| p.column_of(id)))
            .filter(|id| visible.contains(id))
            .or_else(|| visible.first().copied());
        if let Some(column_id) = column {
            self.list_composer = None;
            self.open_composer(column_id);
        }
    }

    /// Opens the box for a new card in a list, keeping what was typed in
    /// another list's box.
    fn open_composer(&mut self, column_id: u64) {
        let title = self
            .composer
            .take()
            .map(|composer| composer.title)
            .unwrap_or_default();
        self.list_composer = None;
        self.composer = Some(Composer {
            column_id,
            title,
            focus: true,
            plain: false,
        });
    }

    /// Whether a window should close: Escape or a click beside it, but not
    /// the click that only closed a menu.
    pub(crate) fn modal_closes<T>(&self, response: &egui::ModalResponse<T>) -> bool {
        let beside = response.backdrop_response.clicked() && self.menu_before;
        response.should_close() && !beside
    }

    pub(crate) fn show_today(&mut self) {
        self.view = View::Today;
        self.selected = None;
        // Picks act on the lists; here they'd be invisible.
        self.picked.clear();
    }

    pub(crate) fn open_archive(&mut self) {
        if let Some(id) = self.board.active_project_id {
            self.open_project_section(id, ProjectSection::Archive);
        }
    }

    pub(crate) fn open_settings(&mut self) {
        self.dialog = Dialog::Settings(SettingsSection::default());
    }

    pub(crate) fn open_shortcuts(&mut self) {
        self.dialog = Dialog::Settings(SettingsSection::Hotkeys);
    }

    pub(crate) fn open_palette(&mut self) {
        self.dialog = Dialog::Palette(PaletteState::default());
    }

    pub(crate) fn toggle_sidebar(&mut self) {
        self.sidebar_hidden = !self.sidebar_hidden;
    }

    pub(crate) fn touch(&mut self) {
        self.dirty = true;
    }

    pub(crate) fn note(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.notice = Some(Notice::new(text, ctx.input(|input| input.time) + 4.0));
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(4.1));
    }

    /// A notice about something just done, with a button to undo it.
    pub(crate) fn note_undo(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        let mut notice = Notice::new(text, ctx.input(|input| input.time) + 7.0);
        notice.undo = true;
        // A step of its own, whatever was typed just before.
        self.history.split();
        self.notice = Some(notice);
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(7.1));
    }

    pub(crate) fn undo(&mut self, ctx: &egui::Context) {
        let open = self.board.active_project_id;
        if self.history.undo(&mut self.board) {
            self.keep_open_project(open);
            self.after_history_step();
        } else {
            self.note(ctx, t().nothing_to_undo);
        }
    }

    pub(crate) fn redo(&mut self, ctx: &egui::Context) {
        let open = self.board.active_project_id;
        if self.history.redo(&mut self.board) {
            self.keep_open_project(open);
            self.after_history_step();
        } else {
            self.note(ctx, t().nothing_to_redo);
        }
    }

    /// Undo and redo bring back the cards, not where the person was looking:
    /// the project open now stays open if it still exists.
    fn keep_open_project(&mut self, open: Option<u64>) {
        if let Some(id) = open
            && self.board.projects.contains_key(&id)
        {
            self.board.active_project_id = Some(id);
        }
        // The open project may be the very thing that was undone.
        if !self
            .board
            .active_project_id
            .is_some_and(|id| self.board.projects.contains_key(&id))
        {
            self.board.active_project_id = self.board.project_order.first().copied();
        }
    }

    /// The open card window shows what a rule just changed on its card.
    pub(crate) fn refresh_open_card(&mut self) {
        let project = self.board.active_project_id;
        if let Dialog::Card(editor) = &mut self.dialog
            && let Some(card) = project.and_then(|id| self.board.card(id, editor.id))
        {
            editor.draft = card.clone();
        }
    }

    /// Text still being typed in a table cell or a short list is kept when
    /// the page it was typed on is no longer shown.
    fn keep_typed(&mut self) {
        let table = (self.view == View::Board && self.board_mode == BoardMode::Table)
            .then_some(self.board.active_project_id)
            .flatten();
        if let Some(edit) = self.table_edit.take_if(|edit| Some(edit.project) != table) {
            self.end_table_edit(&edit);
        }
        if self.list_typing.list.map(View::List) != Some(self.view) {
            self.end_list_edit();
        }
    }

    /// Once a day: tidies today's list and runs the rules that count days.
    fn start_day(&mut self) {
        if self.rules_ran == Some(self.today) || self.save_blocked {
            return;
        }
        self.rules_ran = Some(self.today);
        let tidied = self.board.start_my_day(self.today);
        if self.board.run_daily_rules(self.today) || tidied {
            self.refresh_open_card();
            self.touch();
        }
    }

    fn after_history_step(&mut self) {
        // The restored board is written as is; it is not a new undo step.
        self.board.rules_ran(self.today);
        self.saved_board = self.board.clone();
        self.dirty = true;
        // What the notice offers to undo may just have been undone.
        if self.notice.as_ref().is_some_and(|notice| notice.undo) {
            self.notice = None;
        }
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
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.stop_focus();
        self.end_list_edit();
        if let Some(edit) = self.table_edit.take() {
            self.end_table_edit(&edit);
        }
        if self.retry_save_at.is_some() || self.dirty {
            self.save_before_exit();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.today = chrono::Local::now().date_naive();
        self.keep_typed();
        if let Some(notice) = &self.notice
            && ctx.input(|input| input.time) > notice.until
        {
            self.notice = None;
        }
        self.menu_before = egui::Popup::is_any_open(&ctx);
        // In a window with several text boxes, Escape first leaves the box.
        self.left_field = self.typing_before
            && !self.menu_before
            && matches!(self.dialog, Dialog::Card(_) | Dialog::ProjectSettings(_))
            && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        if matches!(self.dialog, Dialog::None) {
            self.keyboard(&ctx);
            self.paste_on_board(&ctx);
        }

        if self.prefs.status_bar {
            self.status_bar(ui);
        }
        self.side_panel(ui);
        self.with_parts = self
            .board
            .projects
            .values()
            .flat_map(|project| project.cards.values())
            .filter_map(|card| card.parent)
            .collect();
        match self.view {
            View::Board => self.board_panel(ui),
            View::Today => self.today_panel(ui),
            View::List(id) => self.list_panel(ui, id),
        }
        self.show_dialog(&ctx);
        if matches!(self.dialog, Dialog::None) {
            self.bulk_bar(&ctx);
        }
        self.focus_tick(&ctx);
        self.reminders(&ctx);
        self.focus_banner(&ctx);
        self.small_window(&ctx);
        self.toast(&ctx);
        self.typing_before = ctx.egui_wants_keyboard_input();

        self.watch_save_file(&ctx);
        self.update_check.poll();
        self.poll_quick_add();
        if self.update_check.take_installed() {
            self.restart_into_update();
        }
        self.start_day();
        let now = ctx.input(|input| input.time);
        if self.dirty {
            // Opening another project is saved, but isn't an undo step.
            self.saved_board.active_project_id = self.board.active_project_id;
            if self.board != self.saved_board {
                // What the project does by itself is part of the same step.
                if !self.board_replaced && self.board.run_rules(&self.saved_board, self.today) > 0 {
                    self.refresh_open_card();
                }
                self.history.record(&self.saved_board, now);
                self.saved_board = self.board.clone();
                // "Undo" on a notice takes back what it speaks of, so it goes
                // once something else has changed.
                match &mut self.notice {
                    Some(notice) if notice.recorded && notice.undo => self.notice = None,
                    Some(notice) => notice.recorded = true,
                    None => {}
                }
            }
            self.dirty = false;
            self.board_replaced = false;
            if !self.save_blocked {
                self.retry_save_at = Some(now);
            }
        }
        // A failed save, e.g. while another program holds the file, is tried
        // again every few seconds instead of being dropped.
        if let Some(at) = self.retry_save_at
            && now >= at
        {
            if !self.take_disk_changes(&ctx) {
                if self.unreadable_saves < UNREADABLE_SAVES {
                    // Another computer's version may still be arriving.
                    self.unreadable_saves += 1;
                    self.retry_save_at = Some(now + SAVE_RETRY_SECONDS);
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                        SAVE_RETRY_SECONDS,
                    ));
                    return;
                }
                // It stays unreadable, so it is damaged: kept, not replaced.
                let _ = store::set_aside(&self.path);
            }
            self.unreadable_saves = 0;
            if store::save(&self.path, &self.board, self.prefs).is_ok() {
                self.note_written();
                self.last_saved = Some(chrono::Local::now().format("%H:%M").to_string());
                self.retry_save_at = None;
            } else {
                if !self
                    .notice
                    .as_ref()
                    .is_some_and(|notice| notice.text == t().save_failed)
                {
                    self.note(&ctx, t().save_failed);
                }
                self.retry_save_at = Some(now + SAVE_RETRY_SECONDS);
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(SAVE_RETRY_SECONDS));
            }
        }
    }
}

impl LevhaApp {
    /// Opens a card of any project over whatever is on screen now, so
    /// closing it leads back there.
    pub(crate) fn open_card_in(&mut self, project_id: u64, card_id: u64) {
        let view = self.view;
        self.open_project(project_id);
        self.view = view;
        self.open_card(card_id);
    }

    pub(crate) fn open_card(&mut self, card_id: u64) {
        let card = self
            .board
            .active()
            .and_then(|project| project.cards.get(&card_id))
            .cloned();
        if let Some(card) = card {
            self.composer = None;
            self.selected = Some(card_id);
            let mut editor = CardEditor::new(card, self.today);
            editor.new_comment = self
                .comment_drafts
                .get(&card_id)
                .cloned()
                .unwrap_or_default();
            self.dialog = Dialog::Card(Box::new(editor));
        }
    }
}

impl LevhaApp {
    /// A picture pasted on the board goes to the highlighted card.
    fn paste_on_board(&mut self, ctx: &egui::Context) {
        let Some(image) = crate::card_modal::pasted_image(ctx) else {
            return;
        };
        match (self.board.active_project_id, self.selected) {
            (Some(project), Some(card)) if self.showing_board() => {
                self.attach_pasted(ctx, project, card, &image);
            }
            _ => self.note(ctx, t().paste_where),
        }
    }

    pub(crate) fn selected_card(&self) -> Option<u64> {
        self.selected
    }

    pub(crate) fn clear_selected_card(&mut self) {
        self.selected = None;
    }

    pub(crate) fn select_card(&mut self, card_id: u64) {
        self.selected = Some(card_id);
    }

    /// Whether the open project's lists are on screen, as opposed to Today,
    /// the calendar or the table.
    pub(crate) fn showing_board(&self) -> bool {
        self.view == View::Board && self.board_mode == BoardMode::Lists
    }

    /// Shows a project that was just added, e.g. by an import, as a board.
    pub(crate) fn show_new_project(&mut self, id: u64) {
        self.filter.clear();
        self.selected = None;
        self.board_mode = BoardMode::Lists;
        self.open_project(id);
    }

    pub(crate) fn open_project(&mut self, id: u64) {
        if self.board.active_project_id != Some(id) {
            self.filter.clear();
            self.selected = None;
            self.picked.clear();
        }
        if self.board.active_project_id != Some(id) {
            // Remembered for the next start.
            self.dirty = true;
        }
        self.board.active_project_id = Some(id);
        self.view = View::Board;
        self.composer = None;
        self.list_composer = None;
    }
}
