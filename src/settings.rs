//! The settings window: categories on the left, one row per setting on the
//! right, each with a name, a sentence about what it does and its control.

use std::path::PathBuf;

use eframe::egui::{
    self, Button, Color32, CornerRadius, Id, Rect, RichText, ScrollArea, Sense, Stroke, pos2, vec2,
};

use crate::app::LevhaApp;
use crate::i18n::{self, Lang, fill, t};
use crate::icons::{self, icon};
use crate::store;
use crate::theme::{Palette, ThemeId};
use crate::widgets::{
    medium, modal_frame, outline_icon_button, overline, quiet_icon, segmented, semibold,
    setting_row, toggle, top_rounded,
};

const WIDTH: f32 = 880.0;
const HEIGHT: f32 = 580.0;
const NAV: f32 = 200.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    #[default]
    General,
    Appearance,
    Board,
    Hotkeys,
    Data,
    About,
}

impl SettingsSection {
    const ALL: [Self; 6] = [
        Self::General,
        Self::Appearance,
        Self::Board,
        Self::Hotkeys,
        Self::Data,
        Self::About,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::General => t().section_general,
            Self::Appearance => t().appearance,
            Self::Board => t().section_board,
            Self::Hotkeys => t().section_hotkeys,
            Self::Data => t().section_data,
            Self::About => t().section_about,
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::General => icons::SLIDERS,
            Self::Appearance => icons::APPEARANCE,
            Self::Board => icons::COLUMNS,
            Self::Hotkeys => icons::KEYBOARD,
            Self::Data => icons::DATABASE,
            Self::About => icons::INFO,
        }
    }
}

/// What the person asked for in this frame; applied after the window is drawn.
/// Room kept free on the right of the settings content for the scroll bar.
const SCROLL_GUTTER: f32 = 16.0;

#[derive(Default)]
struct Requests {
    theme: Option<ThemeId>,
    language: Option<Lang>,
    backup_now: bool,
    restore: Option<PathBuf>,
    open_folder: bool,
    import: bool,
    export: bool,
    csv: bool,
    restore_file: bool,
    sync_choose: bool,
    sync_stop: bool,
    close: bool,
}

impl LevhaApp {
    /// Returns false once the window should close.
    pub(crate) fn settings_modal(
        &mut self,
        ctx: &egui::Context,
        section: &mut SettingsSection,
    ) -> bool {
        let p = self.palette;
        let mut prefs = self.prefs;
        let mut asked = Requests::default();
        // The chosen sync folder, and whether it is the one in use.
        let sync_choice = store::sync_folder();
        let sync = sync_choice
            .as_deref()
            .map(|folder| (folder, self.syncing()));
        let backups = if *section == SettingsSection::Data {
            store::list_backups(&self.path)
        } else {
            Vec::new()
        };
        let folder = self
            .path
            .parent()
            .map(|path| path.to_path_buf())
            .unwrap_or_default();

        let response = egui::Modal::new(Id::unique("settings"))
            .frame(modal_frame(p, 0))
            .show(ctx, |ui| {
                ui.set_width(WIDTH);
                ui.set_height(HEIGHT);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.horizontal_top(|ui| {
                    // Category list
                    let (nav_rect, _) = ui.allocate_exact_size(vec2(NAV, HEIGHT), Sense::hover());
                    ui.painter().rect_filled(
                        nav_rect,
                        CornerRadius {
                            nw: 12,
                            sw: 12,
                            ne: 0,
                            se: 0,
                        },
                        p.sidebar,
                    );
                    ui.painter().vline(
                        nav_rect.right(),
                        nav_rect.y_range(),
                        Stroke::new(1.0, p.line),
                    );
                    let mut nav = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(nav_rect.shrink2(vec2(10.0, 16.0)))
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    nav.spacing_mut().item_spacing.y = 2.0;
                    nav.horizontal(|ui| {
                        ui.add_space(8.0);
                        overline(ui, t().settings, p);
                    });
                    nav.add_space(8.0);
                    for item in SettingsSection::ALL {
                        if nav_item(&mut nav, item.icon(), item.title(), *section == item, p)
                            .clicked()
                        {
                            *section = item;
                        }
                    }

                    // The chosen category
                    let content_rect = Rect::from_min_max(
                        pos2(nav_rect.right() + 28.0, nav_rect.top() + 20.0),
                        pos2(
                            nav_rect.right() + (WIDTH - NAV) - 28.0,
                            nav_rect.bottom() - 20.0,
                        ),
                    );
                    let mut content = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(content_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    content.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    content.horizontal(|ui| {
                        ui.label(
                            RichText::new(section.title())
                                .font(semibold(18.0))
                                .color(p.ink),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if quiet_icon(ui, icons::CLOSE, p)
                                .on_hover_text(t().close_esc)
                                .clicked()
                            {
                                asked.close = true;
                            }
                        });
                    });
                    content.add_space(6.0);
                    let line_y = content.cursor().top();
                    content.painter().hline(
                        content_rect.x_range(),
                        line_y,
                        Stroke::new(1.0, p.line),
                    );
                    content.add_space(10.0);
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(&mut content, |ui| {
                            // Leave a gutter for the scroll bar, so nothing on
                            // the right edge slides under it.
                            ui.set_width(ui.available_width() - SCROLL_GUTTER);
                            match *section {
                                SettingsSection::General => general(ui, p, &mut prefs, &mut asked),
                                SettingsSection::Appearance => {
                                    appearance(ui, p, &mut prefs, &mut asked)
                                }
                                SettingsSection::Board => board(ui, p, &mut prefs),
                                SettingsSection::Hotkeys => hotkeys(ui, p),
                                SettingsSection::Data => {
                                    data(ui, p, &folder, sync, &backups, &mut asked)
                                }
                                SettingsSection::About => {
                                    about(ui, p, &mut prefs, &mut self.update_check)
                                }
                            }
                        });
                });
            });
        let mut keep = !asked.close && !response.should_close();

        // Theme and language have their own setters; the rest is copied over.
        prefs.theme = self.prefs.theme;
        prefs.language = self.prefs.language;
        if prefs != self.prefs {
            if prefs.zoom != self.prefs.zoom {
                ctx.set_zoom_factor(prefs.zoom_factor());
            }
            if prefs.tray != self.prefs.tray {
                self.desktop.set_tray(ctx, prefs.tray);
            }
            if prefs.notifications != self.prefs.notifications {
                self.desktop.set_notifications(prefs.notifications);
            }
            if !prefs.update_check {
                self.update_check.reset();
            }
            self.prefs = prefs;
            self.touch();
        }
        if let Some(theme) = asked.theme {
            self.set_theme(ctx, theme);
        }
        if let Some(language) = asked.language {
            self.set_language(ctx, language);
        }
        if asked.open_folder {
            open_folder(&folder);
        }
        if asked.import {
            self.start_import(ctx);
        }
        if asked.export {
            self.start_export(ctx);
        }
        if asked.csv {
            self.start_csv_export(ctx);
        }
        if asked.restore_file && self.start_restore_file(ctx) {
            keep = false;
        }
        if asked.sync_choose
            && let Some(folder) = rfd::FileDialog::new().pick_folder()
        {
            self.start_syncing(ctx, &folder);
        }
        if asked.sync_stop {
            self.stop_syncing(ctx);
        }
        if asked.backup_now {
            let text = match store::backup_now(&self.path) {
                Ok(_) => t().backup_made,
                Err(_) => t().backup_failed,
            };
            self.note(ctx, text);
        }
        if let Some(path) = asked.restore {
            match store::read_backup(&path) {
                Some(board) => {
                    self.replace_board(board);
                    let _ = store::restore_attachments(&self.path, &path);
                    self.note(ctx, t().restored_backup);
                    keep = false;
                }
                None => self.note(ctx, t().backup_unreadable),
            }
        }
        keep
    }
}

fn nav_item(
    ui: &mut egui::Ui,
    glyph: &str,
    title: &str,
    selected: bool,
    p: Palette,
) -> egui::Response {
    let color = if selected { p.ink } else { p.text_secondary };
    let text = if selected {
        RichText::new(title).font(medium(13.0)).color(color)
    } else {
        RichText::new(title).size(13.0).color(color)
    };
    let button = Button::new((icon(glyph, 15.0, color), text))
        .fill(if selected {
            p.sidebar_active
        } else {
            Color32::TRANSPARENT
        })
        .stroke(if selected && !p.dark {
            Stroke::new(1.0, p.line)
        } else {
            Stroke::NONE
        })
        .frame_when_inactive(selected)
        .corner_radius(6)
        .min_size(vec2(ui.available_width(), 32.0));
    ui.add(button)
}

fn general(ui: &mut egui::Ui, p: Palette, prefs: &mut store::Prefs, asked: &mut Requests) {
    setting_row(ui, p, t().language, t().language_desc, |ui| {
        let current = i18n::current();
        egui::ComboBox::from_id_salt("settings-language")
            .selected_text(current.native_name())
            .width(170.0)
            .show_ui(ui, |ui| {
                for language in Lang::ALL {
                    if ui
                        .selectable_label(language == current, language.native_name())
                        .clicked()
                    {
                        asked.language = Some(language);
                    }
                }
            });
    });
    setting_row(ui, p, t().start_today, t().start_today_desc, |ui| {
        toggle(ui, &mut prefs.start_on_today, p);
    });
    setting_row(ui, p, t().update_check_title, t().update_check_desc, |ui| {
        toggle(ui, &mut prefs.update_check, p);
    });
    // The tray and system notifications are Windows features for now.
    if cfg!(windows) {
        setting_row(ui, p, t().tray_title, t().tray_desc, |ui| {
            toggle(ui, &mut prefs.tray, p);
        });
        setting_row(
            ui,
            p,
            t().notifications_title,
            t().notifications_desc,
            |ui| {
                toggle(ui, &mut prefs.notifications, p);
            },
        );
    }
}

fn appearance(ui: &mut egui::Ui, p: Palette, prefs: &mut store::Prefs, asked: &mut Requests) {
    ui.label(RichText::new(t().theme).font(medium(13.5)).color(p.ink));
    ui.label(
        RichText::new(t().theme_desc)
            .size(12.0)
            .color(p.text_secondary),
    );
    ui.add_space(6.0);
    let tile = (ui.available_width() - 12.0) / 2.0;
    egui::Grid::new("settings-themes")
        .num_columns(2)
        .spacing(vec2(12.0, 12.0))
        .show(ui, |ui| {
            for (index, theme) in ThemeId::ALL.into_iter().enumerate() {
                if theme_choice(ui, p, theme, theme == prefs.theme, tile).clicked() {
                    asked.theme = Some(theme);
                }
                if index % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    ui.add_space(14.0);
    setting_row(ui, p, t().zoom, t().zoom_desc, |ui| {
        segmented(ui, &t().zoom_options, &mut prefs.zoom, p);
    });
    setting_row(ui, p, t().compact_title, t().compact_desc, |ui| {
        toggle(ui, &mut prefs.compact, p);
    });
    setting_row(ui, p, t().label_names_title, t().label_names_desc, |ui| {
        toggle(ui, &mut prefs.label_names, p);
    });
    setting_row(ui, p, t().status_bar_title, t().status_bar_desc, |ui| {
        toggle(ui, &mut prefs.status_bar, p);
    });
}

fn board(ui: &mut egui::Ui, p: Palette, prefs: &mut store::Prefs) {
    setting_row(ui, p, t().list_width_title, t().list_width_desc, |ui| {
        segmented(ui, &t().list_width_options, &mut prefs.list_width, p);
    });
}

fn hotkeys(ui: &mut egui::Ui, p: Palette) {
    let width = ui.available_width();
    for (keys, what) in t().shortcuts {
        // One line per shortcut: the action on the left, its keys on the right,
        // both centered in a fixed-height row.
        ui.allocate_ui_with_layout(
            vec2(width, 40.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_height(40.0);
                ui.label(RichText::new(what).font(medium(13.5)).color(p.ink));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // Right to left, so the last key comes first.
                    for key in keys.split(" + ").collect::<Vec<_>>().into_iter().rev() {
                        key_cap(ui, key, p);
                    }
                });
            },
        );
        let y = ui.cursor().top();
        ui.painter().hline(
            ui.max_rect().left()..=ui.max_rect().left() + width,
            y,
            Stroke::new(1.0, p.line),
        );
    }
    ui.add_space(10.0);
    ui.label(
        RichText::new(t().shortcuts_note)
            .size(12.0)
            .color(p.text_tertiary),
    );
}

/// A key as printed on the keyboard. Drawn at a fixed size, so it never
/// stretches to the height of its row.
fn key_cap(ui: &mut egui::Ui, key: &str, p: Palette) {
    let galley = ui
        .painter()
        .layout_no_wrap(key.to_owned(), medium(12.0), p.ink);
    let size = vec2((galley.size().x + 14.0).max(24.0), 24.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 5, p.chip);
    ui.painter()
        .rect_stroke(rect, 5, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    // A slightly heavier bottom edge, like a key.
    ui.painter().hline(
        rect.x_range().shrink(3.0),
        rect.bottom() - 0.5,
        Stroke::new(1.5, p.line_strong),
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, p.ink);
}

fn data(
    ui: &mut egui::Ui,
    p: Palette,
    folder: &std::path::Path,
    sync: Option<(&std::path::Path, bool)>,
    backups: &[PathBuf],
    asked: &mut Requests,
) {
    setting_row(ui, p, t().data_folder, t().data_folder_desc, |ui| {
        if outline_icon_button(ui, icons::FOLDER_OPEN, t().open_folder, p).clicked() {
            asked.open_folder = true;
        }
    });
    ui.label(
        RichText::new(folder.display().to_string())
            .size(12.0)
            .color(p.text_tertiary),
    );
    ui.add_space(14.0);
    // The buttons go on their own row: two of them beside this longer
    // description would run into it.
    setting_row(ui, p, t().sync_title, t().sync_desc, |_| {});
    let status = match sync {
        Some((folder, true)) => fill(t().sync_on, &[&folder.display()]),
        Some((folder, false)) => fill(t().sync_missing, &[&folder.display()]),
        None => t().sync_off.to_owned(),
    };
    ui.label(RichText::new(status).size(12.0).color(p.text_tertiary));
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let choose = if sync.is_some() {
            t().sync_change
        } else {
            t().sync_choose
        };
        if outline_icon_button(ui, icons::FOLDER_OPEN, choose, p).clicked() {
            asked.sync_choose = true;
        }
        if sync.is_some() && outline_icon_button(ui, icons::CLOSE, t().sync_stop, p).clicked() {
            asked.sync_stop = true;
        }
    });
    ui.add_space(14.0);
    setting_row(ui, p, t().import_title, t().import_desc, |ui| {
        if outline_icon_button(ui, icons::DOWNLOAD, t().import_trello, p).clicked() {
            asked.import = true;
        }
    });
    setting_row(ui, p, t().export_title, t().export_desc, |ui| {
        if outline_icon_button(ui, icons::FILE, t().export_button, p).clicked() {
            asked.export = true;
        }
    });
    setting_row(ui, p, t().csv_title, t().csv_desc, |ui| {
        if outline_icon_button(ui, icons::TABLE, t().csv_button, p).clicked() {
            asked.csv = true;
        }
    });
    setting_row(ui, p, t().restore_file, t().restore_file_desc, |ui| {
        if outline_icon_button(ui, icons::RESTORE, t().restore_file, p).clicked() {
            asked.restore_file = true;
        }
    });
    setting_row(
        ui,
        p,
        t().backups_title,
        &fill(t().backups_desc, &[&store::BACKUPS_KEPT]),
        |ui| {
            if outline_icon_button(ui, icons::DOWNLOAD, t().backup_now, p).clicked() {
                asked.backup_now = true;
            }
        },
    );
    if backups.is_empty() {
        ui.label(
            RichText::new(t().no_backups)
                .size(12.5)
                .color(p.text_secondary),
        );
        return;
    }
    for path in backups {
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .trim_start_matches("levha-")
            .to_owned();
        ui.horizontal(|ui| {
            ui.set_min_height(30.0);
            ui.label(icon(icons::HISTORY, 14.0, p.text_tertiary));
            ui.add_space(6.0);
            ui.label(RichText::new(name).size(13.0).color(p.ink));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if outline_icon_button(ui, icons::RESTORE, t().restore_backup, p).clicked() {
                    asked.restore = Some(path.clone());
                }
            });
        });
    }
}

fn about(
    ui: &mut egui::Ui,
    p: Palette,
    prefs: &mut store::Prefs,
    update: &mut crate::update::UpdateCheck,
) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(11), p.ink);
        for (x, h, alpha) in [(10.0, 28.0, 1.0), (21.0, 20.0, 0.7), (32.0, 12.0, 0.45)] {
            let bar = Rect::from_min_size(
                pos2(rect.left() + x, rect.bottom() - 10.0 - h),
                vec2(6.0, h),
            );
            painter.rect_filled(bar, 2.0, p.board.gamma_multiply(alpha));
        }
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.label(RichText::new("Levha").font(semibold(20.0)).color(p.ink));
            ui.label(
                RichText::new(fill(t().version, &[&env!("CARGO_PKG_VERSION")]))
                    .size(12.5)
                    .color(p.text_secondary),
            );
        });
    });
    ui.add_space(14.0);
    ui.label(RichText::new(t().about_body).size(13.5).color(p.ink));
    ui.add_space(6.0);
    ui.label(
        RichText::new(t().credits)
            .size(12.0)
            .color(p.text_secondary),
    );
    ui.add_space(16.0);
    if store::is_portable() {
        ui.label(
            RichText::new(t().portable_mode)
                .font(semibold(13.0))
                .color(p.ink),
        );
        ui.label(
            RichText::new(t().portable_desc)
                .size(12.5)
                .color(p.text_secondary),
        );
        ui.add_space(12.0);
    } else {
        ui.label(
            RichText::new(t().portable_desc)
                .size(12.5)
                .color(p.text_secondary),
        );
        ui.add_space(12.0);
    }
    if prefs.update_check {
        update.poll();
        if matches!(update.status(), crate::update::UpdateStatus::Idle) {
            update.start();
        }
        match update.status().clone() {
            crate::update::UpdateStatus::Available(tag) => {
                ui.label(
                    RichText::new(fill(t().update_available, &[&tag]))
                        .size(13.0)
                        .color(p.ink),
                );
                ui.horizontal(|ui| {
                    if update.can_install() && ui.button(t().update_install).clicked() {
                        update.install();
                    }
                    if ui.button(t().open_release_page).clicked() {
                        crate::system::open_url(
                            "https://github.com/kadirkosaner/levha/releases/latest",
                        );
                    }
                });
            }
            crate::update::UpdateStatus::Installing(_) | crate::update::UpdateStatus::Installed => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(t().update_installing).size(13.0).color(p.ink));
                });
            }
            crate::update::UpdateStatus::InstallFailed(_) => {
                ui.label(
                    RichText::new(t().update_install_failed)
                        .size(13.0)
                        .color(p.danger),
                );
                if ui.button(t().open_release_page).clicked() {
                    crate::system::open_url(
                        "https://github.com/kadirkosaner/levha/releases/latest",
                    );
                }
            }
            other => {
                let text = match other {
                    crate::update::UpdateStatus::UpToDate => t().update_up_to_date,
                    crate::update::UpdateStatus::Failed => t().update_failed,
                    _ => t().check_for_updates,
                };
                ui.label(RichText::new(text).size(13.0).color(p.text_secondary));
            }
        }
        if ui.button(t().check_for_updates).clicked() {
            update.reset();
            update.start();
        }
        ui.ctx().request_repaint();
    }
}

/// A theme tile: a tiny board drawn in the theme's own colors, then its name.
fn theme_choice(
    ui: &mut egui::Ui,
    active: Palette,
    theme: ThemeId,
    selected: bool,
    width: f32,
) -> egui::Response {
    let sample = theme.palette();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 128.0), Sense::click());
    let painter = ui.painter().clone();
    let stroke = if selected {
        Stroke::new(1.5, active.ink)
    } else if response.hovered() {
        Stroke::new(1.0, active.line_strong)
    } else {
        Stroke::new(1.0, active.line)
    };

    let preview = Rect::from_min_size(rect.min, vec2(width, 80.0));
    painter.rect_filled(preview, top_rounded(10), sample.board);
    let side = Rect::from_min_size(preview.min, vec2(52.0, 80.0));
    painter.rect_filled(
        side,
        CornerRadius {
            nw: 10,
            ne: 0,
            sw: 0,
            se: 0,
        },
        sample.sidebar,
    );
    painter.vline(side.right(), side.y_range(), Stroke::new(1.0, sample.line));
    for (row, bar) in [(0.0, 28.0), (12.0, 22.0), (24.0, 30.0)] {
        painter.rect_filled(
            Rect::from_min_size(side.min + vec2(10.0, 16.0 + row), vec2(bar, 5.0)),
            2.0,
            sample.text_tertiary,
        );
    }
    let columns = ((width - 70.0) / 56.0).floor().clamp(1.0, 4.0) as usize;
    for column in 0..columns {
        let list = Rect::from_min_size(
            preview.min + vec2(64.0 + column as f32 * 56.0, 12.0),
            vec2(48.0, 56.0),
        );
        painter.rect_filled(list, 5.0, sample.column);
        for card in 0..(3 - column.min(2)) {
            let card_rect = Rect::from_min_size(
                list.min + vec2(4.0, 4.0 + card as f32 * 16.0),
                vec2(40.0, 13.0),
            );
            painter.rect_filled(card_rect, 3.0, sample.card);
            painter.rect_filled(
                Rect::from_min_size(card_rect.min + vec2(4.0, 4.0), vec2(22.0, 3.0)),
                1.0,
                sample.ink.gamma_multiply(0.7),
            );
        }
    }
    let footer = Rect::from_min_max(pos2(rect.left(), preview.bottom()), rect.max);
    painter.rect_filled(
        footer,
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: 10,
            se: 10,
        },
        active.raised,
    );
    painter.hline(
        preview.x_range(),
        preview.bottom(),
        Stroke::new(1.0, active.line),
    );
    painter.rect_stroke(rect, 10.0, stroke, egui::StrokeKind::Inside);
    painter.text(
        pos2(rect.left() + 12.0, footer.top() + 9.0),
        egui::Align2::LEFT_TOP,
        theme.label(),
        semibold(13.0),
        active.ink,
    );
    painter.text(
        pos2(rect.left() + 12.0, footer.top() + 27.0),
        egui::Align2::LEFT_TOP,
        theme.blurb(),
        egui::FontId::proportional(11.0),
        active.text_secondary,
    );
    if selected {
        let tick = pos2(rect.right() - 20.0, footer.center().y);
        painter.circle_filled(tick, 9.0, active.accent);
        painter.text(
            tick,
            egui::Align2::CENTER_CENTER,
            icons::CHECK,
            icons::font(11.0),
            active.on_accent,
        );
    }
    response
}

pub(crate) fn open_folder(path: &std::path::Path) {
    crate::system::open_folder(path);
}
