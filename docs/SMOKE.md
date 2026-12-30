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

## New in 3.1

- [ ] Copy text in another program and paste it in Levha, and the other way round.
- [ ] Win+Shift+S, then Ctrl+V in an open card, and on a highlighted card on the board.
- [ ] Calendar → Week: drag a card to an hour, to **All day** and back; click an empty hour.
- [ ] Today → **Small window**: stays on top, tick a card, open one. Close Levha to the tray: it stays and still works. Restart: it is where it was.
- [ ] Set focus to 1 minute and the break to 1, start it on a card, close to the tray: both notifications arrive and one minute is logged.
- [ ] Import a saved `.ics` file into Google Calendar or Outlook.

## New in 3.0

- [ ] Timeline: drag a bar, then its end; click a day for a card without a date.
- [ ] Card window: **Link** a card it waits for; the lock shows on the board and goes when the other is done.
- [ ] Start a timer; it runs in the status bar and lands in Summary after stopping.
- [ ] Project settings → Rules: add a ready-made rule, do what it waits for, Ctrl+Z.
- [ ] Today: star a card into My day, drag to reorder.
- [ ] Quick lists: add, tick, clear, untick all; paste several lines.
- [ ] Type `Test tomorrow 15:00 #urgent` as a new card, on the board and in quick add.
- [ ] Table: edit a field, a date and a title in place; hide a column.
- [ ] Print a project and a card: the page opens in the browser with its print window.
- [ ] Sync: update both computers, change different cards, both arrive.
