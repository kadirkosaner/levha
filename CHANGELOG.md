# Changelog

All notable changes to Levha are listed here. Versions follow [Semantic Versioning](https://semver.org).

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

[1.2.0]: https://github.com/kadirkosaner/levha/releases/tag/1.2.0
