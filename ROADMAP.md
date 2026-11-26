# Levha roadmap

Source of truth: [github.com/kadirkosaner/levha](https://github.com/kadirkosaner/levha).  
Current code: **1.5.0 (unreleased)** on `main`. Latest published release: **1.4.0** (24 Kas 2026, Europe/Istanbul).

## Where we are

In about a day the product went from a thin local board to a full Trello-style desktop app:

| Version | Shipped |
| --- | --- |
| 1.0 | Lists, cards, labels, due dates, checklists, search, Today, archive, undo, themes, backups |
| 1.1–1.2 | Ribbon, command palette, settings, MIT, CI/releases, 12 languages, CJK system fonts |
| 1.3 | Markdown, attachments, comments, history, calendar, reminders, repeats, Windows tray |
| 1.4 | Trello JSON import |
| **1.5 (main)** | Table + summary views, advanced search, saved searches, multi-select, welcome language |

Open GitHub issues: none. All 13 PRs are merged.

## Immediate next step

**Publish 1.5.0.** Code and CHANGELOG section are already on `main`. Tag `1.5.0`, let the Release workflow attach `Levha.exe`, and stop stacking features until that build is out.

## Suggested sequence after 1.5

### 1.6 — Stabilize after the sprint

The feature surface grew very fast; harden what exists before adding more.

1. **Smoke + regression pass** on Windows: tray, reminders, Trello import, multi-select, table/summary, large boards.
2. **Attachment-aware backups** — daily backups currently copy `levha.json` only; restore without attachments is incomplete.
3. **Export** — Levha → JSON (and optionally CSV) so data can leave the app the same way Trello import brings it in.
4. **`app.rs` split** — ~113 KB still owns too much window chrome; keep peeling panels into modules (same pattern as `table_view`, `summary_view`, `selection`).
5. **Signed / clearer install story** — SmartScreen friction for unsigned `.exe`; document “Other info → Run anyway”, consider an installer or zip + checksum on the release.

### 1.7 — Power-user depth

1. **Project / card templates** — start from a saved layout instead of only the three default lists.
2. **Richer bulk + filters** — multi-label AND/OR, “has attachment / has comment” filters on top of the 1.5 search language.
3. **Portable mode** — data next to the exe (USB / no AppData).
4. **Auto-update check** — optional “new version on GitHub” notice (no forced cloud account).

### Later / only if needed

- First-class Linux or macOS packaging (dev `cargo run` already works on Linux).
- Extra import sources beyond Trello.
- Print / PDF of a board or table.

## Explicitly out of scope (for now)

- Cloud sync, accounts, multi-user boards
- Browser or mobile clients
- RTL (Arabic/Hebrew) and complex shaping (e.g. Hindi) — blocked by egui layout; already noted in the README

## Working rule

Prefer one published release over another unreleased pile of features. After 1.5.0 is tagged, take 1.6 as a stability release unless a clear user pain forces a feature ahead of it.
