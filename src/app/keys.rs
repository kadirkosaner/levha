//! Keyboard shortcuts that work while no window is open, and moving the
//! highlighted card with the arrows.

use super::*;

impl LevhaApp {
    /// Shortcuts that work while no window is open. Single keys and arrows only
    /// act when no text field has the keyboard.
    pub(super) fn keyboard(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let (find, redo, undo, sidebar, palette, settings) = ctx.input_mut(|input| {
            (
                input.consume_shortcut(&FIND),
                input.consume_shortcut(&REDO) || input.consume_shortcut(&REDO_SHIFT),
                !typing && input.consume_shortcut(&UNDO),
                input.consume_shortcut(&SIDEBAR),
                input.consume_shortcut(&PALETTE) || input.consume_shortcut(&PALETTE_K),
                input.consume_shortcut(&SETTINGS),
            )
        });
        if palette {
            self.open_palette();
            return;
        }
        if settings {
            self.open_settings();
            return;
        }
        if find {
            self.view = View::Board;
            self.focus_search = true;
        }
        if undo {
            self.undo(ctx);
        }
        if redo && !typing {
            self.redo(ctx);
        }
        if sidebar {
            self.sidebar_hidden = !self.sidebar_hidden;
        }
        // Escape closes an open menu first and leaves the rest alone.
        let menu_open = egui::Popup::is_any_open(ctx);
        if !menu_open && ctx.input(|input| input.key_pressed(Key::Escape)) {
            self.composer = None;
            self.list_composer = None;
            if !typing {
                self.selected = None;
                self.picked.clear();
            }
        }
        if typing || menu_open {
            return;
        }
        let help = ctx.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Text(text) if text == "?"))
        });
        if help {
            self.open_shortcuts();
            return;
        }
        let pressed = |key: Key, modifiers: Modifiers| {
            ctx.input_mut(|input| input.consume_key(modifiers, key))
        };
        if pressed(Key::N, Modifiers::NONE) {
            self.start_new_card();
            return;
        }
        if self.view != View::Board || self.board_mode != BoardMode::Lists {
            return;
        }
        let ctrl = Modifiers::COMMAND;
        for (key, dx, dy) in [
            (Key::ArrowUp, 0, -1),
            (Key::ArrowDown, 0, 1),
            (Key::ArrowLeft, -1, 0),
            (Key::ArrowRight, 1, 0),
        ] {
            if pressed(key, ctrl) {
                self.move_selected(dx, dy);
            } else if pressed(key, Modifiers::NONE) {
                self.step_selection(dx, dy);
            }
        }
        if let Some(card_id) = self.selected {
            if pressed(Key::Enter, Modifiers::NONE) {
                self.open_card(card_id);
            } else if !self.picked.is_empty() && pressed(Key::Delete, Modifiers::NONE) {
                self.archive_picked(ctx);
            } else if pressed(Key::Delete, Modifiers::NONE) {
                let next = self.neighbour_of(card_id);
                if let Some(project_id) = self.board.active_project_id
                    && self.board.archive_card(project_id, card_id)
                {
                    self.selected = next;
                    self.touch();
                    self.note_undo(ctx, t().card_archived);
                }
            }
        }
    }

    /// Open, non-collapsed lists of the active project with the cards showing.
    pub(super) fn visible_columns(&self) -> Vec<(u64, Vec<u64>)> {
        let Some(project) = self.board.active() else {
            return Vec::new();
        };
        project
            .column_order
            .iter()
            .filter_map(|id| project.columns.get(id))
            .filter(|column| !column.collapsed)
            .map(|column| {
                let context = crate::filter::Context {
                    labels: &project.labels,
                    list: &column.title,
                };
                let shown = |id: &u64| {
                    !self.filter.is_active()
                        || project
                            .cards
                            .get(id)
                            .is_some_and(|card| self.filter.matches(card, self.today, context))
                };
                (
                    column.id,
                    column.card_ids.iter().copied().filter(shown).collect(),
                )
            })
            .collect()
    }

    pub(super) fn position_of(&self, card_id: u64) -> Option<(usize, usize)> {
        self.visible_columns()
            .iter()
            .enumerate()
            .find_map(|(x, (_, cards))| cards.iter().position(|id| *id == card_id).map(|y| (x, y)))
    }

    pub(super) fn step_selection(&mut self, dx: i32, dy: i32) {
        let columns = self.visible_columns();
        let Some((x, y)) = self.selected.and_then(|id| self.position_of(id)) else {
            self.selected = columns.iter().find_map(|(_, cards)| cards.first().copied());
            return;
        };
        if dy != 0 {
            let cards = &columns[x].1;
            let y = (y as i32 + dy).clamp(0, cards.len() as i32 - 1) as usize;
            self.selected = Some(cards[y]);
            return;
        }
        // Sideways: the next list that has cards, at the closest height.
        let mut next = x as i32 + dx;
        while next >= 0 && (next as usize) < columns.len() {
            let cards = &columns[next as usize].1;
            if !cards.is_empty() {
                self.selected = Some(cards[y.min(cards.len() - 1)]);
                return;
            }
            next += dx;
        }
    }

    pub(super) fn move_selected(&mut self, dx: i32, dy: i32) {
        let Some(card_id) = self.selected else {
            return;
        };
        let Some(project_id) = self.board.active_project_id else {
            return;
        };
        let columns = self.visible_columns();
        let Some((x, y)) = self.position_of(card_id) else {
            return;
        };
        let (to, shown_at) = if dy != 0 {
            let target = y as i32 + dy;
            if target < 0 || target as usize >= columns[x].1.len() {
                return;
            }
            (x, target as usize)
        } else {
            let next = x as i32 + dx;
            if next < 0 || next as usize >= columns.len() {
                return;
            }
            (next as usize, y)
        };
        let (column, shown) = &columns[to];
        // Counted among the cards showing; a search may hide others between.
        let index = self
            .place_among_shown(*column, card_id, shown, shown_at)
            .unwrap_or(usize::MAX);
        if self.board.place_card(project_id, card_id, *column, index) {
            self.touch();
        }
    }

    /// Where in the whole list `column` a card lands when it is put at
    /// `index` among the cards `shown` there, itself not counted. `None` past
    /// the last one.
    pub(super) fn place_among_shown(
        &self,
        column: u64,
        card_id: u64,
        shown: &[u64],
        index: usize,
    ) -> Option<usize> {
        let next = *shown.iter().filter(|id| **id != card_id).nth(index)?;
        self.board
            .active()?
            .columns
            .get(&column)?
            .card_ids
            .iter()
            .filter(|id| **id != card_id)
            .position(|id| *id == next)
    }

    pub(super) fn neighbour_of(&self, card_id: u64) -> Option<u64> {
        let columns = self.visible_columns();
        let (x, y) = self.position_of(card_id)?;
        let cards = &columns[x].1;
        cards
            .get(y + 1)
            .or_else(|| y.checked_sub(1).and_then(|y| cards.get(y)))
            .copied()
    }
}
