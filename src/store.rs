use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n::Lang;
use crate::model::{Board, normalize};
use crate::theme::ThemeId;

pub fn data_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("Levha")
}

/// Settings kept next to the board in the save file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Prefs {
    pub theme: ThemeId,
    /// Compact cards: smaller padding, labels as dots only.
    pub compact: bool,
    /// `None` until the person picks one; then the computer's language is used.
    pub language: Option<Lang>,
}

pub struct Loaded {
    pub board: Board,
    pub theme: ThemeId,
    pub compact: bool,
    pub language: Option<Lang>,
    /// False when the board is the sample and still needs to be written.
    pub from_disk: bool,
    /// Where an unreadable file was moved before the sample replaced it.
    pub backup: Option<PathBuf>,
}

/// Reads the board and the saved theme.
/// A missing file comes back as the sample board, marked unsaved.
/// An unreadable file is first moved aside, so the sample never overwrites it.
/// Older files without a theme open on Açık; old theme names map to the new four (see ThemeId).
pub fn load(path: &Path) -> Loaded {
    let fresh = |backup| Loaded {
        board: Board::sample(now_unix()),
        theme: ThemeId::default(),
        compact: false,
        language: None,
        from_disk: false,
        backup,
    };
    let Ok(text) = fs::read_to_string(path) else {
        if path.exists() {
            return fresh(set_aside(path));
        }
        return fresh(None);
    };
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return fresh(set_aside(path));
    };
    let theme = value
        .get("theme")
        .cloned()
        .and_then(|theme| serde_json::from_value(theme).ok())
        .unwrap_or_default();
    let compact = value
        .get("compact")
        .and_then(|compact| compact.as_bool())
        .unwrap_or(false);
    let language = value
        .get("language")
        .cloned()
        .and_then(|language| serde_json::from_value(language).ok());
    if let Some(object) = value.as_object_mut() {
        object.remove("theme");
        object.remove("compact");
        object.remove("language");
    }
    match serde_json::from_value::<Board>(value) {
        Ok(board) => Loaded {
            board: normalize(board),
            theme,
            compact,
            language,
            from_disk: true,
            backup: None,
        },
        Err(_) => fresh(set_aside(path)),
    }
}

fn set_aside(path: &Path) -> Option<PathBuf> {
    let backup = path.with_file_name(format!("levha-bozuk-{}.json", now_unix()));
    fs::rename(path, &backup).ok().map(|_| backup)
}

pub fn save(path: &Path, board: &Board, prefs: Prefs) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut value = serde_json::to_value(board).expect("board serializes");
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "theme".to_owned(),
            serde_json::to_value(prefs.theme).expect("theme serializes"),
        );
        object.insert("compact".to_owned(), serde_json::Value::Bool(prefs.compact));
        if let Some(language) = prefs.language {
            object.insert(
                "language".to_owned(),
                serde_json::to_value(language).expect("language serializes"),
            );
        }
    }
    let text = serde_json::to_string_pretty(&value).expect("board serializes");
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, text)?;
    fs::rename(temporary, path)?;
    Ok(())
}

/// How many daily copies `daily_backup` keeps.
pub const BACKUPS_KEPT: usize = 10;

pub fn backup_dir(path: &Path) -> PathBuf {
    path.with_file_name("yedekler")
}

/// On the first run of a day, copies the save file into `yedekler/` as
/// `levha-YYYY-MM-DD.json` and drops all but the newest ten copies.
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
        Some(target)
    };
    let mut copies: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("levha-") && name.ends_with(".json"))
        })
        .collect();
    // Dates in the names sort the same way as the days themselves.
    copies.sort();
    let extra = copies.len().saturating_sub(BACKUPS_KEPT);
    for old in copies.into_iter().take(extra) {
        let _ = fs::remove_file(old);
    }
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Board;

    #[test]
    fn an_older_file_without_a_theme_opens_on_the_default() {
        let path = std::env::temp_dir().join(format!("levha-old-{}.json", std::process::id()));
        let mut board = Board::empty();
        board.add_project("Mutfak");
        fs::write(&path, serde_json::to_string(&board).unwrap()).unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        assert_eq!(loaded.theme, ThemeId::Acik);
        assert_eq!(loaded.board.projects.len(), 1);
    }

    #[test]
    fn the_chosen_theme_is_still_there_after_a_save() {
        let path = std::env::temp_dir().join(format!("levha-theme-{}.json", std::process::id()));
        let mut board = Board::empty();
        board.add_project("Mutfak");
        save(
            &path,
            &board,
            Prefs {
                theme: ThemeId::Grafit,
                compact: true,
                language: Some(Lang::En),
            },
        )
        .unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        assert_eq!(loaded.theme, ThemeId::Grafit);
        assert!(loaded.compact);
        assert_eq!(loaded.language, Some(Lang::En));
        assert_eq!(loaded.board.active().unwrap().name, "Mutfak");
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
        assert_eq!(loaded.theme, ThemeId::Acik);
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
            .collect();
        names.sort();
        assert_eq!(names.len(), BACKUPS_KEPT);
        assert_eq!(names[0], "levha-2026-11-05.json");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_file_is_set_aside_before_the_sample_is_saved() {
        let dir = std::env::temp_dir().join(format!("levha-broken-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("levha.json");
        fs::write(&path, "{ yarım kalmış").unwrap();
        let loaded = load(&path);
        assert!(!loaded.from_disk);
        let backup = loaded.backup.expect("backup path");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{ yarım kalmış");
        assert!(!path.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}
