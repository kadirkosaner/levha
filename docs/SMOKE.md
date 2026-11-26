# Windows smoke checklist (1.6)

Run against a Release build of Levha on Windows. Tick each item once.

## Start and shell

- [ ] Double-click `Levha.exe`; sample board or last board opens.
- [ ] SmartScreen: if warned, **More info → Run anyway** works.
- [ ] Ribbon: Board / Today / Search / Palette / Archive / Settings.
- [ ] Status bar shows theme and language; both switch.

## Board

- [ ] Add a list between two lists; rename; move left/right; collapse; card limit.
- [ ] Add cards (multi-line paste); drag between lists; undo / redo.
- [ ] Open a card: labels, due date, checklist, Markdown description, comment.
- [ ] Attach an image; set as cover; close and reopen — file still there.

## Views

- [ ] Calendar: drag a card to another day; clear due date on the side panel.
- [ ] Table: sort by column; group by list; click a row to open the card.
- [ ] Summary: tiles and chart look sane; overdue list opens a card.

## Search and bulk

- [ ] Search `label:`, `date:overdue`, Turkish keys if UI is Turkish.
- [ ] Save a search; run it from the sidebar.
- [ ] Multi-select (Ctrl / Shift): move, label, due date, archive; Ctrl+Z undoes.

## Reminders and tray

- [ ] Set a reminder a minute ahead; in-app banner appears; Open / Snooze / Done.
- [ ] System notification arrives (if enabled).
- [ ] Close window with tray on: icon stays; **Show Levha** / **Quit** work.

## Files

- [ ] **Back up now**; confirm a `levha-…json` and `levha-…-files` under `%APPDATA%\Levha\backups\`.
- [ ] Restore that backup after changing a card; attachments return; Ctrl+Z undoes.
- [ ] **Export board…** writes a JSON; **Restore from file…** loads it.
- [ ] **Import from Trello…** with a small export; preview then import; Ctrl+Z undoes.
