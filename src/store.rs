use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{normalize, Board};

pub fn data_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("Levha")
}

/// Returns the board and whether it was read from disk.
/// A missing or unreadable file comes back as the sample board, marked unsaved.
pub fn load(path: &Path) -> (Board, bool) {
    let Ok(text) = fs::read_to_string(path) else {
        return (Board::sample(now_unix()), false);
    };
    match serde_json::from_str::<Board>(&text) {
        Ok(board) => (normalize(board), true),
        Err(_) => (Board::sample(now_unix()), false),
    }
}

pub fn save(path: &Path, board: &Board) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(board).expect("board serializes");
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, text)?;
    fs::rename(temporary, path)?;
    Ok(())
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}
