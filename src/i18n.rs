//! Interface languages. Every language fills in the same `Strings`, so a
//! missing translation is a compile error. To add a language, add a `Lang`
//! variant and one more `Strings` constant.
//!
//! The chosen language lives in a global so drawing code can call `t()`
//! without passing it around.

use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    #[default]
    Tr,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Tr, Lang::En];

    /// The language's name in that language, for the picker.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Tr => "Türkçe",
            Lang::En => "English",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::Tr => &TR,
            Lang::En => &EN,
        }
    }

    /// Turkish when the computer is set to Turkish, English otherwise.
    pub fn from_system() -> Lang {
        Self::from_locale(sys_locale::get_locale().as_deref().unwrap_or(""))
    }

    pub fn from_locale(locale: &str) -> Lang {
        if locale.to_ascii_lowercase().starts_with("tr") {
            Lang::Tr
        } else {
            Lang::En
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::En,
        _ => Lang::Tr,
    }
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

/// Upper case by the language's rules: Turkish turns i into İ, not I.
pub fn upper(text: &str) -> String {
    match current() {
        Lang::Tr => text
            .chars()
            .flat_map(|c| match c {
                'i' => vec!['İ'],
                'ı' => vec!['I'],
                _ => c.to_uppercase().collect(),
            })
            .collect(),
        Lang::En => text.to_uppercase(),
    }
}

/// "20 Kas" or "Nov 20"; the year is added when it isn't `today`'s year.
pub fn format_day_in(lang: Lang, date: NaiveDate, today: NaiveDate) -> String {
    let month = lang.strings().months_short[date.month0() as usize];
    let same_year = date.year() == today.year();
    match (lang, same_year) {
        (Lang::Tr, true) => format!("{} {month}", date.day()),
        (Lang::Tr, false) => format!("{} {month} {}", date.day(), date.year()),
        (Lang::En, true) => format!("{month} {}", date.day()),
        (Lang::En, false) => format!("{month} {}, {}", date.day(), date.year()),
    }
}

/// "20 Kasım 2026" or "November 20, 2026".
pub fn format_long_in(lang: Lang, date: NaiveDate) -> String {
    let month = lang.strings().months[date.month0() as usize];
    match lang {
        Lang::Tr => format!("{} {month} {}", date.day(), date.year()),
        Lang::En => format!("{month} {}, {}", date.day(), date.year()),
    }
}

pub struct Strings {
    // Dates
    pub months_short: [&'static str; 12],
    pub months: [&'static str; 12],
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
    pub no_projects: &'static str,
    pub appearance_button: &'static str,
    pub show_sidebar: &'static str,

    // Shared words
    pub rename: &'static str,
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
    pub ground: &'static str,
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
    pub add_list_left: &'static str,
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
    pub stays_here: &'static str,
    pub compact_view: &'static str,
    pub language: &'static str,
    pub saving: &'static str,
    pub saving_body: &'static str,
    pub open_folder: &'static str,

    // Shortcuts
    pub shortcuts_title: &'static str,
    pub shortcuts: [(&'static str, &'static str); 12],
    pub shortcuts_note: &'static str,

    // Empty board
    pub first_project: &'static str,
    pub first_project_body: &'static str,
    pub create_project: &'static str,

    // Card window
    pub in_list_before: &'static str,
    pub in_list_after: &'static str,
    pub close_esc: &'static str,
    pub labels: &'static str,
    pub mark_done: &'static str,
    pub description: &'static str,
    pub description_hint: &'static str,
    pub checklist: &'static str,
    pub delete_checklist: &'static str,
    pub delete_checklist_hint: &'static str,
    pub delete_item: &'static str,
    pub add_item_hint: &'static str,
    pub add_to_card: &'static str,
    pub side_label: &'static str,
    pub side_due: &'static str,
    pub side_cover: &'static str,
    pub side_checklist: &'static str,
    pub card: &'static str,
    pub archive_card: &'static str,
    pub archive_card_hint: &'static str,
    pub delete_card_menu: &'static str,
    pub delete_card_question: &'static str,
    pub created_on: &'static str,
    pub edit_label: &'static str,
    pub new_label_button: &'static str,
    pub new_label: &'static str,
    pub name: &'static str,
    pub optional: &'static str,
    pub color: &'static str,
    pub label_delete_hint: &'static str,
    pub one_week: &'static str,
    pub remove_date: &'static str,
    pub cover_color: &'static str,
    pub remove_cover: &'static str,

    // Card front
    pub due_done: &'static str,
    pub due_overdue: &'static str,
    pub due_soon: &'static str,
    pub has_description: &'static str,
    /// "%50" in Turkish, "50%" in English.
    pub percent: &'static str,
}

pub const TR: Strings = Strings {
    months_short: [
        "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara",
    ],
    months: [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
        "Kasım", "Aralık",
    ],
    weekdays: ["Pt", "Sa", "Ça", "Pe", "Cu", "Ct", "Pz"],
    prev_month: "Önceki ay",
    next_month: "Sonraki ay",

    default_columns: ["Yapılacak", "Sürüyor", "Bitti"],
    default_labels: ["Kolay", "Bekliyor", "Önemli", "Acil", "Fikir", "Bilgi"],
    untitled_project: "Adsız proje",
    sample_project: "Ev işleri",
    sample_cards: [
        ("Market listesini çıkar", "Süt, yumurta, ekmek ve domates."),
        ("Perde boyunu ölç", "Salon penceresi."),
        ("Dolap kapağını sık", "Sol menteşe gevşek."),
        ("Antre ampulünü değiştir", ""),
    ],
    sample_checklist: ["Süt", "Yumurta", "Ekmek", "Domates"],

    theme_names: ["Açık", "Kum", "Koyu", "Grafit"],
    theme_blurbs: [
        "Soğuk gri, beyaz kartlar",
        "Sıcak gri, kâğıt tonu",
        "Nötr koyu",
        "Sıcak koyu",
    ],
    color_names: [
        "Yeşil",
        "Sarı",
        "Turuncu",
        "Kırmızı",
        "Mor",
        "Mavi",
        "Turkuaz",
        "Limon",
        "Pembe",
        "Gri",
    ],
    ground_names: ["Düz", "Taş", "Sis", "Kâğıt"],

    save_file_unreadable: "Kayıt dosyası okunamadı. Eski dosya şuraya taşındı: {}",
    save_failed: "Tahta kaydedilemedi.",
    nothing_to_undo: "Geri alınacak bir şey yok.",
    nothing_to_redo: "Yinelenecek bir şey yok.",
    card_archived: "Kart arşivlendi. Ctrl+Z geri alır.",
    cards_archived: "{} kart arşivlendi. Ctrl+Z geri alır.",
    too_many_lists: "Bir projede en fazla 16 liste olabilir.",

    today: "Bugün",
    today_hint: "Bütün projelerde geciken ve yaklaşan kartlar",
    projects: "Projeler",
    new_project: "Yeni proje",
    no_projects: "Henüz proje yok.",
    appearance_button: "Görünüm ve dil",
    show_sidebar: "Kenar çubuğunu göster (Ctrl+B)",

    rename: "Yeniden adlandır",
    rename_hint: "Adı değiştir",
    save: "Kaydet",
    cancel: "Vazgeç",
    close: "Kapat",
    delete: "Sil",
    add: "Ekle",
    back: "Geri",
    tomorrow: "Yarın",

    board_meta: "{} liste · {} kart",
    archive_count: "Arşiv ({})",
    undo_menu: "Geri al  (Ctrl+Z)",
    redo_menu: "Yinele  (Ctrl+Y)",
    shortcuts_menu: "Klavye kısayolları  (?)",
    delete_project_menu: "Projeyi sil…",
    ground: "Zemin",
    board_ground: "Tahta zemini",
    filter: "Filtre",
    filter_count: "Filtre · {}",
    search_hint: "Ara  (Ctrl+F)",
    sample_tip: "İpucu: Karta tıklayınca ayrıntılar açılır, tutup sürükleyince taşınır. Kısayollar için ? tuşuna bas.",
    got_it: "Anladım",

    label: "Etiket",
    due_date: "Son tarih",
    all: "Hepsi",
    overdue_cards: "Gecikenler",
    due_today_or_tomorrow: "Bugün ya da yarın",
    done_cards: "Tamamlananlar",
    clear_filter: "Filtreyi temizle",

    expand_list: "Listeyi aç",
    collapse_list: "Listeyi daralt",
    card_limit_menu: "İş sınırı…",
    add_list_left: "Soluna liste ekle",
    add_list_right: "Sağına liste ekle",
    move_left: "Sola taşı",
    move_right: "Sağa taşı",
    archive_all: "Bütün kartları arşivle",
    delete_list_menu: "Listeyi sil…",
    add_card_button: "+  Kart ekle",
    card_title_hint: "Bu kart için bir başlık gir…",
    add_card: "Kart ekle",
    one_card_per_line: "Her satır ayrı kart",
    add_list_button: "+  Liste ekle",
    list_name: "Liste adı",
    add_list: "Liste ekle",

    today_empty: "Bugün için bekleyen bir şey yok.",
    today_empty_hint: "Geciken ya da bugün veya yarın teslim edilecek kartlar burada toplanır.",

    new_project_hint: "Üç listeyle başlar: Yapılacak, Sürüyor, Bitti.",
    project_name: "Proje adı",
    project_name_example: "Örneğin mutfak, okul, sprint",
    create: "Oluştur",
    rename_project: "Projeyi adlandır",
    add_list_hint: "Bu liste seçtiğin yerde açılır.",
    list_name_example: "Örneğin Beklemede",
    rename_list: "Listeyi adlandır",
    delete_project_title: "Proje silinsin mi?",
    delete_project_body: "\"{}\" ve içindeki bütün listeler ile kartlar silinir. Ctrl+Z ile geri alabilirsin.",
    delete_project: "Projeyi sil",
    list_fallback: "Liste",
    delete_list_title: "Liste silinsin mi?",
    delete_list_body: "\"{}\" ve içindeki {} kart silinir. Ctrl+Z ile geri alabilirsin.",
    delete_list: "Listeyi sil",
    card_limit: "İş sınırı",
    card_limit_body: "Listede bundan fazla kart olunca sayaç kırmızıya döner. Kart eklemek engellenmez. Boş bırakırsan sınır kalkar.",
    card_limit_example: "Örneğin 3",

    archive: "Arşiv",
    archive_hint: "Arşivlenen kartlar tahtadan kalkar ama silinmez.",
    archive_empty: "Arşiv boş.",
    archived_from: "{} listesinden",
    archived_from_deleted: "Silinmiş bir listeden",
    restore: "Geri al",

    appearance: "Görünüm",
    stays_here: "Seçimlerin bu bilgisayarda kalır.",
    compact_view: "Sık görünüm: küçük kartlar, etiketler yalnızca nokta",
    language: "Dil",
    saving: "Kayıt",
    saving_body: "Kartlar bu bilgisayarda kalır. Her gün ilk açılışta bir yedek alınır, son {} gün saklanır.",
    open_folder: "Klasörü aç",

    shortcuts_title: "Klavye kısayolları",
    shortcuts: [
        ("Ctrl + F", "Kartlarda ara"),
        ("N", "Seçili listeye kart ekle"),
        ("↑ ↓ ← →", "Kartlar arasında gez"),
        ("Enter", "Seçili kartı aç"),
        ("Ctrl + ↑ ↓", "Kartı listede yukarı, aşağı taşı"),
        ("Ctrl + ← →", "Kartı yan listeye taşı"),
        ("Delete", "Seçili kartı arşivle"),
        ("Ctrl + Z", "Geri al"),
        ("Ctrl + Y", "Yinele"),
        ("Ctrl + B", "Kenar çubuğunu gizle, göster"),
        (
            "Shift + Enter",
            "Kart eklerken yeni satır; her satır ayrı kart olur",
        ),
        ("Esc", "Pencereyi, menüyü ya da seçimi kapat"),
    ],
    shortcuts_note: "Bir yazı alanı odaktayken tek harfli kısayollar çalışmaz.",

    first_project: "İlk projeni aç",
    first_project_body: "Her proje üç listeyle başlar: Yapılacak, Sürüyor ve Bitti.",
    create_project: "Proje oluştur",

    in_list_before: "",
    in_list_after: "listesinde",
    close_esc: "Kapat (Esc)",
    labels: "Etiketler",
    mark_done: "Tamamlandı olarak işaretle",
    description: "Açıklama",
    description_hint: "Daha ayrıntılı bir açıklama ekle…",
    checklist: "Yapılacaklar",
    delete_checklist: "Listeyi sil",
    delete_checklist_hint: "Bütün maddeleri kaldırır",
    delete_item: "Maddeyi sil",
    add_item_hint: "Bir madde ekle",
    add_to_card: "Karta ekle",
    side_label: "🏷  Etiket",
    side_due: "🕒  Son tarih",
    side_cover: "🎨  Kapak",
    side_checklist: "☑  Yapılacaklar",
    card: "Kart",
    archive_card: "Arşivle",
    archive_card_hint: "Kart tahtadan kalkar, Arşiv'den geri alınabilir",
    delete_card_menu: "Kartı sil…",
    delete_card_question: "Kart silinsin mi?",
    created_on: "Oluşturuldu: {}",
    edit_label: "Etiketi düzenle",
    new_label_button: "+  Yeni etiket",
    new_label: "Yeni etiket",
    name: "Ad",
    optional: "Boş bırakılabilir",
    color: "Renk",
    label_delete_hint: "Etiket bütün kartlardan kalkar",
    one_week: "1 hafta",
    remove_date: "Tarihi kaldır",
    cover_color: "Kapak rengi",
    remove_cover: "Kapağı kaldır",

    due_done: "Tamamlandı",
    due_overdue: "Gecikti",
    due_soon: "Yaklaşıyor",
    has_description: "Bu kartın açıklaması var",
    percent: "%{}",
};

pub const EN: Strings = Strings {
    months_short: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
    prev_month: "Previous month",
    next_month: "Next month",

    default_columns: ["To do", "Doing", "Done"],
    default_labels: ["Easy", "Waiting", "Important", "Urgent", "Idea", "Info"],
    untitled_project: "Untitled project",
    sample_project: "Home",
    sample_cards: [
        ("Write the shopping list", "Milk, eggs, bread and tomatoes."),
        ("Measure the curtains", "Living room window."),
        ("Tighten the cupboard door", "The left hinge is loose."),
        ("Replace the hallway bulb", ""),
    ],
    sample_checklist: ["Milk", "Eggs", "Bread", "Tomatoes"],

    theme_names: ["Light", "Sand", "Dark", "Graphite"],
    theme_blurbs: [
        "Cool grey, white cards",
        "Warm grey, paper tone",
        "Neutral dark",
        "Warm dark",
    ],
    color_names: [
        "Green", "Yellow", "Orange", "Red", "Purple", "Blue", "Teal", "Lime", "Pink", "Grey",
    ],
    ground_names: ["Plain", "Stone", "Mist", "Paper"],

    save_file_unreadable: "The save file could not be read. The old file was moved to: {}",
    save_failed: "The board could not be saved.",
    nothing_to_undo: "Nothing to undo.",
    nothing_to_redo: "Nothing to redo.",
    card_archived: "Card archived. Ctrl+Z brings it back.",
    cards_archived: "{} cards archived. Ctrl+Z brings them back.",
    too_many_lists: "A project can have at most 16 lists.",

    today: "Today",
    today_hint: "Late and upcoming cards from every project",
    projects: "Projects",
    new_project: "New project",
    no_projects: "No projects yet.",
    appearance_button: "Appearance and language",
    show_sidebar: "Show sidebar (Ctrl+B)",

    rename: "Rename",
    rename_hint: "Rename",
    save: "Save",
    cancel: "Cancel",
    close: "Close",
    delete: "Delete",
    add: "Add",
    back: "Back",
    tomorrow: "Tomorrow",

    board_meta: "{} lists · {} cards",
    archive_count: "Archive ({})",
    undo_menu: "Undo  (Ctrl+Z)",
    redo_menu: "Redo  (Ctrl+Y)",
    shortcuts_menu: "Keyboard shortcuts  (?)",
    delete_project_menu: "Delete project…",
    ground: "Background",
    board_ground: "Board background",
    filter: "Filter",
    filter_count: "Filter · {}",
    search_hint: "Search  (Ctrl+F)",
    sample_tip: "Tip: Click a card to open it, drag it to move it. Press ? for shortcuts.",
    got_it: "Got it",

    label: "Label",
    due_date: "Due date",
    all: "All",
    overdue_cards: "Overdue",
    due_today_or_tomorrow: "Today or tomorrow",
    done_cards: "Completed",
    clear_filter: "Clear filter",

    expand_list: "Expand list",
    collapse_list: "Collapse list",
    card_limit_menu: "Card limit…",
    add_list_left: "Add list to the left",
    add_list_right: "Add list to the right",
    move_left: "Move left",
    move_right: "Move right",
    archive_all: "Archive all cards",
    delete_list_menu: "Delete list…",
    add_card_button: "+  Add a card",
    card_title_hint: "Enter a title for this card…",
    add_card: "Add card",
    one_card_per_line: "One card per line",
    add_list_button: "+  Add a list",
    list_name: "List name",
    add_list: "Add list",

    today_empty: "Nothing due today.",
    today_empty_hint: "Cards that are late or due today or tomorrow show up here.",

    new_project_hint: "Starts with three lists: To do, Doing, Done.",
    project_name: "Project name",
    project_name_example: "For example kitchen, school, sprint",
    create: "Create",
    rename_project: "Rename project",
    add_list_hint: "The list opens where you chose.",
    list_name_example: "For example Waiting",
    rename_list: "Rename list",
    delete_project_title: "Delete this project?",
    delete_project_body: "\"{}\" and all of its lists and cards will be deleted. You can undo with Ctrl+Z.",
    delete_project: "Delete project",
    list_fallback: "List",
    delete_list_title: "Delete this list?",
    delete_list_body: "\"{}\" and its {} cards will be deleted. You can undo with Ctrl+Z.",
    delete_list: "Delete list",
    card_limit: "Card limit",
    card_limit_body: "When the list holds more cards than this, its count turns red. Adding cards is not blocked. Leave it empty to remove the limit.",
    card_limit_example: "For example 3",

    archive: "Archive",
    archive_hint: "Archived cards leave the board but are not deleted.",
    archive_empty: "The archive is empty.",
    archived_from: "From {}",
    archived_from_deleted: "From a deleted list",
    restore: "Restore",

    appearance: "Appearance",
    stays_here: "Your choices stay on this computer.",
    compact_view: "Compact view: smaller cards, labels as dots",
    language: "Language",
    saving: "Saving",
    saving_body: "Cards stay on this computer. A backup is made on the first start of each day and kept for {} days.",
    open_folder: "Open folder",

    shortcuts_title: "Keyboard shortcuts",
    shortcuts: [
        ("Ctrl + F", "Search cards"),
        ("N", "Add a card to the selected list"),
        ("↑ ↓ ← →", "Move between cards"),
        ("Enter", "Open the selected card"),
        ("Ctrl + ↑ ↓", "Move the card up or down"),
        ("Ctrl + ← →", "Move the card to the next list"),
        ("Delete", "Archive the selected card"),
        ("Ctrl + Z", "Undo"),
        ("Ctrl + Y", "Redo"),
        ("Ctrl + B", "Hide or show the sidebar"),
        (
            "Shift + Enter",
            "New line while adding; each line becomes a card",
        ),
        ("Esc", "Close a window, a menu or the selection"),
    ],
    shortcuts_note: "Single-key shortcuts don't work while a text field is active.",

    first_project: "Start your first project",
    first_project_body: "Every project starts with three lists: To do, Doing and Done.",
    create_project: "Create project",

    in_list_before: "in",
    in_list_after: "",
    close_esc: "Close (Esc)",
    labels: "Labels",
    mark_done: "Mark as done",
    description: "Description",
    description_hint: "Add a more detailed description…",
    checklist: "Checklist",
    delete_checklist: "Delete checklist",
    delete_checklist_hint: "Removes every item",
    delete_item: "Delete item",
    add_item_hint: "Add an item",
    add_to_card: "Add to card",
    side_label: "🏷  Label",
    side_due: "🕒  Due date",
    side_cover: "🎨  Cover",
    side_checklist: "☑  Checklist",
    card: "Card",
    archive_card: "Archive",
    archive_card_hint: "The card leaves the board; restore it from the Archive",
    delete_card_menu: "Delete card…",
    delete_card_question: "Delete this card?",
    created_on: "Created {}",
    edit_label: "Edit label",
    new_label_button: "+  New label",
    new_label: "New label",
    name: "Name",
    optional: "Optional",
    color: "Color",
    label_delete_hint: "The label is removed from every card",
    one_week: "1 week",
    remove_date: "Remove date",
    cover_color: "Cover color",
    remove_cover: "Remove cover",

    due_done: "Done",
    due_overdue: "Overdue",
    due_soon: "Due soon",
    has_description: "This card has a description",
    percent: "{}%",
};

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
    fn the_computer_language_picks_turkish_or_english() {
        assert_eq!(Lang::from_locale("tr-TR"), Lang::Tr);
        assert_eq!(Lang::from_locale("TR"), Lang::Tr);
        assert_eq!(Lang::from_locale("en-US"), Lang::En);
        assert_eq!(Lang::from_locale("de-DE"), Lang::En);
        assert_eq!(Lang::from_locale(""), Lang::En);
    }

    #[test]
    fn every_template_has_the_same_number_of_slots_in_both_languages() {
        let slots = |s: &str| s.matches("{}").count();
        for (tr, en) in [
            (TR.save_file_unreadable, EN.save_file_unreadable),
            (TR.cards_archived, EN.cards_archived),
            (TR.board_meta, EN.board_meta),
            (TR.archive_count, EN.archive_count),
            (TR.filter_count, EN.filter_count),
            (TR.delete_project_body, EN.delete_project_body),
            (TR.delete_list_body, EN.delete_list_body),
            (TR.archived_from, EN.archived_from),
            (TR.saving_body, EN.saving_body),
            (TR.created_on, EN.created_on),
        ] {
            assert_eq!(slots(tr), slots(en), "{tr} / {en}");
        }
    }
}
