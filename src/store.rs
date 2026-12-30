use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n::Lang;
use crate::model::{Board, normalize};
use crate::theme::ThemeId;

pub fn data_path() -> PathBuf {
    if let Some(portable) = portable_data_path() {
        return portable;
    }
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("Levha")
}

/// The file on this computer that names the sync folder, if one is chosen.
/// It stays in the local data folder, never in the synced one.
fn sync_pointer() -> PathBuf {
    data_path().join("sync-folder.txt")
}

/// The folder chosen in Settings → Data to keep the board in, whether or
/// not it can be reached right now.
pub fn sync_folder() -> Option<PathBuf> {
    let text = fs::read_to_string(sync_pointer()).ok()?;
    let folder = PathBuf::from(text.trim());
    (!folder.as_os_str().is_empty()).then_some(folder)
}

pub fn set_sync_folder(folder: Option<&Path>) -> std::io::Result<()> {
    match folder {
        Some(folder) => {
            fs::create_dir_all(data_path())?;
            fs::write(sync_pointer(), folder.to_string_lossy().as_bytes())
        }
        None => match fs::remove_file(sync_pointer()) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        },
    }
}

/// This computer's own save file.
pub fn local_board_path() -> PathBuf {
    data_path().join("levha.json")
}

/// Where the board is read and written, and whether that is the sync
/// folder. A sync folder that isn't there (a drive not connected, a sync
/// app signed out) falls back to this computer's copy; the second value
/// then names the missing folder.
pub fn board_path() -> (PathBuf, Option<PathBuf>) {
    match sync_folder() {
        // The board file too: it may not have been downloaded yet, and a fresh
        // sample written in its place would go out to the other computers.
        Some(folder) if folder.join("levha.json").is_file() => (folder.join("levha.json"), None),
        missing => (local_board_path(), missing),
    }
}

/// Copies the attachments next to `from` to next to `to`, leaving files
/// already there alone. Used when the board moves into or out of a
/// sync folder.
pub fn copy_attachments(from: &Path, to: &Path) -> std::io::Result<()> {
    let (src, dst) = (attachments_dir(from), attachments_dir(to));
    if !src.is_dir() || src == dst {
        return Ok(());
    }
    copy_missing(&src, &dst)
}

fn copy_missing(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_missing(&entry.path(), &target)?;
        } else if !target.exists() {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Reads a board file without changing anything on disk, e.g. one that
/// arrived from another computer. `None` while it is unreadable, such as
/// half written.
pub fn read_board(path: &Path) -> Option<Board> {
    let text = fs::read_to_string(path).ok()?;
    parse(&text).map(|(board, _)| board)
}

/// When a `portable` file (or an existing `Levha.data` folder) sits next to
/// the executable, board files live in `Levha.data` beside it instead of
/// the usual user data directory.
pub fn portable_data_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let data = dir.join("Levha.data");
    let marker = dir.join("portable");
    if !(marker.is_file() || data.is_dir()) {
        return None;
    }
    let _ = fs::create_dir_all(&data);
    Some(data)
}

/// True when this run is using data next to the executable.
pub fn is_portable() -> bool {
    portable_data_path().is_some()
}

/// Settings kept next to the board in the save file, each as its own
/// top-level key, so one unreadable value falls back alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefs {
    pub theme: ThemeId,
    /// Compact cards: smaller padding, labels as dots only.
    pub compact: bool,
    /// `None` until the person picks one; then the computer's language is used.
    pub language: Option<Lang>,
    /// Interface size: 0 small, 1 normal, 2 large.
    pub zoom: u8,
    /// Label names on cards; off shows only the colored dots.
    pub label_names: bool,
    pub status_bar: bool,
    /// List width: 0 narrow, 1 normal, 2 wide.
    pub list_width: u8,
    /// Open on the Today view instead of the last project.
    pub start_on_today: bool,
    /// Closing the window keeps Levha running in the tray (Windows).
    pub tray: bool,
    /// System notifications for reminders (Windows).
    pub notifications: bool,
    /// Check GitHub for a newer Levha release when Settings → About opens.
    pub update_check: bool,
    /// Focus time and the break after it, in minutes.
    pub focus_minutes: u16,
    pub break_minutes: u16,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeId::default(),
            compact: false,
            language: None,
            zoom: 1,
            label_names: true,
            status_bar: true,
            list_width: 1,
            start_on_today: false,
            tray: true,
            notifications: true,
            update_check: true,
            focus_minutes: 25,
            break_minutes: 5,
        }
    }
}

impl Prefs {
    pub fn zoom_factor(&self) -> f32 {
        [0.9, 1.0, 1.15][self.zoom.min(2) as usize]
    }

    pub fn list_width(&self) -> f32 {
        [240.0, 272.0, 320.0][self.list_width.min(2) as usize]
    }

    fn read(value: &serde_json::Value) -> Self {
        fn get<T: serde::de::DeserializeOwned>(value: &serde_json::Value, key: &str) -> Option<T> {
            value
                .get(key)
                .cloned()
                .and_then(|value| serde_json::from_value(value).ok())
        }
        let defaults = Self::default();
        Self {
            theme: get(value, "theme").unwrap_or(defaults.theme),
            compact: get(value, "compact").unwrap_or(defaults.compact),
            language: get(value, "language"),
            zoom: get::<u8>(value, "zoom").unwrap_or(defaults.zoom).min(2),
            label_names: get(value, "label_names").unwrap_or(defaults.label_names),
            status_bar: get(value, "status_bar").unwrap_or(defaults.status_bar),
            list_width: get::<u8>(value, "list_width")
                .unwrap_or(defaults.list_width)
                .min(2),
            start_on_today: get(value, "start_on_today").unwrap_or(defaults.start_on_today),
            tray: get(value, "tray").unwrap_or(defaults.tray),
            notifications: get(value, "notifications").unwrap_or(defaults.notifications),
            update_check: get(value, "update_check").unwrap_or(defaults.update_check),
            focus_minutes: get::<u16>(value, "focus_minutes")
                .unwrap_or(defaults.focus_minutes)
                .clamp(1, crate::focus::MAX_WORK),
            break_minutes: get::<u16>(value, "break_minutes")
                .unwrap_or(defaults.break_minutes)
                .min(crate::focus::MAX_BREAK),
        }
    }

    const KEYS: [&str; 13] = [
        "theme",
        "compact",
        "language",
        "zoom",
        "label_names",
        "status_bar",
        "list_width",
        "start_on_today",
        "tray",
        "notifications",
        "update_check",
        "focus_minutes",
        "break_minutes",
    ];

    fn write(&self, object: &mut serde_json::Map<String, serde_json::Value>) {
        use serde_json::json;
        object.insert("theme".to_owned(), json!(self.theme));
        object.insert("compact".to_owned(), json!(self.compact));
        if let Some(language) = self.language {
            object.insert("language".to_owned(), json!(language));
        }
        object.insert("zoom".to_owned(), json!(self.zoom));
        object.insert("label_names".to_owned(), json!(self.label_names));
        object.insert("status_bar".to_owned(), json!(self.status_bar));
        object.insert("list_width".to_owned(), json!(self.list_width));
        object.insert("start_on_today".to_owned(), json!(self.start_on_today));
        object.insert("tray".to_owned(), json!(self.tray));
        object.insert("notifications".to_owned(), json!(self.notifications));
        object.insert("update_check".to_owned(), json!(self.update_check));
        object.insert("focus_minutes".to_owned(), json!(self.focus_minutes));
        object.insert("break_minutes".to_owned(), json!(self.break_minutes));
    }
}

pub struct Loaded {
    pub board: Board,
    pub prefs: Prefs,
    /// False when the board is the sample and still needs to be written.
    pub from_disk: bool,
    /// The save file exists but could be neither read nor moved aside, e.g.
    /// another program has it locked. Nothing may be written over it then.
    pub blocked: bool,
    /// Where an unreadable file was moved before the sample replaced it.
    pub backup: Option<PathBuf>,
}

/// Reads the board and the saved settings.
/// A missing file comes back as the sample board, marked unsaved.
/// An unreadable file is first moved aside, so the sample never overwrites it.
/// Older files without a theme open on Light; old theme names map to the new four (see ThemeId).
pub fn load(path: &Path) -> Loaded {
    let fresh = |backup, blocked| Loaded {
        board: Board::sample(now_unix()),
        prefs: Prefs::default(),
        from_disk: false,
        blocked,
        backup,
    };
    // Moves an unreadable file aside; if even that fails, the file stays and
    // the session must not save over it.
    let aside = |path: &Path| match set_aside(path) {
        Some(backup) => fresh(Some(backup), false),
        None => fresh(None, true),
    };
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return fresh(None, false),
        // Not text, so not a board.
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => return aside(path),
        // Locked, or a OneDrive file that can't be downloaded right now: the
        // board in it may be fine, so it stays where it is.
        Err(_) => return fresh(None, true),
    };
    match parse(&text) {
        Some((board, prefs)) => Loaded {
            board,
            prefs,
            from_disk: true,
            blocked: false,
            backup: None,
        },
        None => aside(path),
    }
}

/// The board and settings in a save file's text, or `None` if it isn't one.
fn parse(text: &str) -> Option<(Board, Prefs)> {
    let mut value = serde_json::from_str::<serde_json::Value>(text).ok()?;
    let prefs = Prefs::read(&value);
    if let Some(object) = value.as_object_mut() {
        for key in Prefs::KEYS {
            object.remove(key);
        }
    }
    let board = serde_json::from_value::<Board>(value).ok()?;
    Some((normalize(board), prefs))
}

/// Reads only the board from a backup copy, leaving the file as it is.
pub fn read_backup(path: &Path) -> Option<Board> {
    let text = fs::read_to_string(path).ok()?;
    parse(&text).map(|(board, _)| board)
}

pub fn set_aside(path: &Path) -> Option<PathBuf> {
    let backup = path.with_file_name(format!("levha-corrupt-{}.json", now_unix()));
    fs::rename(path, &backup).ok().map(|_| backup)
}

pub fn save(path: &Path, board: &Board, prefs: Prefs) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut value = serde_json::to_value(board).expect("board serializes");
    if let Some(object) = value.as_object_mut() {
        prefs.write(object);
    }
    let text = serde_json::to_string_pretty(&value).expect("board serializes");
    let temporary = path.with_extension("json.tmp");
    {
        use std::io::Write;
        let mut file = fs::File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        // On disk before the rename, so a power cut can't leave an empty file.
        file.sync_all()?;
    }
    fs::rename(temporary, path)?;
    Ok(())
}

/// Suggested file name for a board export, e.g. `levha-2026-11-26.json`.
pub fn export_file_name(today: chrono::NaiveDate) -> String {
    format!("levha-{today}.json")
}

/// Files bigger than this aren't copied in as attachments.
pub const MAX_ATTACHMENT_BYTES: u64 = 100 * 1024 * 1024;

pub fn attachments_dir(path: &Path) -> PathBuf {
    path.with_file_name("attachments")
}

/// The full path of an attachment's copy, or `None` for a path that would
/// leave the attachments folder.
pub fn attachment_path(path: &Path, file: &str) -> Option<PathBuf> {
    crate::model::is_safe_attachment_path(file).then(|| attachments_dir(path).join(file))
}

#[derive(Debug)]
pub enum AttachError {
    TooBig,
    Io,
}

/// Copies `source` into `attachments/<card_id>/`, keeping its name and adding
/// " (2)", " (3)"… when that name is taken. Returns the name to show, the
/// relative path to store and the size.
pub fn copy_attachment(
    path: &Path,
    card_id: u64,
    source: &Path,
) -> Result<(String, String, u64), AttachError> {
    let size = fs::metadata(source).map_err(|_| AttachError::Io)?.len();
    if size > MAX_ATTACHMENT_BYTES {
        return Err(AttachError::TooBig);
    }
    let name = source
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("file")
        .to_owned();
    let (stored, target) = free_place(path, card_id, &name)?;
    fs::copy(source, target).map_err(|_| AttachError::Io)?;
    Ok((name, stored, size))
}

/// Saves a pasted picture as a PNG file among the card's attachments. Returns
/// the relative path to store and the size.
pub fn attach_image(
    path: &Path,
    card_id: u64,
    name: &str,
    pixels: &image::RgbaImage,
) -> Result<(String, u64), AttachError> {
    let (stored, target) = free_place(path, card_id, name)?;
    pixels
        .save_with_format(&target, image::ImageFormat::Png)
        .map_err(|_| {
            // No half-written picture is left behind.
            let _ = fs::remove_file(&target);
            AttachError::Io
        })?;
    let size = fs::metadata(&target).map_err(|_| AttachError::Io)?.len();
    Ok((stored, size))
}

/// Where a new attachment goes: its path in the attachments folder, and the
/// full one. The card's folder is made if needed.
fn free_place(path: &Path, card_id: u64, name: &str) -> Result<(String, PathBuf), AttachError> {
    let dir = attachments_dir(path).join(card_id.to_string());
    fs::create_dir_all(&dir).map_err(|_| AttachError::Io)?;
    let source_path = Path::new(name);
    let stem = source_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("file");
    let extension = source_path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| format!(".{ext}"))
        .unwrap_or_default();
    let mut stored = name.to_owned();
    let mut n = 2;
    while dir.join(&stored).exists() {
        stored = format!("{stem} ({n}){extension}");
        n += 1;
    }
    let target = dir.join(&stored);
    Ok((format!("{card_id}/{stored}"), target))
}

/// Every attachment file the current board or any backup copy refers to.
/// `None` when it isn't safe to tell, because a save file was set aside as
/// unreadable and may still name files that its owner wants back.
pub fn attachments_in_use(path: &Path, board: &Board) -> Option<std::collections::HashSet<String>> {
    let set_aside = fs::read_dir(path.parent()?)
        .ok()?
        .filter_map(Result::ok)
        .any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("levha-corrupt-")
        });
    if set_aside {
        return None;
    }
    let mut files = board.attachment_files();
    for copy in backup_files(&backup_dir(path)) {
        if let Some(backup) = read_backup(&copy) {
            files.extend(backup.attachment_files());
        }
    }
    Some(files)
}

/// Deletes copied files that no card refers to any more, e.g. after a card
/// was deleted or an attachment removed in the last session. Run only on a
/// board that was read from disk, never on a fresh sample board.
pub fn remove_unused_attachments(path: &Path, in_use: &std::collections::HashSet<String>) {
    let root = attachments_dir(path);
    let Ok(cards) = fs::read_dir(&root) else {
        return;
    };
    for card_dir in cards.filter_map(Result::ok) {
        let card_path = card_dir.path();
        if !card_path.is_dir() {
            continue;
        }
        let card_name = card_dir.file_name().to_string_lossy().into_owned();
        if let Ok(files) = fs::read_dir(&card_path) {
            for file in files.filter_map(Result::ok) {
                let relative = format!("{card_name}/{}", file.file_name().to_string_lossy());
                if file.path().is_file() && !in_use.contains(&relative) {
                    let _ = fs::remove_file(file.path());
                }
            }
        }
        // Only goes once it is empty.
        let _ = fs::remove_dir(&card_path);
    }
}

/// How many daily copies `daily_backup` keeps.
pub const BACKUPS_KEPT: usize = 10;

pub fn backup_dir(path: &Path) -> PathBuf {
    path.with_file_name("backups")
}

/// Versions before 1.1 kept backups in `yedekler/`. Moves that folder to
/// `backups/` once, or, if both exist, moves the copies across one by one.
pub fn migrate_backup_dir(path: &Path) {
    let old = path.with_file_name("yedekler");
    if !old.is_dir() {
        return;
    }
    let new = backup_dir(path);
    if !new.exists() && fs::rename(&old, &new).is_ok() {
        return;
    }
    if fs::create_dir_all(&new).is_err() {
        return;
    }
    for copy in backup_files(&old) {
        if let Some(name) = copy.file_name() {
            let target = new.join(name);
            if !target.exists() {
                let _ = fs::rename(&copy, &target);
            }
        }
    }
    // Only goes if nothing is left in it.
    let _ = fs::remove_dir(&old);
    let _ = prune_backups(&new);
}

/// Folder next to a backup JSON that holds a copy of `attachments/`,
/// e.g. `levha-2026-11-26.json` → `levha-2026-11-26-files/`.
pub fn backup_files_dir(json: &Path) -> PathBuf {
    let stem = json
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("levha");
    json.with_file_name(format!("{stem}-files"))
}

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else if from.is_file() {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// Copies the live attachments folder beside a backup JSON, if any exist.
fn backup_attachments(save_path: &Path, backup_json: &Path) -> std::io::Result<()> {
    let src = attachments_dir(save_path);
    if !src.is_dir() {
        return Ok(());
    }
    let dst = backup_files_dir(backup_json);
    if dst.exists() {
        let _ = fs::remove_dir_all(&dst);
    }
    copy_dir(&src, &dst)
}

/// Puts attachment files from a backup back into the live data folder.
/// Older backups without a `-files` folder leave attachments as they are.
/// Files added since the backup stay: Ctrl+Z brings back the cards that have
/// them, and the next start removes those no board or backup names.
pub fn restore_attachments(save_path: &Path, backup_json: &Path) -> std::io::Result<()> {
    let src = backup_files_dir(backup_json);
    if !src.is_dir() {
        return Ok(());
    }
    copy_dir(&src, &attachments_dir(save_path))
}

/// Copies one attachment from beside one save file to beside another, unless
/// a file of that name is already there.
pub fn copy_attachment_as(from: &Path, file: &str, to: &Path, new: &str) -> std::io::Result<()> {
    let (Some(source), Some(target)) = (attachment_path(from, file), attachment_path(to, new))
    else {
        return Ok(());
    };
    // A card can outlive its file.
    if !source.is_file() || target.exists() {
        return Ok(());
    }
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::copy(source, target).map(|_| ())
}

/// Keeps a copy of a save file, without its attachments, before a merge
/// writes over it.
pub fn keep_copy(path: &Path) -> std::io::Result<()> {
    let dir = backup_dir(path);
    fs::create_dir_all(&dir)?;
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    fs::copy(path, dir.join(format!("levha-{stamp}.json"))).map(|_| ())
}

/// On the first run of a day, copies the save file into `backups/` as
/// `levha-YYYY-MM-DD.json` (and attachments into a sibling `-files` folder)
/// and drops all but the newest ten copies.
/// Returns the copy it made, if any.
pub fn daily_backup(path: &Path, today: chrono::NaiveDate) -> std::io::Result<Option<PathBuf>> {
    if !path.exists() {
        return Ok(None);
    }
    let dir = backup_dir(path);
    fs::create_dir_all(&dir)?;
    let target = dir.join(format!("levha-{today}.json"));
    let made = if target.exists() {
        None
    } else {
        fs::copy(path, &target)?;
        backup_attachments(path, &target)?;
        Some(target)
    };
    prune_backups(&dir)?;
    Ok(made)
}

/// Copies the save file into `backups/` right now, named by date and time,
/// with attachments beside it, and keeps the newest ten copies.
pub fn backup_now(path: &Path) -> std::io::Result<PathBuf> {
    let dir = backup_dir(path);
    fs::create_dir_all(&dir)?;
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    let target = dir.join(format!("levha-{stamp}.json"));
    fs::copy(path, &target)?;
    backup_attachments(path, &target)?;
    prune_backups(&dir)?;
    Ok(target)
}

/// Backup copies, newest first.
pub fn list_backups(path: &Path) -> Vec<PathBuf> {
    let mut copies = backup_files(&backup_dir(path));
    copies.reverse();
    copies
}

fn backup_files(dir: &Path) -> Vec<PathBuf> {
    let mut copies: Vec<PathBuf> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("levha-") && name.ends_with(".json"))
                })
                .collect()
        })
        .unwrap_or_default();
    // Oldest first, by when each copy was made. Names alone don't sort
    // right: "levha-2026-11-24.json" comes after "levha-2026-11-24-1830.json".
    copies.sort_by_key(|path| {
        let made = fs::metadata(path).and_then(|m| m.modified()).ok();
        (made, path.clone())
    });
    copies
}

fn prune_backups(dir: &Path) -> std::io::Result<()> {
    let copies = backup_files(dir);
    let extra = copies.len().saturating_sub(BACKUPS_KEPT);
    for old in copies.into_iter().take(extra) {
        let files = backup_files_dir(&old);
        let _ = fs::remove_file(&old);
        if files.is_dir() {
            let _ = fs::remove_dir_all(files);
        }
    }
    Ok(())
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Board;

    #[test]
    fn an_older_file_without_a_theme_opens_on_the_default() {
        let path = std::env::temp_dir().join(format!("levha-old-{}.json", std::process::id()));
        let mut board = Board::empty();
        board.add_project("Kitchen");
        fs::write(&path, serde_json::to_string(&board).unwrap()).unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        assert_eq!(loaded.prefs.theme, ThemeId::Light);
        assert_eq!(loaded.board.projects.len(), 1);
    }

    #[test]
    fn the_chosen_theme_is_still_there_after_a_save() {
        let path = std::env::temp_dir().join(format!("levha-theme-{}.json", std::process::id()));
        let mut board = Board::empty();
        board.add_project("Kitchen");
        save(
            &path,
            &board,
            Prefs {
                theme: ThemeId::Graphite,
                compact: true,
                language: Some(Lang::En),
                zoom: 2,
                ..Prefs::default()
            },
        )
        .unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        assert_eq!(loaded.prefs.theme, ThemeId::Graphite);
        assert!(loaded.prefs.compact);
        assert_eq!(loaded.prefs.language, Some(Lang::En));
        assert_eq!(loaded.prefs.zoom, 2);
        assert!(loaded.prefs.label_names, "missing keys keep their defaults");
        assert_eq!(loaded.board.active().unwrap().name, "Kitchen");
    }

    #[test]
    fn an_unknown_theme_name_falls_back_to_the_default() {
        let path =
            std::env::temp_dir().join(format!("levha-bad-theme-{}.json", std::process::id()));
        let board = Board::empty();
        let mut value = serde_json::to_value(&board).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .insert("theme".to_owned(), serde_json::json!("mor"));
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        assert_eq!(loaded.prefs.theme, ThemeId::Light);
    }

    #[test]
    fn a_file_from_before_labels_gets_the_default_labels() {
        let path = std::env::temp_dir().join(format!("levha-v1-{}.json", std::process::id()));
        let old = r#"{"next_id":6,"active_project_id":1,"project_order":[1],"projects":{"1":{
            "id":1,"name":"Mutfak","column_order":[2],"sample":false,
            "columns":{"2":{"id":2,"title":"Yapılacak","card_ids":[5]}},
            "cards":{"5":{"id":5,"title":"Süt al","note":"","created_at":0}}}},"theme":"gece"}"#;
        fs::write(&path, old).unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        let project = loaded.board.active().unwrap();
        assert_eq!(project.labels.len(), 6);
        assert_eq!(project.ground, 0);
        let card = &project.cards[&5];
        assert!(card.labels.is_empty() && card.due.is_none() && card.checklist.is_empty());
    }

    #[test]
    fn an_exported_board_opens_again_with_the_same_projects() {
        let path = std::env::temp_dir().join(format!("levha-export-{}.json", std::process::id()));
        let mut board = Board::empty();
        board.add_project("Export me");
        let prefs = Prefs {
            theme: ThemeId::Dark,
            language: Some(Lang::Tr),
            ..Prefs::default()
        };
        save(&path, &board, prefs).unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        assert_eq!(loaded.prefs.theme, ThemeId::Dark);
        assert_eq!(loaded.prefs.language, Some(Lang::Tr));
        assert_eq!(loaded.board.active().unwrap().name, "Export me");
        assert_eq!(
            export_file_name(chrono::NaiveDate::from_ymd_opt(2026, 11, 26).unwrap()),
            "levha-2026-11-26.json"
        );
    }

    #[test]
    fn one_backup_a_day_and_only_the_last_ten() {
        let dir = std::env::temp_dir().join(format!("levha-backup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("levha.json");
        fs::write(&path, "{}").unwrap();
        let start = chrono::NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        for day in 0..14 {
            let today = start + chrono::Duration::days(day);
            assert!(daily_backup(&path, today).unwrap().is_some());
            assert!(daily_backup(&path, today).unwrap().is_none(), "once a day");
        }
        let mut names: Vec<_> = fs::read_dir(backup_dir(&path))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.ends_with(".json"))
            .collect();
        names.sort();
        assert_eq!(names.len(), BACKUPS_KEPT);
        assert_eq!(names[0], "levha-2026-11-05.json");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_backup_keeps_attachments_and_restore_puts_them_back() {
        let dir = std::env::temp_dir().join(format!("levha-bak-att-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("levha.json");
        fs::write(&path, r#"{"next_id":1,"project_order":[],"projects":{}}"#).unwrap();
        let source = dir.join("note.txt");
        fs::write(&source, b"hello").unwrap();
        let (_, stored, _) = copy_attachment(&path, 3, &source).unwrap();
        let backup = backup_now(&path).unwrap();
        let files = backup_files_dir(&backup);
        assert!(files.join(&stored).exists());

        // Wipe live attachments, then restore from the backup.
        fs::remove_dir_all(attachments_dir(&path)).unwrap();
        assert!(!attachment_path(&path, &stored).unwrap().exists());
        restore_attachments(&path, &backup).unwrap();
        assert_eq!(
            fs::read(attachment_path(&path, &stored).unwrap()).unwrap(),
            b"hello"
        );

        // Newer backups push the first one out; its `-files` folder goes too.
        let bak_dir = backup_dir(&path);
        for day in 0..BACKUPS_KEPT {
            let stamp = chrono::NaiveDate::from_ymd_opt(2026, 12, 1 + day as u32).unwrap();
            let extra = bak_dir.join(format!("levha-{stamp}.json"));
            fs::write(&extra, "{}").unwrap();
            fs::create_dir_all(backup_files_dir(&extra)).unwrap();
        }
        prune_backups(&bak_dir).unwrap();
        assert!(!backup.exists());
        assert!(!files.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_file_is_set_aside_before_the_sample_is_saved() {
        let dir = std::env::temp_dir().join(format!("levha-broken-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("levha.json");
        fs::write(&path, "{ half written").unwrap();
        let loaded = load(&path);
        assert!(!loaded.from_disk);
        let backup = loaded.backup.expect("backup path");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{ half written");
        assert!(!path.exists());
        assert!(
            backup
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("levha-corrupt-"))
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn attachments_are_copied_renamed_on_clash_and_cleaned_up() {
        let dir = std::env::temp_dir().join(format!("levha-attach-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("levha.json");
        let source = dir.join("photo.jpg");
        fs::write(&source, b"jpeg").unwrap();

        let Ok((name, first, size)) = copy_attachment(&path, 7, &source) else {
            panic!("first copy");
        };
        assert_eq!(
            (name.as_str(), first.as_str(), size),
            ("photo.jpg", "7/photo.jpg", 4)
        );
        let Ok((_, second, _)) = copy_attachment(&path, 7, &source) else {
            panic!("second copy");
        };
        assert_eq!(second, "7/photo (2).jpg");

        let in_use: std::collections::HashSet<String> = [first.clone()].into();
        remove_unused_attachments(&path, &in_use);
        assert!(attachment_path(&path, &first).unwrap().exists());
        assert!(!attachment_path(&path, &second).unwrap().exists());

        remove_unused_attachments(&path, &Default::default());
        assert!(
            !attachments_dir(&path).join("7").exists(),
            "empty folders go too"
        );
        assert!(attachment_path(&path, "../levha.json").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn attachments_named_by_a_backup_are_kept_and_set_aside_files_stop_cleanup() {
        let dir = std::env::temp_dir().join(format!("levha-inuse-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("levha.json");
        let mut board = Board::empty();
        let id = board.add_project("Work");
        let todo = board.projects[&id].column_order[0];
        let card = board.add_card(id, todo, "Tap", "", 0).unwrap();
        board.add_attachment(id, card, "a.jpg", "9/a.jpg", 1);
        save(&path, &board, Prefs::default()).unwrap();
        backup_now(&path).unwrap();
        // The card goes; the backup still names its file.
        let empty = Board::empty();
        let in_use = attachments_in_use(&path, &empty).unwrap();
        assert!(in_use.contains("9/a.jpg"));
        // A set-aside save file means nothing is safe to clean.
        fs::write(dir.join("levha-corrupt-1.json"), "{").unwrap();
        assert!(attachments_in_use(&path, &empty).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn backups_from_the_old_folder_move_to_the_new_one() {
        let dir = std::env::temp_dir().join(format!("levha-migrate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("levha.json");
        let old = dir.join("yedekler");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("levha-2026-11-01.json"), "{}").unwrap();
        migrate_backup_dir(&path);
        assert!(!old.exists());
        assert!(backup_dir(&path).join("levha-2026-11-01.json").exists());

        // Both folders present: copies are merged, nothing is overwritten.
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("levha-2026-11-02.json"), "{}").unwrap();
        fs::write(old.join("levha-2026-11-01.json"), "old").unwrap();
        migrate_backup_dir(&path);
        assert!(backup_dir(&path).join("levha-2026-11-02.json").exists());
        assert_eq!(
            fs::read_to_string(backup_dir(&path).join("levha-2026-11-01.json")).unwrap(),
            "{}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn moving_into_a_sync_folder_copies_attachments_without_overwriting() {
        let root = std::env::temp_dir().join(format!("levha-move-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (here, there) = (root.join("here/levha.json"), root.join("cloud/levha.json"));
        fs::create_dir_all(attachments_dir(&here).join("7")).unwrap();
        fs::create_dir_all(attachments_dir(&there).join("7")).unwrap();
        fs::write(attachments_dir(&here).join("7/a.txt"), "mine").unwrap();
        fs::write(attachments_dir(&here).join("7/b.txt"), "mine").unwrap();
        fs::write(attachments_dir(&there).join("7/b.txt"), "theirs").unwrap();
        copy_attachments(&here, &there).unwrap();
        let read = |name: &str| fs::read_to_string(attachments_dir(&there).join(name)).unwrap();
        assert_eq!(read("7/a.txt"), "mine");
        assert_eq!(read("7/b.txt"), "theirs");
        let _ = fs::remove_dir_all(&root);
    }
}
