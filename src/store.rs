use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Board, normalize};
use crate::theme::ThemeId;

pub fn data_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("Levha")
}

/// Returns the board, the saved theme, and whether the file was readable.
/// A missing or unreadable file comes back as the sample board, marked unsaved.
/// Older files without a theme stay on Kağıt.
pub fn load(path: &Path) -> (Board, ThemeId, bool) {
    let Ok(text) = fs::read_to_string(path) else {
        return (Board::sample(now_unix()), ThemeId::Kagit, false);
    };
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return (Board::sample(now_unix()), ThemeId::Kagit, false);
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
        Ok(board) => (normalize(board), theme, true),
        Err(_) => (Board::sample(now_unix()), ThemeId::Kagit, false),
    }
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
    fn an_older_file_without_a_theme_stays_on_paper() {
        let path = std::env::temp_dir().join(format!("levha-old-{}.json", std::process::id()));
        let mut board = Board::empty();
        board.add_project("Mutfak");
        fs::write(&path, serde_json::to_string(&board).unwrap()).unwrap();
        let (loaded, theme, from_disk) = load(&path);
        let _ = fs::remove_file(&path);
        assert!(from_disk);
        assert_eq!(theme, ThemeId::Kagit);
        assert_eq!(loaded.projects.len(), 1);
    }

    #[test]
    fn the_chosen_theme_is_still_there_after_a_save() {
        let path = std::env::temp_dir().join(format!("levha-theme-{}.json", std::process::id()));
        let mut board = Board::empty();
        board.add_project("Mutfak");
        save(&path, &board, ThemeId::Gece).unwrap();
        let (loaded, theme, from_disk) = load(&path);
        let _ = fs::remove_file(&path);
        assert!(from_disk);
        assert_eq!(theme, ThemeId::Gece);
        assert_eq!(loaded.active().unwrap().name, "Mutfak");
    }

    #[test]
    fn an_unknown_theme_name_falls_back_to_paper() {
        let path =
            std::env::temp_dir().join(format!("levha-bad-theme-{}.json", std::process::id()));
        let board = Board::empty();
        let mut value = serde_json::to_value(&board).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .insert("theme".to_owned(), serde_json::json!("mor"));
        fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
        let (_, theme, from_disk) = load(&path);
        let _ = fs::remove_file(&path);
        assert!(from_disk);
        assert_eq!(theme, ThemeId::Kagit);
    }
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}
