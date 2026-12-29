//! Undo and redo. The board is small, so each step keeps a whole copy of it.

use crate::model::Board;

pub struct History {
    undo: Vec<Board>,
    redo: Vec<Board>,
    last_record: f64,
}

impl History {
    const LIMIT: usize = 50;
    /// Changes closer together than this become one step, so typing a card
    /// title is undone in one go rather than letter by letter.
    const MERGE_SECONDS: f64 = 1.0;

    pub fn new() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            last_record: f64::NEG_INFINITY,
        }
    }

    /// Call with the board as it was before a change. `now` is in seconds.
    pub fn record(&mut self, before: &Board, now: f64) {
        if self.undo.is_empty() || now - self.last_record > Self::MERGE_SECONDS {
            self.undo.push(before.clone());
            if self.undo.len() > Self::LIMIT {
                self.undo.remove(0);
            }
        }
        self.last_record = now;
        self.redo.clear();
    }

    /// The next change starts a new step, however soon it comes.
    pub fn split(&mut self) {
        self.last_record = f64::NEG_INFINITY;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self, board: &mut Board) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo.push(std::mem::replace(board, previous));
        self.last_record = f64::NEG_INFINITY;
        true
    }

    pub fn redo(&mut self, board: &mut Board) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(board, next));
        self.last_record = f64::NEG_INFINITY;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_redo_walk_back_and_forth() {
        let mut history = History::new();
        let mut board = Board::empty();
        let before = board.clone();
        board.add_project("One");
        history.record(&before, 0.0);
        let after_first = board.clone();
        board.add_project("Two");
        history.record(&after_first, 5.0);

        assert!(history.undo(&mut board));
        assert_eq!(board.projects.len(), 1);
        assert!(history.undo(&mut board));
        assert!(board.projects.is_empty());
        assert!(!history.undo(&mut board));
        assert!(history.redo(&mut board));
        assert!(history.redo(&mut board));
        assert_eq!(board.projects.len(), 2);
        assert!(!history.can_redo());
    }

    #[test]
    fn quick_changes_merge_into_one_step() {
        let mut history = History::new();
        let mut board = Board::empty();
        let start = board.clone();
        board.add_project("A");
        history.record(&start, 10.0);
        let mid = board.clone();
        board.add_project("B");
        history.record(&mid, 10.4);
        assert!(history.undo(&mut board));
        assert!(board.projects.is_empty(), "both changes undone together");
        assert!(!history.can_undo());
    }
}
