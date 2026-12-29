# Windows smoke checklist (1.8)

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
- [ ] Search `has:attachment` / `has:comment` (or `var:ek` / `var:yorum`); `no:attachment`.
- [ ] Sidebar: pick two labels — only cards with both stay bright.
- [ ] Save a search; run it from the sidebar.
- [ ] Multi-select (Ctrl / Shift): move, label, due date, archive; Ctrl+Z undoes.

## Templates and portable

- [ ] Project menu → **Save as template**; template appears in the sidebar.
- [ ] Click the template; name a new project; lists and labels match, no cards.
- [ ] Open a card → **Save as card template**; it appears under Card templates.
- [ ] Click the card template (or pick it in the command palette); new card opens with title, note, labels, checklist (unticked) and cover.
- [ ] (Optional) Put an empty `portable` file next to `Levha.exe`, restart; data under `Levha.data`.
- [ ] Settings → About: with update check on, status or newer version link shows.

## Reminders and tray

- [ ] Set a reminder a minute ahead; in-app banner appears; Open / Snooze / Done.
- [ ] System notification arrives (if enabled).
- [ ] Close window with tray on: icon stays; **Show Levha** / **Quit** work.

## Files

- [ ] **Back up now**; confirm a `levha-…json` and `levha-…-files` under `%APPDATA%\Levha\backups\`.
- [ ] Restore that backup after changing a card; attachments return; Ctrl+Z undoes.
- [ ] **Export board…** writes a JSON; **Restore from file…** loads it.
- [ ] **Import from Trello…** with a small export; preview then import; Ctrl+Z undoes.
