//! Interface languages. Every language fills in the same `Strings`, one file
//! per language, so a missing translation is a compile error. To add a
//! language, add a `Lang` variant and a file with its `Strings` constant.
//!
//! The chosen language lives in a global so drawing code can call `t()`
//! without passing it around.

use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

mod az;
mod bg;
mod ca;
mod cs;
mod da;
mod de;
mod el;
mod en;
mod es;
mod et;
mod fi;
mod fr;
mod hr;
mod hu;
mod id;
mod it;
mod ja;
mod kk;
mod ko;
mod lt;
mod lv;
mod nb;
mod nl;
mod pl;
mod pt;
mod ro;
mod ru;
mod sk;
mod sl;
mod sr;
mod sv;
mod tr;
mod uk;
mod vi;
mod zh;
mod zh_hant;

pub use az::AZ;
pub use bg::BG;
pub use ca::CA;
pub use cs::CS;
pub use da::DA;
pub use de::DE;
pub use el::EL;
pub use en::EN;
pub use es::ES;
pub use et::ET;
pub use fi::FI;
pub use fr::FR;
pub use hr::HR;
pub use hu::HU;
pub use id::ID;
pub use it::IT;
pub use ja::JA;
pub use kk::KK;
pub use ko::KO;
pub use lt::LT;
pub use lv::LV;
pub use nb::NB;
pub use nl::NL;
pub use pl::PL;
pub use pt::PT;
pub use ro::RO;
pub use ru::RU;
pub use sk::SK;
pub use sl::SL;
pub use sr::SR;
pub use sv::SV;
pub use tr::TR;
pub use uk::UK;
pub use vi::VI;
pub use zh::ZH;
pub use zh_hant::ZH_HANT;

/// Interface languages, the first two apart from the rest, which go by their own
/// names. The order here is the order in the picker, and each
/// variant's position is how it is kept in `CURRENT`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    #[default]
    Tr,
    En,
    Az,
    Id,
    Ca,
    Cs,
    Da,
    De,
    Et,
    Es,
    Fr,
    Hr,
    It,
    Lv,
    Lt,
    Hu,
    Nl,
    Nb,
    Pl,
    /// Brazilian Portuguese.
    Pt,
    Ro,
    Sk,
    Sl,
    /// Serbian in Latin letters.
    Sr,
    Fi,
    Sv,
    Vi,
    El,
    Bg,
    Kk,
    Ru,
    Uk,
    Ja,
    /// Simplified Chinese.
    Zh,
    /// Traditional Chinese.
    ZhHant,
    Ko,
}

impl Lang {
    pub const ALL: [Lang; 36] = [
        Lang::Tr,
        Lang::En,
        Lang::Az,
        Lang::Id,
        Lang::Ca,
        Lang::Cs,
        Lang::Da,
        Lang::De,
        Lang::Et,
        Lang::Es,
        Lang::Fr,
        Lang::Hr,
        Lang::It,
        Lang::Lv,
        Lang::Lt,
        Lang::Hu,
        Lang::Nl,
        Lang::Nb,
        Lang::Pl,
        Lang::Pt,
        Lang::Ro,
        Lang::Sk,
        Lang::Sl,
        Lang::Sr,
        Lang::Fi,
        Lang::Sv,
        Lang::Vi,
        Lang::El,
        Lang::Bg,
        Lang::Kk,
        Lang::Ru,
        Lang::Uk,
        Lang::Ja,
        Lang::Zh,
        Lang::ZhHant,
        Lang::Ko,
    ];

    /// The language's name in that language, for the picker.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Tr => "Türkçe",
            Lang::En => "English",
            Lang::Az => "Azərbaycanca",
            Lang::Id => "Bahasa Indonesia",
            Lang::Ca => "Català",
            Lang::Cs => "Čeština",
            Lang::Da => "Dansk",
            Lang::De => "Deutsch",
            Lang::Et => "Eesti",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::Hr => "Hrvatski",
            Lang::It => "Italiano",
            Lang::Lv => "Latviešu",
            Lang::Lt => "Lietuvių",
            Lang::Hu => "Magyar",
            Lang::Nl => "Nederlands",
            Lang::Nb => "Norsk (bokmål)",
            Lang::Pl => "Polski",
            Lang::Pt => "Português (Brasil)",
            Lang::Ro => "Română",
            Lang::Sk => "Slovenčina",
            Lang::Sl => "Slovenščina",
            Lang::Sr => "Srpski",
            Lang::Fi => "Suomi",
            Lang::Sv => "Svenska",
            Lang::Vi => "Tiếng Việt",
            Lang::El => "Ελληνικά",
            Lang::Bg => "Български",
            Lang::Kk => "Қазақша",
            Lang::Ru => "Русский",
            Lang::Uk => "Українська",
            Lang::Ja => "日本語",
            Lang::Zh => "简体中文",
            Lang::ZhHant => "繁體中文",
            Lang::Ko => "한국어",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::Tr => &TR,
            Lang::En => &EN,
            Lang::Az => &AZ,
            Lang::Id => &ID,
            Lang::Ca => &CA,
            Lang::Cs => &CS,
            Lang::Da => &DA,
            Lang::De => &DE,
            Lang::Et => &ET,
            Lang::Es => &ES,
            Lang::Fr => &FR,
            Lang::Hr => &HR,
            Lang::It => &IT,
            Lang::Lv => &LV,
            Lang::Lt => &LT,
            Lang::Hu => &HU,
            Lang::Nl => &NL,
            Lang::Nb => &NB,
            Lang::Pl => &PL,
            Lang::Pt => &PT,
            Lang::Ro => &RO,
            Lang::Sk => &SK,
            Lang::Sl => &SL,
            Lang::Sr => &SR,
            Lang::Fi => &FI,
            Lang::Sv => &SV,
            Lang::Vi => &VI,
            Lang::El => &EL,
            Lang::Bg => &BG,
            Lang::Kk => &KK,
            Lang::Ru => &RU,
            Lang::Uk => &UK,
            Lang::Ja => &JA,
            Lang::Zh => &ZH,
            Lang::ZhHant => &ZH_HANT,
            Lang::Ko => &KO,
        }
    }

    /// Chinese, Japanese and Korean need a system font; see `app::install_fonts`.
    pub fn is_cjk(self) -> bool {
        matches!(self, Lang::Ja | Lang::Zh | Lang::ZhHant | Lang::Ko)
    }

    /// Whether a date puts a full stop after the day, as in "20. November".
    fn dots_the_day(self) -> bool {
        matches!(
            self,
            Lang::Cs
                | Lang::Da
                | Lang::De
                | Lang::Et
                | Lang::Fi
                | Lang::Hr
                | Lang::Lv
                | Lang::Nb
                | Lang::Sk
                | Lang::Sl
                | Lang::Sr
        )
    }

    /// The computer's language when Levha speaks it, English otherwise.
    pub fn from_system() -> Lang {
        Self::from_locale(sys_locale::get_locale().as_deref().unwrap_or(""))
    }

    /// Picks by the language part of a locale such as "de-DE" or "zh_CN".
    pub fn from_locale(locale: &str) -> Lang {
        let code = locale
            .split(['-', '_', '.'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let traditional = locale.split(['-', '_', '.']).any(|part| {
            matches!(
                part.to_ascii_lowercase().as_str(),
                "hant" | "tw" | "hk" | "mo"
            )
        });
        match code.as_str() {
            "tr" => Lang::Tr,
            "az" => Lang::Az,
            "id" => Lang::Id,
            "ca" => Lang::Ca,
            "cs" => Lang::Cs,
            "da" => Lang::Da,
            "de" => Lang::De,
            "et" => Lang::Et,
            "es" => Lang::Es,
            "fr" => Lang::Fr,
            "hr" => Lang::Hr,
            "it" => Lang::It,
            "lv" => Lang::Lv,
            "lt" => Lang::Lt,
            "hu" => Lang::Hu,
            "nl" => Lang::Nl,
            "nb" | "no" | "nn" => Lang::Nb,
            "pl" => Lang::Pl,
            "pt" => Lang::Pt,
            "ro" => Lang::Ro,
            "sk" => Lang::Sk,
            "sl" => Lang::Sl,
            "sr" => Lang::Sr,
            "fi" => Lang::Fi,
            "sv" => Lang::Sv,
            "vi" => Lang::Vi,
            "el" => Lang::El,
            "bg" => Lang::Bg,
            "kk" => Lang::Kk,
            "ru" => Lang::Ru,
            "uk" => Lang::Uk,
            "ja" => Lang::Ja,
            // Taiwan, Hong Kong and Macau write the traditional characters.
            "zh" if traditional => Lang::ZhHant,
            "zh" => Lang::Zh,
            "ko" => Lang::Ko,
            _ => Lang::En,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    Lang::ALL
        .get(CURRENT.load(Ordering::Relaxed) as usize)
        .copied()
        .unwrap_or_default()
}

/// The strings of the current language.
pub fn t() -> &'static Strings {
    current().strings()
}

/// Fills each `{}` in a template with the next argument.
pub fn fill(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut args = args.iter();
    let mut parts = template.split("{}");
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    for part in parts {
        if let Some(arg) = args.next() {
            out.push_str(&arg.to_string());
        }
        out.push_str(part);
    }
    out
}

/// Upper case by the language's rules: Turkish and Azerbaijani turn i into İ,
/// not I, and Greek capitals carry no accents.
pub fn upper(text: &str) -> String {
    match current() {
        Lang::Tr | Lang::Az => text
            .chars()
            .flat_map(|c| match c {
                'i' => vec!['İ'],
                'ı' => vec!['I'],
                _ => c.to_uppercase().collect(),
            })
            .collect(),
        Lang::El => text
            .to_uppercase()
            .chars()
            .map(|c| match c {
                'Ά' => 'Α',
                'Έ' => 'Ε',
                'Ή' => 'Η',
                'Ί' => 'Ι',
                'Ό' => 'Ο',
                'Ύ' => 'Υ',
                'Ώ' => 'Ω',
                _ => c,
            })
            .collect(),
        _ => text.to_uppercase(),
    }
}

/// A short date such as "20 Kas", "Nov 20" or "11月20日"; the year is added
/// when it isn't `today`'s year.
pub fn format_day_in(lang: Lang, date: NaiveDate, today: NaiveDate) -> String {
    let month = lang.strings().months_short[date.month0() as usize];
    let (day, year) = (date.day(), date.year());
    let same_year = year == today.year();
    match (lang, same_year) {
        (Lang::En, true) => format!("{month} {day}"),
        (Lang::En, false) => format!("{month} {day}, {year}"),
        (lang, true) if lang.dots_the_day() => format!("{day}. {month}"),
        (lang, false) if lang.dots_the_day() => format!("{day}. {month} {year}"),
        (Lang::Hu, true) => format!("{month} {day}."),
        (Lang::Hu, false) => format!("{year}. {month} {day}."),
        (Lang::Lt, true) => format!("{month} {day} d."),
        (Lang::Lt, false) => format!("{year} m. {month} {day} d."),
        (Lang::Ja | Lang::Zh | Lang::ZhHant, true) => format!("{month}{day}日"),
        (Lang::Ja | Lang::Zh | Lang::ZhHant, false) => format!("{year}年{month}{day}日"),
        (Lang::Ko, true) => format!("{month} {day}일"),
        (Lang::Ko, false) => format!("{year}년 {month} {day}일"),
        (_, true) => format!("{day} {month}"),
        (_, false) => format!("{day} {month} {year}"),
    }
}

/// A month title such as "Kasım 2026", "November 2026" or "2026年 11月".
pub fn format_month_in(lang: Lang, date: NaiveDate) -> String {
    let month = lang.strings().months[date.month0() as usize];
    let year = date.year();
    match lang {
        Lang::Ja | Lang::Zh | Lang::ZhHant => format!("{year}年 {month}"),
        Lang::Ko => format!("{year}년 {month}"),
        Lang::Vi => format!("{month}, {year}"),
        Lang::Hu => format!("{year}. {month}"),
        Lang::Lt => format!("{year} m. {month}"),
        _ => format!("{month} {year}"),
    }
}

/// A full date such as "20 Kasım 2026", "November 20, 2026" or "2026年11月20日".
pub fn format_long_in(lang: Lang, date: NaiveDate) -> String {
    let month = lang.strings().months_in_date[date.month0() as usize];
    let (day, year) = (date.day(), date.year());
    match lang {
        Lang::En => format!("{month} {day}, {year}"),
        Lang::Hr | Lang::Sr => format!("{day}. {month} {year}."),
        Lang::Lv => format!("{year}. gada {day}. {month}"),
        lang if lang.dots_the_day() => format!("{day}. {month} {year}"),
        Lang::Es | Lang::Pt => format!("{day} de {month} de {year}"),
        // The month brings its own "de" or "d’".
        Lang::Ca => format!("{day} {month} de {year}"),
        Lang::Bg => format!("{day} {month} {year} г."),
        Lang::Kk => format!("{year} ж. {day} {month}"),
        Lang::Hu => format!("{year}. {month} {day}."),
        Lang::Lt => format!("{year} m. {month} {day} d."),
        Lang::Vi => format!("{day} {month}, {year}"),
        Lang::Ja | Lang::Zh | Lang::ZhHant => format!("{year}年{month}{day}日"),
        Lang::Ko => format!("{year}년 {month} {day}일"),
        _ => format!("{day} {month} {year}"),
    }
}

pub struct Strings {
    // Dates
    pub months_short: [&'static str; 12],
    pub months: [&'static str; 12],
    /// The month as it is written inside a full date. Differs from `months`
    /// where the language declines it, e.g. Russian "ноября" against "ноябрь".
    pub months_in_date: [&'static str; 12],
    /// Monday first.
    pub weekdays: [&'static str; 7],
    pub prev_month: &'static str,
    pub next_month: &'static str,

    // New boards
    pub default_columns: [&'static str; 3],
    pub default_labels: [&'static str; 6],
    pub untitled_project: &'static str,
    pub sample_project: &'static str,
    pub sample_cards: [(&'static str, &'static str); 4],
    pub sample_checklist: [&'static str; 4],

    // Themes, colors, grounds
    pub theme_names: [&'static str; 4],
    pub theme_blurbs: [&'static str; 4],
    pub color_names: [&'static str; 10],
    pub ground_names: [&'static str; 4],

    // Notices
    pub save_file_unreadable: &'static str,
    pub save_failed: &'static str,
    pub nothing_to_undo: &'static str,
    pub nothing_to_redo: &'static str,
    pub card_archived: &'static str,
    pub cards_archived: &'static str,
    pub too_many_lists: &'static str,

    // Sidebar
    pub today: &'static str,
    pub today_hint: &'static str,
    pub projects: &'static str,
    pub new_project: &'static str,
    pub show_sidebar: &'static str,

    // Shared words
    pub rename: &'static str,
    pub cannot_draw: &'static str,
    pub item_deleted: &'static str,
    pub cards_hidden: &'static str,
    pub add_on_day: &'static str,
    pub table_no_cards: &'static str,
    pub nothing_overdue: &'static str,
    pub next_days: &'static str,
    pub pick_date_first: &'static str,
    pub file_missing: &'static str,
    pub attachment_removed: &'static str,
    pub comment_deleted: &'static str,
    pub checklist_deleted: &'static str,
    pub completed: &'static str,
    pub side_date: &'static str,
    pub edit_fields: &'static str,
    pub empty_fields: &'static str,
    pub hide_history: &'static str,
    pub show_history: &'static str,
    pub comments: &'static str,
    pub reminder_none: &'static str,
    pub portable_how: &'static str,
    pub one_option_per_line: &'static str,
    pub field_kind_fixed: &'static str,
    pub card_deleted: &'static str,
    pub field_deleted: &'static str,
    pub label_deleted: &'static str,
    pub on_cards: &'static str,
    pub export_short: &'static str,
    pub choose_file: &'static str,
    pub section_transfer: &'static str,
    pub no_match_in_list: &'static str,
    pub card_done: &'static str,
    pub select_card: &'static str,
    pub duplicate: &'static str,
    pub next_week: &'static str,
    pub mark_undone: &'static str,
    pub matches: &'static str,
    pub add_from_template: &'static str,
    pub undo_action: &'static str,
    pub filter_no_label: &'static str,
    pub filter_no_date: &'static str,
    pub clear_search: &'static str,
    pub blank_project: &'static str,
    pub start_from: &'static str,
    pub move_down: &'static str,
    pub move_up: &'static str,
    pub list_menu: &'static str,
    pub project_menu: &'static str,
    pub hide_sidebar: &'static str,
    pub search_everything_hint: &'static str,
    pub search_everything: &'static str,
    pub rename_hint: &'static str,
    pub save: &'static str,
    pub cancel: &'static str,
    pub close: &'static str,
    pub delete: &'static str,
    pub add: &'static str,
    pub back: &'static str,
    pub tomorrow: &'static str,

    // Board header
    pub board_meta: &'static str,
    pub archive_count: &'static str,
    pub undo_menu: &'static str,
    pub redo_menu: &'static str,
    pub shortcuts_menu: &'static str,
    pub delete_project_menu: &'static str,
    pub board_ground: &'static str,
    pub filter: &'static str,
    pub filter_count: &'static str,
    pub search_hint: &'static str,
    pub sample_tip: &'static str,
    pub got_it: &'static str,

    // Filter
    pub label: &'static str,
    pub due_date: &'static str,
    pub all: &'static str,
    pub overdue_cards: &'static str,
    pub due_today_or_tomorrow: &'static str,
    pub done_cards: &'static str,
    pub clear_filter: &'static str,

    // Lists
    pub expand_list: &'static str,
    pub collapse_list: &'static str,
    pub card_limit_menu: &'static str,
    pub add_list_right: &'static str,
    pub move_left: &'static str,
    pub move_right: &'static str,
    pub archive_all: &'static str,
    pub delete_list_menu: &'static str,
    pub add_card_button: &'static str,
    pub card_title_hint: &'static str,
    pub add_card: &'static str,
    pub one_card_per_line: &'static str,
    pub add_list_button: &'static str,
    pub list_name: &'static str,
    pub add_list: &'static str,

    // Today view
    pub today_empty: &'static str,
    pub today_empty_hint: &'static str,

    // Dialogs
    pub new_project_hint: &'static str,
    pub project_name: &'static str,
    pub project_name_example: &'static str,
    pub create: &'static str,
    pub rename_project: &'static str,
    pub add_list_hint: &'static str,
    pub list_name_example: &'static str,
    pub rename_list: &'static str,
    pub delete_project_title: &'static str,
    pub delete_project_body: &'static str,
    pub delete_project: &'static str,
    pub list_fallback: &'static str,
    pub delete_list_title: &'static str,
    pub delete_list_body: &'static str,
    pub delete_list: &'static str,
    pub card_limit: &'static str,
    pub card_limit_body: &'static str,
    pub card_limit_example: &'static str,

    // Archive
    pub archive: &'static str,
    pub archive_hint: &'static str,
    pub archive_empty: &'static str,
    pub archived_from: &'static str,
    pub archived_from_deleted: &'static str,
    pub restore: &'static str,

    // Settings
    pub appearance: &'static str,
    pub language: &'static str,
    pub open_folder: &'static str,

    // Shortcuts
    pub shortcuts_title: &'static str,
    pub shortcuts: [(&'static str, &'static str); 17],
    pub shortcuts_note: &'static str,

    // Empty board
    pub first_project: &'static str,
    pub first_project_body: &'static str,
    pub create_project: &'static str,

    // Card window
    pub close_esc: &'static str,
    pub labels: &'static str,
    pub mark_done: &'static str,
    pub description: &'static str,
    pub description_hint: &'static str,
    pub checklist: &'static str,
    pub delete_checklist: &'static str,
    pub delete_item: &'static str,
    pub add_item_hint: &'static str,
    pub side_label: &'static str,
    pub side_due: &'static str,
    pub side_cover: &'static str,
    pub side_checklist: &'static str,
    pub card: &'static str,
    pub archive_card: &'static str,
    pub archive_card_hint: &'static str,
    pub delete_card_menu: &'static str,
    pub edit_label: &'static str,
    pub new_label_button: &'static str,
    pub new_label: &'static str,
    pub name: &'static str,
    pub optional: &'static str,
    pub color: &'static str,
    pub label_delete_hint: &'static str,
    pub one_week: &'static str,
    pub remove_date: &'static str,
    pub due_time: &'static str,
    pub start_date: &'static str,
    pub due_tab: &'static str,
    pub remove_start: &'static str,
    pub cover_color: &'static str,
    pub remove_cover: &'static str,

    // Card front
    pub due_done: &'static str,
    pub due_overdue: &'static str,
    pub due_soon: &'static str,
    pub has_description: &'static str,

    // Settings window
    pub settings: &'static str,
    pub settings_hint: &'static str,
    pub section_general: &'static str,
    pub section_hotkeys: &'static str,
    pub section_data: &'static str,
    pub section_about: &'static str,
    pub language_desc: &'static str,
    pub start_today: &'static str,
    pub start_today_desc: &'static str,
    pub theme: &'static str,
    pub theme_desc: &'static str,
    pub zoom: &'static str,
    pub zoom_desc: &'static str,
    pub zoom_options: [&'static str; 3],
    pub compact_title: &'static str,
    pub compact_desc: &'static str,
    pub label_names_title: &'static str,
    pub label_names_desc: &'static str,
    pub status_bar_title: &'static str,
    pub status_bar_desc: &'static str,
    pub list_width_title: &'static str,
    pub list_width_desc: &'static str,
    pub list_width_options: [&'static str; 3],
    pub data_folder: &'static str,
    pub data_folder_desc: &'static str,
    pub backups_title: &'static str,
    pub backups_desc: &'static str,
    pub backup_now: &'static str,
    pub backup_made: &'static str,
    pub backup_failed: &'static str,
    pub no_backups: &'static str,
    pub restore_backup: &'static str,
    pub restored_backup: &'static str,
    pub backup_unreadable: &'static str,
    pub about_body: &'static str,
    pub version: &'static str,
    pub credits: &'static str,

    // Ribbon, palette, status bar
    pub ribbon_board: &'static str,
    pub palette_hint: &'static str,
    pub palette_commands: &'static str,
    pub palette_cards: &'static str,
    pub palette_empty: &'static str,
    pub palette_footer: &'static str,
    pub cmd_new_card: &'static str,
    pub cmd_toggle_sidebar: &'static str,
    pub cmd_toggle_compact: &'static str,
    pub cmd_theme: &'static str,
    pub cmd_language: &'static str,
    pub status_overdue: &'static str,
    pub status_saved: &'static str,

    // Card 2.0: attachments, Markdown, comments, history
    pub attachments: &'static str,
    pub side_attachment: &'static str,
    pub add_file: &'static str,
    pub drop_files: &'static str,
    pub attach_hint: &'static str,
    pub attach_too_big: &'static str,
    pub attach_failed: &'static str,
    pub attach_limit: &'static str,
    pub attachment_missing: &'static str,
    pub open_file: &'static str,
    pub show_in_folder: &'static str,
    pub make_cover: &'static str,
    pub remove_attachment: &'static str,
    pub edit: &'static str,
    pub preview: &'static str,
    pub markdown_help: &'static str,
    pub card_link_missing: &'static str,
    pub comment_hint: &'static str,
    pub comment_button: &'static str,
    pub delete_comment: &'static str,
    pub act_created: &'static str,
    pub act_moved: &'static str,
    pub act_archived: &'static str,
    pub act_restored: &'static str,
    pub act_completed: &'static str,
    pub attachments_count: &'static str,
    pub comments_count: &'static str,

    // Time: calendar, reminders, repeating cards, tray
    pub calendar: &'static str,
    pub no_due_date: &'static str,
    pub no_due_date_hint: &'static str,
    pub reminder: &'static str,
    pub reminder_at: &'static str,
    pub repeat: &'static str,
    pub repeat_hint: &'static str,
    pub reminder_due_text: &'static str,
    pub snooze: &'static str,
    pub open_card: &'static str,
    pub mark_complete: &'static str,
    pub reminders_more: &'static str,
    pub tray_title: &'static str,
    pub tray_desc: &'static str,
    // The tray menu exists on Windows only.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub tray_show: &'static str,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub tray_quit: &'static str,
    pub quick_add: &'static str,
    pub quick_add_placeholder: &'static str,
    pub quick_added: &'static str,
    pub fields: &'static str,
    pub new_field: &'static str,
    pub field_text: &'static str,
    pub field_number: &'static str,
    pub field_choice: &'static str,
    pub field_options: &'static str,
    pub field_not_number: &'static str,
    pub fields_hint: &'static str,
    pub csv_done: &'static str,
    pub csv_title: &'static str,
    pub csv_desc: &'static str,
    pub csv_button: &'static str,
    pub archive_search: &'static str,
    pub archive_no_match: &'static str,
    pub project_settings: &'static str,
    pub project_color: &'static str,
    pub notifications_title: &'static str,
    pub notifications_desc: &'static str,
    /// The day, 1, 2 and 7 days before the due date.
    pub reminder_options: [&'static str; 4],
    /// Never, then `Repeat::ALL` in order.
    pub repeat_options: [&'static str; 4],

    // Import from Trello
    pub import_trello: &'static str,
    pub import_title: &'static str,
    pub import_desc: &'static str,
    pub import_hint: &'static str,
    pub import_archived: &'static str,
    pub import_button: &'static str,
    pub import_failed: &'static str,
    pub import_done: &'static str,
    /// Lists, cards, checklist items, comments: the counts in the import preview.
    pub import_stats: [&'static str; 4],

    // Export / restore Levha JSON
    pub export_title: &'static str,
    pub export_desc: &'static str,
    pub export_button: &'static str,
    pub export_done: &'static str,
    pub export_failed: &'static str,
    pub restore_file: &'static str,
    pub restore_file_desc: &'static str,

    // Table view
    pub table: &'static str,
    pub created_column: &'static str,
    pub group_by_list: &'static str,
    pub table_empty: &'static str,
    pub table_count: &'static str,

    // First start
    pub welcome_title: &'static str,
    pub welcome_body: &'static str,
    pub continue_button: &'static str,

    // Advanced search and multi-select
    pub saved_searches: &'static str,
    pub save_search: &'static str,
    pub save_search_hint: &'static str,
    pub search_name: &'static str,
    pub remove_saved: &'static str,
    pub search_help: &'static str,
    pub selected_count: &'static str,
    pub move_to: &'static str,
    pub clear_selection: &'static str,
    pub cards_moved: &'static str,
    pub save_file_locked: &'static str,
    pub empty_list: &'static str,

    // Sync folder (2.0)
    pub sync_title: &'static str,
    pub sync_desc: &'static str,
    pub sync_off: &'static str,
    pub sync_on: &'static str,
    pub sync_choose: &'static str,
    pub sync_change: &'static str,
    pub sync_stop: &'static str,
    pub sync_started: &'static str,
    pub sync_joined: &'static str,
    pub sync_stopped: &'static str,
    pub sync_missing: &'static str,
    pub sync_failed: &'static str,
    pub sync_changes_in: &'static str,
    pub sync_copy_merged: &'static str,

    // Summary view
    pub summary: &'static str,
    pub done_this_week: &'static str,
    pub overdue_count_title: &'static str,
    pub open_cards: &'static str,
    pub due_this_week: &'static str,
    pub done_per_week: &'static str,
    pub cards_per_list: &'static str,
    pub most_overdue: &'static str,
    pub summary_empty: &'static str,

    // Templates, portable mode, update check (1.7)
    pub save_as_template: &'static str,
    pub save_template_hint: &'static str,
    pub template_saved: &'static str,
    pub delete_template: &'static str,
    pub portable_mode: &'static str,
    pub portable_desc: &'static str,
    pub update_check_title: &'static str,
    pub update_check_desc: &'static str,
    pub update_available: &'static str,
    pub update_up_to_date: &'static str,
    pub update_failed: &'static str,
    pub check_for_updates: &'static str,
    pub open_release_page: &'static str,
    pub update_install: &'static str,
    pub update_installing: &'static str,
    pub update_install_failed: &'static str,

    // Card templates (1.8)
    pub save_as_card_template: &'static str,
    pub save_card_template_hint: &'static str,
    pub card_template_saved: &'static str,
    pub new_from_card_template: &'static str,
    pub delete_card_template: &'static str,
    pub card_from_template: &'static str,
    /// Saving one more template or search than fits.
    pub limit_reached: &'static str,
    pub lists: &'static str,
    pub new_quick_list: &'static str,
    pub new_quick_list_hint: &'static str,
    pub quick_list_name: &'static str,
    pub rename_quick_list: &'static str,
    pub delete_quick_list: &'static str,
    pub quick_list_deleted: &'static str,
    pub quick_item_hint: &'static str,
    pub quick_list_empty: &'static str,
    pub quick_list_empty_hint: &'static str,
    pub ticked_items: &'static str,
    pub clear_ticked: &'static str,
    pub untick_all: &'static str,
    pub ticked_cleared: &'static str,
    pub edit_item: &'static str,
    pub show_checklist: &'static str,
    pub hide_checklist: &'static str,
    pub timeline: &'static str,
    pub timeline_zoom: [&'static str; 3],
    pub timeline_earlier: &'static str,
    pub timeline_later: &'static str,
    pub timeline_set: &'static str,
    pub timeline_drag: &'static str,
    pub timeline_empty: &'static str,
    pub timeline_empty_hint: &'static str,
    pub priority: &'static str,
    pub priority_names: [&'static str; 4],
    pub side_links: &'static str,
    pub side_time: &'static str,
    pub links: &'static str,
    pub waits_for: &'static str,
    pub part_of: &'static str,
    pub parts: &'static str,
    pub link_kinds: [&'static str; 3],
    pub link_kind_hints: [&'static str; 3],
    pub find_card: &'static str,
    pub no_cards_found: &'static str,
    pub add_part_hint: &'static str,
    pub remove_link: &'static str,
    pub link_refused: &'static str,
    pub waiting_hint: &'static str,
    pub parts_count: &'static str,
    pub estimate: &'static str,
    pub estimate_hint: &'static str,
    pub time_worked: &'static str,
    pub start_timer: &'static str,
    pub stop_timer: &'static str,
    pub add_time: &'static str,
    pub remove_time: &'static str,
    pub timer_running: &'static str,
    pub repeat_every: &'static str,
    pub repeat_units: [&'static str; 3],
    pub repeat_every_n: [&'static str; 3],
    pub weekdays_only: &'static str,
    pub item_date: &'static str,
    pub item_to_card: &'static str,
    pub item_now_card: &'static str,
    pub drag_to_order: &'static str,
    pub rules: &'static str,
    pub rules_hint: &'static str,
    pub rules_ready: &'static str,
    pub new_rule: &'static str,
    pub rule_when: &'static str,
    pub rule_then: &'static str,
    pub cause_names: [&'static str; 4],
    pub cause_texts: [&'static str; 4],
    pub effect_names: [&'static str; 7],
    pub effect_texts: [&'static str; 7],
    pub days_label: &'static str,
    pub rule_deleted: &'static str,
    pub my_day: &'static str,
    pub my_day_hint: &'static str,
    pub add_to_my_day: &'static str,
    pub remove_from_my_day: &'static str,
    pub move_to_project: &'static str,
    pub card_moved_to: &'static str,
    pub time_this_week: &'static str,
    pub time_last_week: &'static str,
    pub time_all: &'static str,
    pub time_by_project: &'static str,
    pub time_by_card: &'static str,
    pub no_time_yet: &'static str,
    pub sort_list: &'static str,
    pub sort_choices: [&'static str; 5],
    pub list_sorted: &'static str,
    pub typed_words_hint: &'static str,
    pub quick_add_smart_hint: &'static str,
    pub columns_button: &'static str,
    pub print: &'static str,
    pub print_failed: &'static str,
    pub edit_title: &'static str,
    pub done_on_board: &'static str,
    pub paste_hint: &'static str,
    pub pasted_image: &'static str,
    pub image_pasted: &'static str,
    pub paste_where: &'static str,
    pub week: &'static str,
    pub month: &'static str,
    pub prev_week: &'static str,
    pub all_day: &'static str,
    pub small_window: &'static str,
    pub open_small_window: &'static str,
    pub small_window_hint: &'static str,
    pub focus: &'static str,
    pub focus_work: &'static str,
    pub focus_break: &'static str,
    pub focus_unit: &'static str,
    pub focus_start: &'static str,
    pub focus_stop: &'static str,
    pub focus_add: &'static str,
    pub focus_over: &'static str,
    pub focus_break_now: &'static str,
    pub focus_break_over: &'static str,
    pub focus_again: &'static str,
    pub focus_title: &'static str,
    pub focus_desc: &'static str,
    pub ics_title: &'static str,
    pub ics_desc: &'static str,
    pub ics_project: &'static str,
    pub ics_all: &'static str,
    pub ics_empty: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_fill_in_order() {
        assert_eq!(fill(TR.board_meta, &[&3, &4]), "3 liste · 4 kart");
        assert_eq!(fill(EN.board_meta, &[&3, &4]), "3 lists · 4 cards");
        assert_eq!(fill("{} and {}", &[&"a"]), "a and ");
    }

    #[test]
    fn dates_follow_each_language() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let next_year = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        assert_eq!(format_day_in(Lang::Tr, day, day), "20 Kas");
        assert_eq!(format_day_in(Lang::Tr, day, next_year), "20 Kas 2026");
        assert_eq!(format_day_in(Lang::En, day, day), "Nov 20");
        assert_eq!(format_day_in(Lang::En, day, next_year), "Nov 20, 2026");
        assert_eq!(format_long_in(Lang::Tr, day), "20 Kasım 2026");
        assert_eq!(format_long_in(Lang::En, day), "November 20, 2026");
    }

    #[test]
    fn turkish_upper_case_keeps_the_dot_on_i() {
        // Tests share the global language, and none sets it away from Turkish.
        assert_eq!(current(), Lang::Tr);
        assert_eq!(upper("Etiketler"), "ETİKETLER");
        assert_eq!(upper("ışık"), "IŞIK");
    }

    #[test]
    fn the_computer_language_picks_a_known_language_or_english() {
        assert_eq!(Lang::from_locale("tr-TR"), Lang::Tr);
        assert_eq!(Lang::from_locale("TR"), Lang::Tr);
        assert_eq!(Lang::from_locale("en-US"), Lang::En);
        assert_eq!(Lang::from_locale("de-DE"), Lang::De);
        assert_eq!(Lang::from_locale("pt_BR.UTF-8"), Lang::Pt);
        assert_eq!(Lang::from_locale("zh-Hans-CN"), Lang::Zh);
        assert_eq!(Lang::from_locale("ja-JP"), Lang::Ja);
        assert_eq!(Lang::from_locale("ko-KR"), Lang::Ko);
        assert_eq!(Lang::from_locale("uk-UA"), Lang::Uk);
        assert_eq!(Lang::from_locale("zh-TW"), Lang::ZhHant);
        assert_eq!(Lang::from_locale("zh-Hant-HK"), Lang::ZhHant);
        assert_eq!(Lang::from_locale("no"), Lang::Nb);
        assert_eq!(Lang::from_locale("ar-SA"), Lang::En);
        assert_eq!(Lang::from_locale(""), Lang::En);
    }

    #[test]
    fn the_order_in_all_matches_the_stored_index() {
        for (index, lang) in Lang::ALL.into_iter().enumerate() {
            assert_eq!(lang as usize, index);
        }
    }

    #[test]
    fn dates_in_more_languages() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let next_year = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        assert_eq!(format_day_in(Lang::Ja, day, day), "11月20日");
        assert_eq!(format_long_in(Lang::Zh, day), "2026年11月20日");
        assert_eq!(format_day_in(Lang::Ko, day, next_year), "2026년 11월 20일");
        assert_eq!(format_long_in(Lang::Ru, day), "20 ноября 2026");
        assert_eq!(format_long_in(Lang::Pl, day), "20 listopada 2026");
        assert_eq!(format_long_in(Lang::Es, day), "20 de noviembre de 2026");
        assert!(format_day_in(Lang::De, day, day).starts_with("20. "));
        assert_eq!(format_long_in(Lang::Hu, day), "2026. november 20.");
        assert_eq!(format_long_in(Lang::Lt, day), "2026 m. lapkričio 20 d.");
        assert_eq!(format_long_in(Lang::Lv, day), "2026. gada 20. novembris");
        assert_eq!(format_long_in(Lang::Ca, day), "20 de novembre de 2026");
        assert_eq!(format_long_in(Lang::Sk, day), "20. novembra 2026");
        assert_eq!(format_long_in(Lang::El, day), "20 Νοεμβρίου 2026");
        assert_eq!(format_long_in(Lang::Uk, day), "20 листопада 2026");
        assert_eq!(format_long_in(Lang::Cs, day), "20. listopadu 2026");
        assert_eq!(format_long_in(Lang::Vi, day), "20 tháng 11, 2026");
        assert_eq!(format_month_in(Lang::Vi, day), "Tháng 11, 2026");
    }

    #[test]
    fn every_template_has_the_same_number_of_slots_in_every_language() {
        let slots = |s: &str| s.matches("{}").count();
        let templates: [fn(&Strings) -> &'static str; 42] = [
            |s| s.cannot_draw,
            |s| s.save_file_unreadable,
            |s| s.cards_archived,
            |s| s.board_meta,
            |s| s.archive_count,
            |s| s.filter_count,
            |s| s.delete_project_body,
            |s| s.delete_list_body,
            |s| s.archived_from,
            |s| s.on_cards,
            |s| s.matches,
            |s| s.backups_desc,
            |s| s.version,
            |s| s.cmd_theme,
            |s| s.cmd_language,
            |s| s.status_overdue,
            |s| s.status_saved,
            |s| s.add_on_day,
            |s| s.attach_hint,
            |s| s.attach_too_big,
            |s| s.attach_failed,
            |s| s.attach_limit,
            |s| s.card_link_missing,
            |s| s.act_moved,
            |s| s.act_restored,
            |s| s.attachments_count,
            |s| s.comments_count,
            |s| s.cards_hidden,
            |s| s.quick_added,
            |s| s.empty_fields,
            |s| s.sync_on,
            |s| s.sync_started,
            |s| s.sync_missing,
            |s| s.reminder_due_text,
            |s| s.reminders_more,
            |s| s.import_archived,
            |s| s.import_button,
            |s| s.import_done,
            |s| s.table_count,
            |s| s.selected_count,
            |s| s.cards_moved,
            |s| s.update_available,
        ];
        for lang in Lang::ALL {
            for template in templates {
                let (theirs, english) = (template(lang.strings()), template(&EN));
                assert_eq!(
                    slots(theirs),
                    slots(english),
                    "{lang:?}: {theirs} / {english}"
                );
            }
        }
    }

    #[test]
    fn markdown_help_keeps_its_syntax_in_every_language() {
        for lang in Lang::ALL {
            let help = lang.strings().markdown_help;
            for syntax in ["**", "*", "- [ ]", "[[", "]]"] {
                assert!(help.contains(syntax), "{lang:?}: {help}");
            }
        }
    }

    #[test]
    fn shortcut_keys_are_the_same_in_every_language() {
        for lang in Lang::ALL {
            for (theirs, english) in lang.strings().shortcuts.iter().zip(EN.shortcuts.iter()) {
                assert_eq!(theirs.0, english.0, "{lang:?}");
                assert!(!theirs.1.is_empty(), "{lang:?}");
            }
        }
    }
}
