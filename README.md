# Levha

**English** · [Türkçe](README.tr.md)

[![CI](https://github.com/kadirkosaner/levha/actions/workflows/ci.yml/badge.svg)](https://github.com/kadirkosaner/levha/actions/workflows/ci.yml)

A project board for Windows, in the spirit of Trello. It runs as one small program: double-click `Levha.exe` and it opens. No browser, no account, no internet. Your cards stay on your computer.

The interface is available in 36 languages: English, Türkçe, Azərbaycanca, Bahasa Indonesia, Català, Čeština, Dansk, Deutsch, Eesti, Español, Français, Hrvatski, Italiano, Latviešu, Lietuvių, Magyar, Nederlands, Norsk (bokmål), Polski, Português (Brasil), Română, Slovenčina, Slovenščina, Srpski, Suomi, Svenska, Tiếng Việt, Ελληνικά, Български, Қазақша, Русский, Українська, 日本語, 简体中文, 繁體中文 and 한국어.

![Levha board in the Light theme](docs/board-light.png)

## Features

**Boards and lists**

- Pick a project on the left or create a new one. Each project starts with three lists: To do, Doing, Done.
- Add lists from the **Add a list** box on the right, or to the right of any list from its `···` menu. Click a list's title to rename it; move it from the same menu.
- Drag a list by its header to move it, and sort its cards by date, name, label, priority or age from its `···` menu.
- Drag cards between lists or within a list. While you drag, a dashed slot opens where the card will land.
- **Smart titles**: type `Pay the bill tomorrow 15:00 #urgent` and the card gets its date, time and label by itself. What was understood shows under the box; click it to keep the words in the title. Dates are read in English, Turkish and the interface language.
- Type or paste several lines while adding a card and each line becomes its own card (Shift+Enter starts a new line).
- From a list's `···` menu:
  - **Collapse list** folds it into a narrow strip with the title on its side. Click to open it again; you can still drop cards on it.
  - **Card limit** turns the card count red when the list holds more cards than you set. Adding cards is not blocked.
  - **Archive all cards** clears a list, for example Done.

**Cards**

Click a card to open it:

- The buttons under the title add a label, a date, a checklist, a file, a priority, a link, a time or a cover. The `···` in the corner saves the card as a template, prints, archives or deletes it.
- **Priority**: low, medium or high, as a small flag.
- **Linked cards**: say that a card waits for another one, or make smaller cards part of a bigger one. A waiting card shows a lock until the other is done, and a bigger card counts its finished parts. Links work across projects.
- **Time**: start the timer while you work on a card, or type the time in, and compare it with your estimate. The running timer shows in the status bar. **Focus** runs the timer for as many minutes as you set, then a break as long as you set.
- **Labels**: each project starts with six (Easy, Waiting, Important, Urgent, Idea, Info). On the card they show as a small colored dot and a name. Rename them, recolor them or add your own.
- **Due date** from a calendar, with an optional **time** and **start date**. A date turns yellow when it is close and red when it is late; a green check marks it done.
- **Reminder** on the day or 1, 2 or 7 days before the due date, at a time you pick, and **Repeat** every day, week or month, every few of them, or on weekdays only. When a repeating card is done, the next one opens below it.
- **Cover**: a soft colored band, or one of the card's images.
- **Checklist** with progress on the card, such as `☑ 2/4`. Click that count to open the checklist on the board and tick items there. Items can have a date, be dragged into order, and be turned into cards of their own.
- **Description** in Markdown: headings, **bold**, *italic*, lists, task boxes you can tick (`- [ ]`), quotes, `code` and links. `[[Card title]]` links to another card in the project. Click the description to edit it.
- **Attachments**: add files with the **Attachment** button or drop them onto the card window, or paste a screenshot with Ctrl+V. Images show a thumbnail. Files are copied into Levha's data folder, so the card keeps them even if the original moves.
- **Comments**, and behind **Show history** when the card was created, moved, archived, restored or marked done.

Changes are saved as you make them. Close the card with Esc, the × button or a click outside. Right-click a card, on the board or in any other view, to label it, date it, move it, copy it or archive it without opening it.

![The card window](docs/card.png)

**Finding things**

- **Search** (Ctrl+F) looks through card titles, descriptions, checklist items, comments and attachment names. I, ı, İ and i all match each other, so search works the same whatever language the cards are in.
- **Search terms** narrow things down: `label:urgent`, `list:doing`, `date:overdue` (or `today`, `tomorrow`, `week`, `done`), `no:date`, `no:label`, and `-` in front of a term to leave it out. Turkish keys work as well (`etiket:acil`, `tarih:gecikti`). They work in the command palette too. Keep a search you use often with the bookmark button beside the search box; it appears under **Saved searches** in the sidebar.
- **Filter** by label or by due state, including cards with no label or no date. Lists show only the cards that match, and the status bar says how many there are.
- **Today** in the sidebar gathers late cards and cards due in the next seven days from every project. Tick the circle to mark one done. **My day** at the top is your own plan: add cards with the star and drag them into the order you want.
- **Timeline** shows cards as bars over days, weeks or months, with arrows between linked cards. Drag a bar to move it, or its end to make it longer. Click a day in the row of a card without a date to give it one.
- **Table** lists every card with its list, labels, due date, priority, custom fields, checklist progress and creation date. Click a cell to change it where it stands, a column heading to sort, and **Columns** to hide what you don't need. The card names stay in sight when you scroll sideways.
- **Summary** shows number tiles (finished in the last seven days, overdue, open, due in the next seven days; click overdue or due to see those cards), a bar chart of cards finished per week, cards per list and the most overdue cards. If you use the timer, it also adds up your time by week, project and card.
- **Calendar**, the tab beside Board, shows the month with each card on its due date, or on every day from its start date to its due date. Drag a card to another day to move its date; cards without a date wait on the right until you drop them on a day. Click a day to add a card due then. **Week** shows the days with their hours: drag a card to the hour you want.

**Quick lists**

For things that don't need a board, such as shopping: press **+** beside **Quick lists** in the sidebar, name the list and type. Tick things off, clear the ticked ones, or untick them all to use the list again next week. Paste several lines and each becomes an item. **Small window** keeps the list, or My day, in a little window on top of the others.

![A quick list](docs/quick-list.png)

**Rules**

**Project settings → Rules** lets a project do small things by itself: when a card enters a list, gets a label, is completed or stays in a list for some days, mark it completed, move it, add or remove a label, set its due date or archive it. Four ready-made rules are one click away. A rule works on what changes from then on, and Ctrl+Z undoes what it did.

**Printing**

**Print or save as PDF**, in the `···` menu of a project or a card, opens a clean page in your browser with its print window. Choose a printer or "Save as PDF" there.

**Safety**

- **Undo** with Ctrl+Z and **redo** with Ctrl+Y, up to 50 steps.
- **Archive** a card instead of deleting it (right-click it, or press Delete on a selected card). Restore it from **Archive** in the project's `···` menu. Deleting asks no question; the notice that appears has an **Undo** button.
- A **daily backup** of the save file and attachments is kept for 10 days (JSON plus a sibling `-files` folder). Back up by hand or restore any copy under **Settings → Backup and sync**; a restore can itself be undone with Ctrl+Z.
- **Settings → Import and export** saves the board and settings as a JSON file wherever you choose. **Restore from file** opens that file (or a backup) again; Ctrl+Z undoes it. A backup's `-files` folder restores attachments when present; a plain export JSON does not include them.
- If the save file can't be read, Levha does not overwrite it. It moves it aside as `levha-corrupt-<time>.json` and opens with a sample board.

**Getting around**

- The **sidebar** holds search, Today, your projects and settings. Drag projects to put them in order; right-click one, or use its `···`, for its menu. Ctrl+B folds the sidebar into a narrow strip of icons.
- **Search everything** (Ctrl+P or Ctrl+K) finds any command, project or card from one box.
- The **status bar** at the bottom shows how many cards the project has, how many are late in all projects (click it to see them) and when the board was last saved.

![The calendar](docs/calendar.png)

![The timeline](docs/timeline.png)

![The table](docs/table.png)

**Quick add**

Press **Ctrl+Alt+Space** anywhere in Windows, even while Levha is in the tray, to add a card without looking for it first: type it, pick the project and list, press Enter. It is also in the tray menu and the command palette (Ctrl+P). If another program already uses the shortcut, the tray menu and the palette still work.

**Project settings**

The ⋯ menu of a project, in the sidebar or above the board, opens **Project settings**: its name, colour and background, its labels, its custom fields, its rules and its archive, each in a section of its own.

**Custom fields**

**Project settings → Fields** adds fields of your own to the project: text, a number, or a choice from a list such as "Low, Medium, High". Every card of the project can fill them in; the table view shows them as sortable columns, and search finds their values.

**Spreadsheet export**

Settings → Import and export → **Spreadsheet (CSV)** saves the open project's cards for Excel or Google Sheets, custom fields included. **Calendar file (.ics)** saves the due dates of this project or of all projects for Google Calendar, Outlook or Apple Calendar.

**Sync between computers**

Under **Settings → Backup and sync → Sync folder**, choose a folder that OneDrive, Dropbox or Google Drive keeps in step, then choose the same folder on your other computers. The board and its attachments move there. Levha looks at the file every few seconds; when another computer changed it, both sets of changes are merged, and where both changed the same thing, the computer you're on wins. Copies that a sync app leaves after two computers wrote at once ("conflicted copy") are merged in and moved to `backups/`. If the folder can't be found at start, for example because the drive isn't connected, Levha opens this computer's own copy and says so. **Stop syncing** brings the board back to this computer. Use the same version of Levha on all of them: an older version drops what it doesn't know when it saves.

**Reminders**

When a reminder goes off it shows in the corner of the window with **Open card**, **Snooze 1 hour** and **Mark done**. On Windows it also arrives as a system notification, and closing the window keeps Levha running in the notification area so reminders still come; quit from its icon there. Both are under **Settings → General**.

![The command palette](docs/palette.png)

**Working with many cards**

Hold Ctrl and click cards to pick them one by one, or Shift and click to pick a range. A bar at the bottom then moves them all to another list, puts a label on them, sets their due date or archives them. Dragging one of them brings the rest along. Esc clears the selection, and Ctrl+Z undoes each action in one step.

**Keyboard**

Press `?` for the full list. Arrows move between cards, Enter opens one, Ctrl+arrows move the card, N adds a card, Delete archives, Ctrl+B hides the sidebar, Ctrl+, opens settings.

**Settings**

The interface is quiet on purpose: color appears only when it means something. Settings (at the foot of the sidebar, or Ctrl+,) are grouped like in other modern apps:

- **General**: language, whether to open on Today, and on Windows the tray and reminder notifications.
- **Appearance**: one of four themes (Light, Sand, Dark, Graphite), interface size, list width, compact view, label names on cards, the status bar.
- **Hotkeys**: every keyboard shortcut.
- **Backup and sync**: a "Back up now" button and the list of backups, each with **Restore**; the sync folder and the data folder.
- **Import and export**: a Trello board, the whole board as a file, or the open project as a spreadsheet.
- **About**: version and credits, and a check for a newer release. On Windows, **Update and restart** downloads it, checks its SHA-256 and restarts into it.

![Settings](docs/settings.png)

Each project can also get a soft **Background** tone: Plain, Stone, Mist or Paper.

![Levha in the Dark theme](docs/board-dark.png)

## Getting started

Download `Levha.exe` from the [Releases page](https://github.com/kadirkosaner/levha/releases/latest) and double-click it. Nothing needs to be installed. The first start opens a sample board. Click "Got it" and the tip doesn't come back.

Each release also has a `Levha.exe.sha256` file so you can check the download. On Windows PowerShell:

```powershell
Get-FileHash .\Levha.exe -Algorithm SHA256
```

Compare the hash with the contents of `Levha.exe.sha256`.

### Windows SmartScreen

Levha is not code-signed yet, so Windows may warn the first time you open it. Choose **More info**, then **Run anyway**. The warning is about the missing publisher signature, not about the file being changed; the checksum above confirms you have the release build.

### Language

On first start Levha asks which language to use, with your computer's language already chosen (English if it isn't one of them). The sample board is made in the language you pick. Change it any time under **Settings → General**.

Chinese, Japanese and Korean use a font that comes with the operating system (Microsoft YaHei, Microsoft JhengHei, Yu Gothic and Malgun Gothic on Windows), so the program stays small. Text in these scripts typed into cards shows in every interface language. Lists, labels and the sample board are named in the language that was active when they were made; switching languages later doesn't rename them.

## Moving from Trello

In Trello, open the board's menu, choose **Print, export and share**, then **Export as JSON**, and save the file. In Levha choose **Import from Trello…** (Settings → Import and export, or Ctrl+P) and pick that file. A preview shows the board's lists and how many cards, checklist items and comments it has before anything changes.

The board becomes a new project. Lists, cards, labels and their colors, due dates and whether they are done, cover colors, descriptions, checklists and comments come along. A card with several checklists gets one, with each list's name as a heading item. Trello attachments stay on Trello's servers; they become links at the end of the card's description. Archived cards can be brought into the project's archive. Ctrl+Z undoes the whole import.

## Where your data lives

Everything is in one file on your computer. On Windows:

```
%APPDATA%\Levha\levha.json
```

All settings are stored in the same file. Attachments are copied to `%APPDATA%\Levha\attachments\`, one folder per card; a copy that no card uses any more is deleted the next time Levha starts. On the first start of each day a copy of the save file goes to `%APPDATA%\Levha\backups\` as `levha-YYYY-MM-DD.json`, with attachments in a sibling `levha-YYYY-MM-DD-files\` folder; the last 10 backups are kept. **Open folder** under **Settings → Backup and sync** opens the data folder.

Files from older versions open unchanged. Earlier theme names map to the closest current theme, gradient backgrounds become the plain background, and new fields start empty. Backups from versions before 1.1 (in `yedekler\`) are moved to `backups\` on first start.

## Building from source

### On Windows (easiest)

1. Install Rust from https://rustup.rs (`rustup-init.exe`). If the installer asks for the Visual Studio C++ Build Tools, install those too.
2. Open a new PowerShell in the project folder and run:

```powershell
cargo build --release
```

The program is `target\release\Levha.exe`. It runs on its own; nothing else needs to sit next to it.

To try changes quickly:

```powershell
cargo run
```

To run the tests:

```powershell
cargo test
```

### Building the Windows program on Linux

You need MinGW (`x86_64-w64-mingw32-gcc`; on Ubuntu, `sudo apt install gcc-mingw-w64-x86-64`).

```bash
rustup target add x86_64-pc-windows-gnu
```

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

The program is `target/x86_64-pc-windows-gnu/release/Levha.exe`.

### Running on Linux

```bash
cargo run
```

If no window opens on Ubuntu:

```bash
sudo apt install libxkbcommon-x11-0 libgl1-mesa-dri
```

## Checks and releases

Every push and pull request runs `cargo fmt --check`, `cargo clippy -D warnings` and the tests on Linux, then builds `Levha.exe` on Windows ([CI](.github/workflows/ci.yml)). Before sending a change, run the same checks locally:

```bash
cargo fmt --all
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

To publish a version:

1. Raise `version` in `Cargo.toml` and add a section for it to [`CHANGELOG.md`](CHANGELOG.md) and [`CHANGELOG.tr.md`](CHANGELOG.tr.md), with the date.
2. On GitHub, open **Releases → Draft a new release**, create a tag such as `1.3.0` on `main`, and publish. Pushing the tag from the command line (`git tag 1.3.0` then `git push origin 1.3.0`) works too.

The [Release workflow](.github/workflows/release.yml) builds `Levha.exe` on Windows and attaches it to the release, with that version's section from both changelogs as the notes, English first. To add the program to a release that doesn't have it, run the workflow from the **Actions** tab and give it the tag.

## Adding a language

Interface text lives in `src/i18n/`, one file per language. Each fills in the same `Strings` structure, so a missing translation is a compile error rather than a blank button.

1. Copy `src/i18n/en.rs` to a new file such as `src/i18n/nl.rs`, rename the constant, and translate every string. Keep each `{}` placeholder and the key names on the left of `shortcuts`; the tests check both.
2. In `src/i18n/mod.rs`, add the module, a `Lang` variant (at the end of `Lang::ALL`), its name in `native_name`, its constant in `strings` and its locale code in `from_locale`.
3. If dates are written in a different order, add a case to `format_day_in`, `format_month_in` and `format_long_in`. `months_in_date` holds the month as it appears inside a full date, for languages that decline it.
4. For a script Inter doesn't cover, point `src/fonts.rs` at a system font that does.

Right-to-left scripts such as Arabic and Hebrew, and scripts that need complex shaping such as Hindi, aren't supported yet: egui, the interface library, doesn't lay them out correctly.

## Project layout

| File | What it holds |
|---|---|
| `src/app.rs` | The app's state, startup, saving, undo and the frame loop |
| `src/app/board_view.rs` | The board: header and tabs, lists, cards, dragging |
| `src/app/chrome.rs` | The sidebar, the notices and the status bar |
| `src/app/keys.rs` | Keyboard shortcuts and moving the highlighted card |
| `src/app/today_view.rs` | The Today view |
| `src/app/dialog_host.rs` | Showing whichever window is open |
| `src/app/card_menu.rs` | The right-click menu of a card, and what it does |
| `src/card_fields.rs` | Custom fields in the card window |
| `src/app/project_settings.rs` | The project settings window |
| `src/app/quick_add.rs` | The quick-add window (Ctrl+Alt+Space, tray, palette) |
| `src/app/sync_host.rs` | Watching the save file, merging another computer's changes, choosing the sync folder |
| `src/sync.rs` | The three-way merge of two boards and finding sync apps' conflicted copies |
| `src/card_modal.rs` | The card window |
| `src/calendar_view.rs` | The calendar view |
| `src/table_view.rs` | The table view |
| `src/summary_view.rs` | The summary view |
| `src/selection.rs` | Picking several cards and the bar that acts on them |
| `src/welcome.rs` | The first-start language window |
| `src/reminders.rs` | The reminder banner and closing to the tray |
| `src/desktop.rs` | Windows tray icon and system notifications |
| `src/card_sections.rs` | The card window's description, attachments and comments |
| `src/trello.rs` | Reading a Trello board export |
| `src/import_dialog.rs` | The import preview window |
| `src/export.rs` | Exporting the board as JSON and restoring one from a file |
| `src/dialogs.rs` | Text, confirm and empty-board modals |
| `src/window.rs` | The frame shared by Settings and Project settings |
| `src/markdown.rs` | Markdown for descriptions and comments |
| `src/system.rs` | Opening files, folders and web links |
| `src/settings.rs` | The settings window |
| `src/command_palette.rs` | The command palette |
| `src/icons.rs` | Icon names |
| `src/model.rs` | Projects, lists, cards and the operations on them |
| `src/store.rs` | Loading, saving and daily backups |
| `src/history.rs` | Undo and redo |
| `src/filter.rs` | Search and filter |
| `src/theme.rs` | The four themes and label colors |
| `src/i18n/` | Interface text, one file per language |
| `src/fonts.rs` | Typefaces, including system fonts for Chinese, Japanese and Korean |
| `src/widgets.rs` | Small drawing helpers |
| `build.rs` | Embeds the icon and version details into `Levha.exe` |
| `assets/` | Fonts, the icon font and the application icon |

Levha is written in Rust with [egui](https://github.com/emilk/egui).

## Code signing policy

Releases are not signed yet, and there is no certificate at the moment. To be sure a download is the real one, get it only from the [Releases page](https://github.com/kadirkosaner/levha/releases/latest) and compare its [checksum](#getting-started). Every release is built from this repository by the [Release workflow](.github/workflows/release.yml), and only [kadirkosaner](https://github.com/kadirkosaner) publishes one.

### Privacy

Levha has no account, analytics or telemetry. Boards stay in files on your computer, or in the sync folder you choose. This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. Opening **Settings → About** asks GitHub for the number of the latest release, and **Update and restart** downloads it from there; the check can be turned off in Settings. No board data is sent.

## License

Levha is released under the [MIT License](LICENSE).

## Credits

The typeface is [Inter](https://rsms.me/inter/), under the SIL Open Font License (`assets/Inter-LICENSE.txt`). Icons are from [Lucide](https://lucide.dev), under the ISC license (`assets/Lucide-LICENSE.txt`); `assets/Lucide.ttf` holds only the icons Levha uses.
