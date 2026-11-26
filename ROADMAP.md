# Levha roadmap

Source of truth: [github.com/kadirkosaner/levha](https://github.com/kadirkosaner/levha).  
Latest published release: **1.5.0** (26 Kas 2026, Europe/Istanbul). **1.6.0** is on the export/stabilize branch (unreleased).

## Where we are

| Version | Shipped |
| --- | --- |
| 1.0–1.5 | Full desktop board through summary view, advanced search, multi-select (see CHANGELOG) |
| **1.6 (pending merge)** | Export / restore JSON, attachment-aware backups, SHA-256 on release, SmartScreen notes, smoke checklist, `dialogs.rs` split |

## Next after 1.6 is published

### Still useful polish

1. **Run `docs/SMOKE.md` on a real Windows box** against the 1.6 build.
2. **Further `app.rs` splits** — board columns / card chrome into their own modules (dialogs already moved).
3. **Code signing** when a certificate is available (checksum is the interim check).

### 1.7 — Power-user depth

1. **Project / card templates**
2. **Richer bulk + filters** (multi-label AND/OR, has attachment / comment)
3. **Portable mode** (data next to the exe)
4. **Auto-update check** (optional GitHub release notice)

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
