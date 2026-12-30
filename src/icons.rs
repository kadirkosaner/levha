//! Lucide icons (ISC license, assets/Lucide-LICENSE.txt), drawn from a font
//! that holds only the glyphs below. To add one, find its name in Lucide,
//! add it here and to the subset in assets/Lucide.ttf.

use eframe::egui::{Color32, FontFamily, FontId, RichText};

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// An icon as text, for labels and buttons.
pub fn icon(glyph: &str, size: f32, color: Color32) -> RichText {
    RichText::new(glyph).font(font(size)).color(color)
}

pub const BOARD: &str = "\u{e174}"; // square-kanban
pub const TODAY: &str = "\u{e17c}"; // sun
pub const CALENDAR: &str = "\u{e2b9}"; // calendar-days
pub const ARCHIVE: &str = "\u{e045}"; // archive
pub const SEARCH: &str = "\u{e155}"; // search
pub const SETTINGS: &str = "\u{e158}"; // settings
pub const PLUS: &str = "\u{e141}"; // plus
pub const SIDEBAR: &str = "\u{e12e}"; // panel-left
pub const CLOSE: &str = "\u{e1b2}"; // x
pub const CLOCK: &str = "\u{e08b}"; // clock
pub const CHECK: &str = "\u{e070}"; // check
pub const CHECKLIST: &str = "\u{e1d0}"; // list-checks
pub const DESCRIPTION: &str = "\u{e041}"; // align-left
pub const TAG: &str = "\u{e183}"; // tag
pub const COVER: &str = "\u{e1dd}"; // palette
pub const TRASH: &str = "\u{e18e}"; // trash-2
pub const PENCIL: &str = "\u{e1f9}"; // pencil
pub const CHEVRON_LEFT: &str = "\u{e072}"; // chevron-left
pub const CHEVRON_RIGHT: &str = "\u{e073}"; // chevron-right
pub const FILTER: &str = "\u{e465}"; // list-filter
pub const UNDO: &str = "\u{e2a1}"; // undo-2
pub const REDO: &str = "\u{e2a0}"; // redo-2
pub const KEYBOARD: &str = "\u{e284}"; // keyboard
pub const FOLDER_OPEN: &str = "\u{e247}"; // folder-open
pub const DATABASE: &str = "\u{e0b1}"; // database
pub const INFO: &str = "\u{e0fe}"; // info
pub const LANGUAGES: &str = "\u{e103}"; // languages
pub const SLIDERS: &str = "\u{e29a}"; // sliders-horizontal
pub const SAVED: &str = "\u{e226}"; // circle-check
pub const ALERT: &str = "\u{e07b}"; // circle-alert
pub const PROJECT: &str = "\u{e4cb}"; // folder-kanban
pub const RESTORE: &str = "\u{e2cd}"; // archive-restore
pub const HISTORY: &str = "\u{e1f5}"; // history
pub const APPEARANCE: &str = "\u{e2b2}"; // sun-moon
pub const LAYOUT: &str = "\u{e1c1}"; // layout-dashboard
pub const CARD: &str = "\u{e16b}"; // square
pub const DOWNLOAD: &str = "\u{e0b6}"; // download
pub const PAPERCLIP: &str = "\u{e131}"; // paperclip
pub const FILE: &str = "\u{e0c4}"; // file
pub const IMAGE: &str = "\u{e0f9}"; // image
pub const COMMENT: &str = "\u{e11b}"; // message-square
pub const ARROW_RIGHT: &str = "\u{e04d}"; // arrow-right
pub const EXTERNAL: &str = "\u{e0bd}"; // external-link
pub const EYE: &str = "\u{e0be}"; // eye
pub const BELL: &str = "\u{e05d}"; // bell
pub const REPEAT: &str = "\u{e14a}"; // repeat
pub const TABLE: &str = "\u{e2f9}"; // table-2
pub const SORT_UP: &str = "\u{e04e}"; // arrow-up
pub const SORT_DOWN: &str = "\u{e046}"; // arrow-down
pub const BOOKMARK: &str = "\u{e064}"; // bookmark
pub const BOOKMARK_ADD: &str = "\u{e23d}"; // bookmark-plus
pub const CHART: &str = "\u{e2a3}"; // chart-column
pub const TIMER: &str = "\u{e1e0}"; // timer
pub const PLAY: &str = "\u{e140}"; // play
pub const LOCK: &str = "\u{e10f}"; // lock
pub const LINK: &str = "\u{e108}"; // link
pub const LIST_TODO: &str = "\u{e4c8}"; // list-todo
pub const FLAG: &str = "\u{e0d6}"; // flag
pub const TIMELINE: &str = "\u{e629}"; // chart-gantt
pub const RULE: &str = "\u{e1b4}"; // zap
pub const PRINT: &str = "\u{e145}"; // printer
pub const GRIP: &str = "\u{e0ee}"; // grip-vertical
pub const PARTS: &str = "\u{e40d}"; // list-tree
pub const HOURGLASS: &str = "\u{e296}"; // hourglass
pub const COLUMNS: &str = "\u{e09d}"; // columns-3
pub const STAR: &str = "\u{e17a}"; // star
pub const WAND: &str = "\u{e35b}"; // wand-sparkles
pub const CIRCLE: &str = "\u{e07a}"; // circle
pub const CHEVRON_UP: &str = "\u{e074}"; // chevron-up
pub const CHEVRON_DOWN: &str = "\u{e071}"; // chevron-down
