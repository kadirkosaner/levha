# Levha roadmap

Source of truth: [github.com/kadirkosaner/levha](https://github.com/kadirkosaner/levha).  
Latest published release: **3.0.0** (30 Dec 2026, Europe/Istanbul). Next: **3.1.0**.

## Where we are

| Version | Shipped |
| --- | --- |
| 1.0–1.5 | Full desktop board through summary view, advanced search, multi-select (see CHANGELOG) |
| **1.6** | Export / restore JSON, attachment-aware backups, SHA-256 on release, SmartScreen notes, smoke checklist, `dialogs.rs` split |
| **1.7** | Project templates, has-attachment/comment filters, multi-label AND, portable mode, optional GitHub update check |
| **1.8** | Card templates; template sidebar UI in `templates.rs` |
| **1.9** | egui 0.38, review fixes (data safety, single instance), 6× faster big boards, `app.rs` split, drag edge-scroll |
| **2.0** | Due time and start date, sync folder (OneDrive/Dropbox/Google Drive) with three-way merge, one-click update on Windows |
| **2.1** | Quick add (Ctrl+Alt+Space), custom fields, CSV export, archive search, project settings, click-without-lift drag fix |
| **2.2** | One sidebar, simpler card window and settings, 36 languages, full code check (2.2.4) |
| **3.0** | Timeline, linked cards, rules, time tracking, My day, quick lists, smart titles, editable table, print / PDF |
| **3.1** | Paste screenshots, week view, small window, focus time, .ics export, system clipboard fix |

## Next after 3.1

### Still useful polish

1. **Run `docs/SMOKE.md` on a real Windows box** against the latest build, plus sync between two computers and the first one-click update.
2. **Further `app.rs` splits** — board columns / card chrome into their own modules.
3. **Code signing** when a certificate is available (checksum is the interim check).

### Later / only if needed

- Code signing through SignPath's open-source programme, now that the repository is public
- First-class Linux or macOS packaging
- Extra import sources beyond Trello

## Explicitly out of scope (for now)

- Cloud sync, accounts, multi-user boards
- Browser or mobile clients
- RTL and complex shaping (egui limit; noted in README)

## Working rule

Prefer one published release over another unreleased pile of features.
