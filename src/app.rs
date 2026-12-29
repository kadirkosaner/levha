use chrono::{Datelike, NaiveDate};
use eframe::egui::{
    self, Align, Button, Color32, Frame, Id, Key, KeyboardShortcut, Layout, Margin, Modifiers,
    PopupCloseBehavior, Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, TextEdit,
    UiBuilder, pos2, vec2,
};

use crate::command_palette::PaletteState;
use crate::dialogs::{
    Outcome, confirm_modal, empty_state, limit_modal, shortcuts_modal, text_modal,
};
use crate::filter::Filter;
use crate::history::History;
use crate::i18n::{self, Lang, fill, t};
use crate::icons::{self, icon};
use crate::model::{
    BACKGROUND_COUNT, Board, Card, DueState, Label, MAX_COLUMNS, format_day, format_long,
};
use crate::settings::SettingsSection;
use crate::store::{self, now_unix};
use crate::theme::{Palette, ThemeId, label_color, mix};
use crate::widgets::{
    accent_button, badge, brand, card_badges, count_pill, danger_menu_item, due_colors, due_icon,
    ground_swatch, has_badges, label_chip, medium, modal_frame, outline_icon_button, overflow_menu,
    overline, quiet_button, quiet_icon, semibold, top_rounded,
};

const SIDEBAR_WIDTH: f32 = 240.0;
const RIBBON_WIDTH: f32 = 44.0;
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
mod chrome;
mod dialog_host;
mod keys;
mod project_settings;
mod quick_add;
mod sync_host;
mod today_view;

/// How far beyond a list's visible part cards are still drawn, so they are
/// ready as soon as they scroll in.
const OFFSCREEN_MARGIN: f32 = 300.0;

/// How long to wait before trying a failed save again.
const SAVE_RETRY_SECONDS: f64 = 5.0;

#[derive(Clone, Copy)]
pub(crate) struct CardDrag {
    pub card_id: u64,
}

/// How the open project is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BoardMode {
    Lists,
    Calendar,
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
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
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
    /// The date popup's calendar sets the start date instead of the due date.
    pub pick_start: bool,
    pub label_edit: Option<LabelEdit>,
    pub field_edit: Option<crate::card_fields::FieldEdit>,
    pub confirm_delete: bool,
    /// The description shows as rendered Markdown until this is set.
    pub editing_note: bool,
    pub focus_note: bool,
    pub new_comment: String,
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
            field_edit: None,
            confirm_delete: false,
            editing_note: false,
            focus_note: false,
            new_comment: String::new(),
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
    },
    RenameProject {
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
    Archive,
    Shortcuts,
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
    NewFromTemplate {
        index: usize,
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
    Collapse(u64, bool),
    Limit(u64),
    ArchiveAll(u64),
    PlaceCard(u64, u64, usize),
    OpenCard(u64),
    /// Ctrl and a click.
    TogglePick(u64),
    /// Shift and a click.
    PickRange(u64),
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
    composer: Option<Composer>,
    list_composer: Option<String>,
    pub(crate) filter: Filter,
    focus_search: bool,
    selected: Option<u64>,
    /// Cards picked with Ctrl or Shift and a click, for acting on together.
    pub(crate) picked: std::collections::BTreeSet<u64>,
    sidebar_hidden: bool,
    notice: Option<(String, f64)>,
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
            Some((fill(t().sync_missing, &[&folder.display()]), 600.0))
        } else if loaded.blocked {
            Some((t().save_file_locked.to_owned(), 600.0))
        } else {
            loaded
                .backup
                .map(|backup| (fill(t().save_file_unreadable, &[&backup.display()]), 60.0))
        };
        Self {
            saved_board: loaded.board.clone(),
            disk_base: loaded.board.clone(),
            disk_stamp: crate::sync::stamp(&path),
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
            focus_search: false,
            selected: None,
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
        self.selected = None;
        self.composer = None;
        self.list_composer = None;
        self.filter.clear();
        self.touch();
    }

    pub(crate) fn open_new_project(&mut self) {
        self.dialog = Dialog::NewProject {
            name: String::new(),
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
            self.composer = Some(Composer {
                column_id,
                title: String::new(),
            });
        }
    }

    pub(crate) fn show_today(&mut self) {
        self.view = View::Today;
        self.selected = None;
    }

    pub(crate) fn open_archive(&mut self) {
        if self.board.active().is_some() {
            self.view = View::Board;
            self.dialog = Dialog::Archive;
        }
    }

    pub(crate) fn open_settings(&mut self) {
        self.dialog = Dialog::Settings(SettingsSection::default());
    }

    pub(crate) fn open_shortcuts(&mut self) {
        self.dialog = Dialog::Shortcuts;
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
        self.notice = Some((text.into(), ctx.input(|input| input.time) + 4.0));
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

        self.ribbon(ui);
        if self.prefs.status_bar {
            self.status_bar(ui);
        }
        self.side_panel(ui);
        match self.view {
            View::Board => self.board_panel(ui),
            View::Today => self.today_panel(ui),
        }
        self.show_dialog(&ctx);
        if matches!(self.dialog, Dialog::None) {
            self.bulk_bar(&ctx);
        }
        self.reminders(&ctx);

        self.watch_save_file(&ctx);
        self.update_check.poll();
        self.poll_quick_add();
        if self.update_check.take_installed() {
            self.restart_into_update();
        }
        let now = ctx.input(|input| input.time);
        if self.dirty {
            // Opening another project is saved, but isn't an undo step.
            self.saved_board.active_project_id = self.board.active_project_id;
            if self.board != self.saved_board {
                self.history.record(&self.saved_board, now);
                self.saved_board = self.board.clone();
            }
            self.dirty = false;
            if !self.save_blocked {
                self.retry_save_at = Some(now);
            }
        }
        // A failed save, e.g. while another program holds the file, is tried
        // again every few seconds instead of being dropped.
        if let Some(at) = self.retry_save_at
            && now >= at
        {
            if store::save(&self.path, &self.board, self.prefs).is_ok() {
                self.note_written();
                self.last_saved = Some(chrono::Local::now().format("%H:%M").to_string());
                self.retry_save_at = None;
            } else {
                if !self
                    .notice
                    .as_ref()
                    .is_some_and(|(text, _)| text == t().save_failed)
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
    pub(crate) fn open_card(&mut self, card_id: u64) {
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
}

impl LevhaApp {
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
