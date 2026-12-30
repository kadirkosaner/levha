//! The app's side of the sync folder: noticing when the save file was
//! changed by another computer, merging that in, and moving the board into
//! or out of a sync folder from Settings → Data.

use super::*;
use crate::sync;

/// How often the save file is checked for changes from elsewhere.
const CHECK_SECONDS: f64 = 2.0;

impl LevhaApp {
    /// The board as it was last read from or written to the save file:
    /// what both this computer and the other one started from.
    pub(super) fn note_written(&mut self) {
        self.disk_base = self.board.clone();
        self.disk_stamp = sync::stamp(&self.path);
    }

    /// Looks at the save file every few seconds; when someone else changed
    /// it, merges their version with this one.
    pub(super) fn watch_save_file(&mut self, ctx: &egui::Context) {
        if self.save_blocked {
            return;
        }
        let now = ctx.input(|input| input.time);
        // Wake up for the next look even when nothing else is happening.
        if now < self.next_disk_check {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                self.next_disk_check - now,
            ));
            return;
        }
        self.next_disk_check = now + CHECK_SECONDS;
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(CHECK_SECONDS));
        // Not while this computer's own write is pending: it would be
        // merged against itself.
        if self.retry_save_at.is_some() || self.dirty {
            return;
        }
        if self.syncing() {
            self.merge_conflict_copies(ctx);
        }
        self.take_disk_changes(ctx);
    }

    /// Merges in what someone else wrote to the save file since it was last
    /// read or written here. Also called right before writing, or their
    /// changes would be written over. False while the file can't be read,
    /// such as half written; it must not be replaced then.
    pub(super) fn take_disk_changes(&mut self, ctx: &egui::Context) -> bool {
        let changed = self.merge_disk_changes();
        if changed == Some(true) {
            self.note(ctx, t().sync_changes_in);
        }
        changed.is_some()
    }

    /// Whether there was something to take, or `None` if the file is
    /// unreadable.
    fn merge_disk_changes(&mut self) -> Option<bool> {
        let stamp = sync::stamp(&self.path);
        if stamp.is_none() || stamp == self.disk_stamp {
            return Some(false);
        }
        let theirs = store::read_board(&self.path)?;
        self.disk_stamp = stamp;
        if theirs == self.disk_base {
            return Some(false);
        }
        let merged = sync::merge(&self.disk_base, &self.board, &theirs);
        self.disk_base = theirs.clone();
        let changed_here = merged != theirs;
        self.take_merged(merged);
        if changed_here {
            // Ours had something theirs didn't: write the merge back.
            self.dirty = true;
        }
        Some(true)
    }

    /// Puts a merged board in place without making it an undo step: undoing
    /// would take back the other computer's changes.
    fn take_merged(&mut self, merged: Board) {
        if let Dialog::Card(editor) = &mut self.dialog {
            let project = self.board.active_project_id;
            let fresh = project.and_then(|id| merged.card(id, editor.id)).cloned();
            match fresh {
                // The open card changed on the other computer: show that.
                Some(card)
                    if Some(&card) != self.board.active().and_then(|p| p.cards.get(&editor.id)) =>
                {
                    editor.draft = card;
                }
                Some(_) => {}
                None => self.dialog = Dialog::None,
            }
        }
        self.board = merged;
        self.saved_board = self.board.clone();
        self.reset_history();
        let on_board = |id: &u64| {
            self.board
                .active()
                .is_some_and(|project| project.cards.contains_key(id))
        };
        if self.selected.is_some_and(|id| !on_board(&id)) {
            self.selected = None;
        }
        let picked: Vec<u64> = self
            .picked
            .iter()
            .copied()
            .filter(|id| on_board(id))
            .collect();
        self.picked = picked.into_iter().collect();
    }

    /// A sync service that saw two computers write at once keeps one copy
    /// beside the file. Its cards are merged in, and the copy is moved to
    /// the backups so it is handled once.
    fn merge_conflict_copies(&mut self, ctx: &egui::Context) {
        let mut merged_any = false;
        for copy in sync::conflict_copies(&self.path) {
            let Some(board) = store::read_board(&copy) else {
                continue;
            };
            let merged = sync::merge_copy(&self.board, &board);
            if merged != self.board {
                self.take_merged(merged);
                merged_any = true;
            }
            let dir = store::backup_dir(&self.path);
            let name = copy.file_name().unwrap_or_default().to_string_lossy();
            let _ = std::fs::create_dir_all(&dir);
            // The time keeps an earlier copy of the same name.
            let kept = format!("merged-{}-{name}", store::now_unix());
            if std::fs::rename(&copy, dir.join(kept)).is_err() {
                // Can't move it: leave it, but don't merge it every time.
                let _ = std::fs::remove_file(&copy);
            }
        }
        if merged_any {
            self.dirty = true;
            self.note(ctx, t().sync_copy_merged);
        }
    }

    /// The last chance to write what isn't saved yet, e.g. because the last
    /// save failed or was put off.
    pub(crate) fn save_before_exit(&mut self) {
        if self.save_blocked {
            return;
        }
        if self.merge_disk_changes().is_none() {
            let _ = store::set_aside(&self.path);
        }
        if store::save(&self.path, &self.board, self.prefs).is_ok() {
            self.note_written();
            self.retry_save_at = None;
        }
    }

    pub(crate) fn syncing(&self) -> bool {
        store::sync_folder().is_some_and(|folder| self.path.starts_with(&folder))
    }

    /// Settings → Data → Choose folder: moves the board and its attachments
    /// into `folder`, merging with a board already there.
    pub(crate) fn start_syncing(&mut self, ctx: &egui::Context, folder: &std::path::Path) {
        let target = folder.join("levha.json");
        if target == self.path {
            return;
        }
        if self.save_blocked {
            // What is open is a sample, not the board in the locked file.
            self.note(ctx, t().save_file_locked);
            return;
        }
        let joined = store::read_board(&target);
        if joined.is_none() && target.exists() {
            // A board that can't be read right now, e.g. not downloaded yet:
            // writing ours over it would lose it on every computer.
            self.note(ctx, t().sync_failed);
            return;
        }
        let (copied, written) = match &joined {
            Some(theirs) => {
                let (merged, moved) = sync::join(&self.board, theirs);
                let moved: std::collections::HashMap<String, String> = moved.into_iter().collect();
                let copied = self.board.attachment_files().iter().try_for_each(|file| {
                    let new = moved.get(file).unwrap_or(file);
                    store::copy_attachment_as(&self.path, file, &target, new)
                });
                let written = store::keep_copy(&target)
                    .and_then(|()| store::save(&target, &merged, self.prefs))
                    .map(|()| Some(merged));
                (copied, written)
            }
            None => (
                store::copy_attachments(&self.path, &target),
                store::save(&target, &self.board, self.prefs).map(|()| None),
            ),
        };
        let (Ok(()), Ok(merged)) = (copied, written) else {
            self.note(ctx, t().sync_failed);
            return;
        };
        if store::set_sync_folder(Some(folder)).is_err() {
            self.note(ctx, t().sync_failed);
            return;
        }
        crate::model::set_spread_ids(true);
        self.path = target;
        if let Some(merged) = merged {
            // Cards may have new numbers, so nothing may point at old ones.
            self.selected = None;
            self.picked.clear();
            self.composer = None;
            self.quick_add_last = None;
            self.comment_drafts.clear();
            self.take_merged(merged);
        }
        self.note_written();
        self.sync_missing = None;
        let text = fill(t().sync_started, &[&folder.display()]);
        if joined.is_some() {
            self.note(ctx, format!("{text} {}", t().sync_joined));
        } else {
            self.note(ctx, text);
        }
    }

    /// Settings → Data → Stop syncing: the board goes back to this
    /// computer's own save file, as it is now.
    pub(crate) fn stop_syncing(&mut self, ctx: &egui::Context) {
        if self.save_blocked {
            // What is open is a sample, not the board in the locked file.
            self.note(ctx, t().save_file_locked);
            return;
        }
        let local = store::local_board_path();
        let copied = store::copy_attachments(&self.path, &local);
        if copied.is_err()
            || store::save(&local, &self.board, self.prefs).is_err()
            || store::set_sync_folder(None).is_err()
        {
            self.note(ctx, t().save_failed);
            return;
        }
        crate::model::set_spread_ids(false);
        self.path = local;
        self.sync_missing = None;
        self.note_written();
        self.note(ctx, t().sync_stopped);
    }
}
