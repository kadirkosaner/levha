# Changelog

**English** · [Türkçe](CHANGELOG.tr.md)

All notable changes to Levha are listed here. Versions follow [Semantic Versioning](https://semver.org).

## [3.1.0] - 2026-12-30

### Added
- **Paste a screenshot** with Ctrl+V into an open or highlighted card; it is attached as a picture.
- **Week view** in the calendar: cards with a time stand at their hour, as tall as their estimate. Drag a card to another hour, or click an empty one to add a card there.
- **Small window**: My day or a quick list in a little window that stays on top of the others, also while Levha is in the tray. Open it from Today or from a list.
- **Focus time**: set how many minutes you work and rest, and start it on a card. The time is logged on the card, and a notification tells you when to stop and when the break is over.
- **Calendar file (.ics)**: save due dates for Google Calendar, Outlook or Apple Calendar, under Settings → Import and export.

### Fixed
- Copying and pasting between Levha and other programs. Until now, text could only be copied and pasted inside Levha.

## [3.0.0] - 2026-12-30

The biggest update so far. **If you sync between computers, update all of them together:** an older version drops the new data (links, times, rules, quick lists) when it saves.

### Added
- **Timeline**: a new tab with cards as bars over days, weeks or months. Drag a bar to move it, or its end to change how long it takes.
- **Linked cards**: a card can wait for another or be part of a bigger one, also across projects. Waiting cards show a lock, bigger cards count their finished parts, and the timeline draws arrows.
- **Rules**: a project can move, label, date, complete or archive cards by itself. In Project settings, with ready-made ones to start from.
- **Time tracking**: a timer and an estimate on every card, and totals by week, project and card in Summary.
- **My day** in Today: pick cards with the star and drag them into order.
- **Quick lists**: short lists to tick off, such as shopping, in the sidebar.
- **Checklists on the board**: click a card's checklist count to open it and tick items there. Items can have dates, be dragged into order and be turned into cards.
- **Smart titles**: `Pay the bill tomorrow 15:00 #urgent` sets the date, time and label, on the board and in quick add.
- **Priority** on cards: low, medium, high.
- **Print or save as PDF**, for a project or one card.
- Drag lists by their header, and sort the cards of a list.
- Move a card to another project from its menu.
- Repeat every few days, weeks or months, or on weekdays only.

### Changed
- **Table**: change labels, dates, priority, fields and titles right in the cell, hide columns, and keep the card names in sight while scrolling sideways.
- The spreadsheet export has priority, estimate and time worked.

## [2.2.4] - 2026-12-30

This version comes out of a full check of the code. Updating is recommended, above all if you keep Levha in a synced folder.

### Fixed
- **Crashes:** undoing a new project, and showing a very large image (as a cover, Levha then closed at every start).
- **Undo in text boxes:** Ctrl+Z in a card's title or checklist could bring in text from another card or item.
- **Syncing:**
  - Edits are no longer lost when one computer changes a card, list or project that the other deleted.
  - Connecting two boards that were started separately keeps both. Before, cards that happened to share a number could replace each other.
  - Changes from the other computer are taken in right before saving, a file that can't be read for a moment is never replaced, and conflict copies are kept in the backups.
  - Labels added on two computers no longer clash.
- **Backups:** restoring one no longer deletes attachments added since.
- **Trello import:** long comments, long checklist items and labels past the limit are kept instead of cut. Links with brackets work.
- **Reminders and dates:** changing a reminder that was already dismissed makes it go off again. A monthly card for the 31st goes back to the 31st after a shorter month. Days follow your own time zone.
- **Moving cards:** Ctrl+arrows work while searching, and a card dropped on the sidebar no longer lands in a hidden list.
- **Today:** actions there no longer change cards picked earlier on the board.
- **Card window:** following a link to another card keeps a comment you haven't sent. Text boxes stop at their limit instead of cutting the end when saving, and a long title on a new card is kept whole in the description.
- **Numbers:** "1.500,50" is read as 1500.50.
- **Smaller ones:** clicking inside a rename window no longer selects everything again; quick add stays open when you close its list; the summary counts cards correctly after the done list is renamed; saved searches from the search window open the board; Excel no longer reads checklist progress as a date; Levha says so when no more templates or searches can be saved; an update check on a dead connection gives up.

## [2.2.3] - 2026-12-29

### Added
- 24 more interface languages; Levha now speaks 36: Azerbaijani, Bulgarian, Catalan, Croatian, Czech, Danish, Dutch, Estonian, Finnish, Greek, Hungarian, Indonesian, Kazakh, Latvian, Lithuanian, Norwegian, Romanian, Serbian, Slovak, Slovenian, Swedish, Traditional Chinese, Ukrainian and Vietnamese. If a wording reads wrong in your language, please open an issue.

### Fixed
- Korean text showed as boxes on Windows unless the interface was in Korean, also in the list of languages at the first start.
- On a computer whose graphics driver is missing or too old, Levha closed without a word. It now says what is wrong and what usually helps.

## [2.2.2] - 2026-12-29

### Fixed
- The empty Today view says it shows the next seven days, not only today and tomorrow.

### Added
- The README, the changelog and the release notes are in Turkish as well as English.

## [2.2.1] - 2026-12-29

### Fixed
- After Ctrl+Z, the notice about the undone change stayed up, and its **Undo** button would have undone the change before it as well. The notice now goes away.
- Deleting one checklist item shows a notice with an **Undo** button, like other deletions.

## [2.2.0] - 2026-12-29

### Changed
- **A simpler layout**: the icon ribbon is gone. One sidebar holds search, Today, your projects and settings, and Ctrl+B folds it into a strip of icons. The project's name, its views, and search and filter have a line each above the board.
- **The card window** is one column: the title and list on top, buttons for labels, date, checklist, files and cover below them, then the card itself. Archive, delete and templates are in the ⋯ menu. Long titles and checklist items wrap instead of running off. The date popup shows the calendar beside the time, reminder and repeat.
- **Settings** and **Project settings** share one frame that fits small windows. Backup and sync, and import and export, have sections of their own; labels and fields are edited in place, and the archive is a section of Project settings.
- Deleting a card, label, field, checklist or comment no longer asks: a notice says what happened, with an **Undo** button.
- Search and filter hide the cards that don't match, on the board and in the calendar, instead of dimming them. New filters: no label, no date.
- **Today** also lists the next seven days, and a circle on each card marks it done.
- The first Escape leaves the text box, the second closes the window. A click that closes a menu no longer closes the card behind it.
- Unticked boxes and secondary text are easier to see in every theme, and scroll bars have a lane of their own instead of covering buttons.

### Added
- **Right-click menus** on cards (board, calendar, table, Today), lists and projects: label, date, move, copy, archive.
- Drag projects in the sidebar to put them in order.
- Click a day on the calendar to add a card due then. A card over several days can be dragged by any of its days.
- New project opens with a choice of your templates.
- Overdue and coming cards in the summary open as a list.

### Fixed
- A comment or checklist item typed but not yet added is kept when the card is closed.
- Text ran over buttons or out of its place in the Today view, the table, the summary and long translations.
- Dropping a card while a filter was on could put it in the wrong place.
- The scroll position of one settings section carried over to the next.

## [2.1.0] - 2026-12-29

### Added
- **Quick add**: Ctrl+Alt+Space opens a small window from anywhere in Windows, even while Levha waits in the tray. Type the card, pick the project and list (the open project's first list is already chosen), press Enter. If Levha was in the tray it goes back there. Also in the tray menu and the command palette.
- **Custom fields**: give a project its own fields, such as Customer (text), Amount (number) or Priority (a choice of options). Add and change them from **Fields** in the card window; every card of the project can then fill them in. In the table view each field is a column you can sort by, numbers by value. Search finds field values too.
- **Export as CSV** (Settings → Files and backups, or the command palette): the open project's cards in a spreadsheet, with custom fields as columns. It uses a semicolon where Excel expects one (languages that write decimals with a comma) and opens with the right letters in Excel.
- **Project settings** (the project's ⋯ menu in the sidebar or on the board, or the command palette): the name, a colour of its own for the sidebar, the board background, labels, custom fields and the archive in one window, with deleting the project at the foot.
- **Search in the archive**: the archive window has a search box for titles and descriptions.

### Fixed
- Clicking a card to open it no longer lifts it out of its list for a moment: a card starts moving only once the mouse really moves, and then stays under the pointer where it was grabbed instead of jumping to its centre. Same in the calendar.
- The card window's colour or image cover now reaches both edges of the window.
- The ⋯ menu buttons are drawn as three clear dots instead of faint specks, and projects in the sidebar show a coloured square in line with their name instead of a small folder icon.


## [2.0.0] - 2026-12-29

### Added
- **Time on the due date**: tick **Time** in the date popup and pick the hour and minute. It shows beside the date on the card, in the card window, in the table and on the calendar, where timed cards come first on their day. A new reminder starts at that time.
- **Start date**: the date popup has a **Start date** tab. A card with one shows its span, e.g. "Dec 28 – Dec 30", and appears on every day in between on the calendar, lighter before its due day. Moving the card on the calendar keeps its length, and a repeating card brings its start along.
- Trello import keeps the due time and the start date.
- **Sync folder** (Settings → Files and backups): keep the board in a folder that OneDrive, Dropbox or Google Drive syncs, and pick the same folder on your other computers. Levha checks the file every few seconds and merges changes from another computer with this one's: what only one side changed is taken from that side, cards added on both stay, and where both changed the same thing this computer's version wins. "Conflicted copies" that sync apps leave beside the file are merged in and moved to the backups. Choosing a folder that already holds a board merges the two; **Stop syncing** brings the board back to this computer. Attachments move along.
- A **New project** row at the foot of the project list in the sidebar, beside the small + next to Projects, so adding a project is easy to find.
- **Update and restart** on Windows: when Settings → About finds a newer release, one click downloads its Levha.exe, checks it against the release's SHA-256, puts it in place of the running copy and restarts into it. The old copy is removed at the next start. If the folder can't be written to, the download page is still there.

## [1.9.0] - 2026-12-29

### Added
- While dragging a card near the edge of the board, the board scrolls that way, and near the top or bottom of a long list, the list scrolls; the closer to the edge, the faster.
- The sidebar slides in and out.
- An empty list says it has no cards yet instead of showing a blank gap.
- The window's title bar follows the theme, so a dark theme no longer sits under a white title bar on Windows.

### Changed
- Built on egui and eframe 0.38, tray-icon 0.29 and the latest versions of the other libraries.
- Large boards are much faster: cards scrolled out of view are no longer laid out every frame. A board of 2,000 cards went from about 25 ms to 4 ms a frame.
- On Windows, files and links open through Windows itself rather than a command line, so names with spaces or commas open and show in their folder correctly.

### Fixed
- Attachments are no longer deleted after a damaged save file was set aside, and files that a backup still refers to are kept, so restoring a backup brings its attachments back.
- A save file that can't be read or moved aside, e.g. because another program holds it, is no longer replaced by the sample board; Levha says so and doesn't save that session.
- A save that fails is tried again every few seconds instead of being dropped, and every save is written to disk before the old file is replaced.
- Backups are listed and pruned by the time they were made; a manual backup no longer counts as older than that morning's daily copy.
- On Windows, starting Levha while it is already running, e.g. in the tray, brings the open window forward instead of starting a second copy that would save over the first.
- On Windows, the tray menu kept working only in the language Levha started in; after switching the language its items could stop responding.
- Typing into an empty description stopped after the first letter.
- Ticking a repeating card done in the card window, then unticking and ticking it again, made a second copy.
- A reminder marked done from the banner while its card was open could be undone by the card window; the banner now waits until the window is closed.
- Clicking a task box toggled the first "[ ]" on the line, which could be in the item's text instead of its box.
- A bracket earlier on a line swallowed a later Markdown link.
- Label, due date and cover popups opened from "Add to card" closed after the first choice.
- Delete and the card keys acted in the calendar, table and summary on cards that weren't shown; picks are cleared when switching views.
- Shift and a click picked cards in folded lists and cards faded out by a search.
- Ctrl and a click left the already highlighted card out of the pick.
- Undo and redo jumped back to the project open at the time; the open project now stays, and switching projects is remembered without becoming an undo step.
- A label deleted while a filter used it left every card faded.
- New card (N or the palette) did nothing in the calendar, table or summary, or when the selected card's list was folded.
- The command palette mixed project and card results under repeated headings, and many cards could push matching projects out.
- Trello import: titles over 80 characters are kept whole at the top of the description, and checklist items over 50 follow there as task boxes.

## [1.8.0] - 2026-11-26

### Added
- **Card templates**: from a card’s side panel, **Save as card template** keeps title, description, labels, checklist and cover. Templates appear in the sidebar and the command palette; a click adds a new card to the open project’s first list (checklist items start unticked; missing labels are created).

### Changed
- Project and card template sidebar UI lives in `templates.rs`.

## [1.7.0] - 2026-11-26

### Added
- **Project templates**: save a project's lists and labels from its menu (**Save as template**). Templates appear in the sidebar; click one to create a new project from that shape (cards are not copied).
- Richer search filters: `has:attachment` / `has:comment` (and Turkish `var:ek` / `var:yorum`), plus `no:attachment` / `no:comment` (`yok:ek` / `yok:yorum`).
- Choosing several labels in the sidebar filter now requires **all** of them on a card (AND).
- **Portable mode**: put an empty file named `portable` next to `Levha.exe` (or create a `Levha.data` folder there). Board files then live in `Levha.data` beside the app.
- **Update check**: Settings → General can look up the latest GitHub release when you open About. A newer version links to the download page.

## [1.6.0] - 2026-11-26

### Added
- Export the board: **Export board…** under Settings → Files and backups, or from the command palette, saves your board and settings as a Levha JSON file you choose.
- **Restore from file…** opens a Levha JSON export or backup from anywhere and replaces the board; Ctrl+Z undoes it.
- Backups now keep attachments too: each backup JSON has a sibling `-files` folder. Restoring a backup (or a file that has that folder) puts the attachments back.
- Release builds publish `Levha.exe.sha256` next to the executable. The README explains SmartScreen (**More info → Run anyway**) and how to check the hash.
- `docs/SMOKE.md`: a Windows checklist for tray, reminders, views, search, bulk actions and files.

### Changed
- Text, confirm, shortcuts and empty-board modals live in `dialogs.rs`, so `app.rs` is smaller.

## [1.5.0] - 2026-11-26

### Added
- Summary view: a fourth tab shows how the project is going: cards done this week, overdue, open and due this week, a bar chart of cards finished per week over the last eight weeks, cards per list, and the five most overdue cards (click one to open it).
- Table view: a Table tab beside Board and Calendar lists every card with its list, labels, due date, checklist progress and creation date. Click a column heading to sort by it (again to reverse, a third time for the board order). Cards can be grouped by list. Search and filter hide the rows that don't match. Click a row to open the card.

- Advanced search in the search box and the command palette: `label:`, `list:`, `date:overdue` / `today` / `tomorrow` / `week` / `done`, `no:date`, `no:label`, and `-` in front of any term to leave it out. Turkish keys work too (`etiket:`, `liste:`, `tarih:gecikti`, `yok:tarih`). Recognised terms are coloured as you type, and hovering over the search box shows them.
- Saved searches: the bookmark button beside the search box keeps a search in the sidebar; a click runs it again on the open project.
- Multi-select: Ctrl and a click picks cards one by one, Shift and a click picks a range. A bar along the bottom moves the picked cards to another list, puts a label on or takes it off, sets or clears their due date, or archives them. Dragging one picked card brings the others along, Delete archives them, and Ctrl+Z undoes each of these in one step.
- A welcome window on first start asks for the interface language, with the computer's language already chosen. Choosing another one shows the window in it right away and remakes the sample board in that language.

### Fixed
- Cards imported from Trello get their real creation date, read from the Trello card id.
- Settings: theme tiles and keyboard keys on the right edge were cut off under the scroll bar, especially with a larger interface size. Shortcut rows are now compact, with the keys lined up with their names.
- Publishing a release on GitHub no longer starts two builds of the same version.

## [1.4.0] - 2026-11-24

### Added
- Import a board from Trello: export it from Trello as JSON, then choose **Import from Trello…** under Settings → Files and backups or in the command palette. A preview shows what will come in before anything changes. Lists, cards, labels with their colors, due dates, covers, descriptions, checklists and comments carry over; Trello attachments become links in the description. Archived cards can come along into the project's archive. Ctrl+Z undoes the import.

### Changed
- When the header is narrow, the Board and Calendar tabs show only their icons.

## [1.3.0] - 2026-11-24

### Added
- Card descriptions use Markdown: headings, bold, italic, lists, task boxes you can tick, quotes, code, and links. Click the description to edit it; it shows formatted again when you click away.
- `[[Card title]]` links to another card in the same project and opens it.
- Attachments: add files from the card window or drop them onto it. Images show a thumbnail and can be used as the card's cover. Files are copied into the data folder, up to 100 MB each and 30 per card.
- Comments, and a history of each card: when it was created, moved between lists, archived, restored and marked done.
- Cards show how many attachments and comments they have.
- Search also looks through comments and attachment names.
- Calendar view: a Calendar tab beside Board shows the month with each card on its due date. Drag a card to another day to change its date, or onto "No due date" to clear it.
- Reminders: set one from the due date, on the day or 1, 2 or 7 days before, at a chosen time. When it goes off a reminder appears in the corner of the window, with Open card, Snooze 1 hour and Mark done.
- On Windows, reminders also show as system notifications, and closing the window keeps Levha running in the notification area, so they still arrive. Both can be turned off under Settings → General.
- Repeating cards: every day, week or month. When a repeating card is marked done, the next one opens below it with its checklist and task boxes unticked.
- Cards show a bell when they have a reminder and a loop when they repeat.

### Fixed
- Search in languages other than Turkish: a capital I now matches a small i, so "idea" finds "Idea".

## [1.2.0] - 2026-11-24

The first published build since 1.0.0, so it also carries everything listed under 1.1.0 below.

### Added
- Ten more interface languages: German, Spanish, French, Italian, Brazilian Portuguese, Russian, Polish, Japanese, Simplified Chinese and Korean.
- Chinese, Japanese and Korean text shows using a font from the operating system, in every interface language.

### Changed
- The language in the status bar opens a list of languages instead of switching between two.
- Release builds start from a release published on GitHub as well as from a pushed tag, with or without a leading "v".

## 1.1.0 - 2026-11-24

Not published on its own; everything here ships in 1.2.0.

### Added
- English interface alongside Turkish. The first start follows the system language; switch under Settings → General or from the status bar.
- Ribbon, command palette (Ctrl+P / Ctrl+K), status bar and breadcrumb header.
- Settings window with General, Appearance, Board, Hotkeys, Files and backups, and About sections.
- Interface size, list width, label names on cards, status bar and "open on Today" preferences.
- "Back up now" and restoring any backup, which can itself be undone.
- MIT license.
- Application icon, shown in the window, the taskbar and Explorer, and version details in the file properties.

### Changed
- Lucide icons throughout the interface.
- Themes are saved as `light`, `sand`, `dark` and `graphite`. Files using the earlier Turkish names open unchanged.
- Backups live in `backups/` next to the save file. An existing `yedekler/` folder is moved there on first start.
- A save file that can't be read is set aside as `levha-corrupt-<time>.json`.
- `Levha.exe` is published on the Releases page instead of being kept in the repository.

## 1.0.0 - 2026-11-23

### Added
- Projects with lists and cards, drag and drop, undo and redo.
- Card labels, due dates, covers, checklists and descriptions.
- Search, filters, the Today view and the archive.
- Four themes and board backgrounds.
- Daily backups of the save file.

[1.5.0]: https://github.com/kadirkosaner/levha/releases/tag/1.5.0
[1.4.0]: https://github.com/kadirkosaner/levha/releases/tag/1.4.0
[1.3.0]: https://github.com/kadirkosaner/levha/releases/tag/1.3.0
[1.2.0]: https://github.com/kadirkosaner/levha/releases/tag/1.2.0
