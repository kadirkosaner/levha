use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Board, normalize};
use crate::theme::ThemeId;

pub fn data_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("Levha")
}

pub struct Loaded {
    pub board: Board,
    pub theme: ThemeId,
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
    if let Some(object) = value.as_object_mut() {
        object.remove("theme");
    }
    match serde_json::from_value::<Board>(value) {
        Ok(board) => Loaded {
            board: normalize(board),
            theme,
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

pub fn save(path: &Path, board: &Board, theme: ThemeId) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut value = serde_json::to_value(board).expect("board serializes");
    if let Some(object) = value.as_object_mut() {
        object.insert(
            "theme".to_owned(),
            serde_json::to_value(theme).expect("theme serializes"),
        );
    }
    let text = serde_json::to_string_pretty(&value).expect("board serializes");
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, text)?;
    fs::rename(temporary, path)?;
    Ok(())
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
        save(&path, &board, ThemeId::Grafit).unwrap();
        let loaded = load(&path);
        let _ = fs::remove_file(&path);
        assert!(loaded.from_disk);
        assert_eq!(loaded.theme, ThemeId::Grafit);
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
