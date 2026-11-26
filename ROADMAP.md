# Levha roadmap

Source of truth: [github.com/kadirkosaner/levha](https://github.com/kadirkosaner/levha).  
Latest published release: **1.8.0** (26 Kas 2026, Europe/Istanbul).

## Where we are

| Version | Shipped |
| --- | --- |
| 1.0–1.5 | Full desktop board through summary view, advanced search, multi-select (see CHANGELOG) |
| **1.6** | Export / restore JSON, attachment-aware backups, SHA-256 on release, SmartScreen notes, smoke checklist, `dialogs.rs` split |
| **1.7** | Project templates, has-attachment/comment filters, multi-label AND, portable mode, optional GitHub update check |
| **1.8** | Card templates; template sidebar UI in `templates.rs` |

## Next after 1.8

### Still useful polish

1. **Run `docs/SMOKE.md` on a real Windows box** against the latest build (includes card templates).
2. **Further `app.rs` splits** — board columns / card chrome into their own modules.
3. **Code signing** when a certificate is available (checksum is the interim check).

### Later / only if needed

- First-class Linux or macOS packaging
- CSV export
- Extra import sources beyond Trello
- Print / PDF

## Explicitly out of scope (for now)

- Cloud sync, accounts, multi-user boards
- Browser or mobile clients
- RTL and complex shaping (egui limit; noted in README)

## Working rule

Prefer one published release over another unreleased pile of features.
