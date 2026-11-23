use std::sync::Arc;

use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Id, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Vec2, vec2,
};

use crate::model::{Board, MAX_COLUMNS, format_date};
use crate::store::{self, now_unix};
use crate::theme::{Palette, ThemeId};

#[derive(Clone, Copy)]
struct CardDrag {
    card_id: u64,
}

struct Composer {
    column_id: u64,
    title: String,
    note: String,
    show_note: bool,
}

enum Dialog {
    None,
    NewProject {
        name: String,
    },
    RenameProject {
        id: u64,
        name: String,
    },
    NewColumn {
        index: usize,
        name: String,
    },
    RenameColumn {
        id: u64,
        name: String,
    },
    EditCard {
        id: u64,
        title: String,
        note: String,
    },
    DeleteProject {
        id: u64,
    },
    DeleteColumn {
        id: u64,
    },
    Settings,
}

pub struct LevhaApp {
    board: Board,
    path: std::path::PathBuf,
    theme: ThemeId,
    palette: Palette,
    dirty: bool,
    dialog: Dialog,
    composer: Option<Composer>,
    notice: Option<(String, f64)>,
}

impl LevhaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let path = store::data_path().join("levha.json");
        let loaded = store::load(&path);
        let palette = loaded.theme.palette();
        palette.apply(&cc.egui_ctx);
        let notice = loaded.backup.map(|backup| {
            (
                format!(
                    "Kayıt dosyası okunamadı. Eski dosya şuraya taşındı: {}",
                    backup.display()
                ),
                60.0,
            )
        });
        Self {
            board: loaded.board,
            path,
            theme: loaded.theme,
            palette,
            dirty: !loaded.from_disk,
            dialog: Dialog::None,
            composer: None,
            notice,
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, theme: ThemeId) {
        if self.theme == theme {
            return;
        }
        self.theme = theme;
        self.palette = theme.palette();
        self.palette.apply(ctx);
        self.touch();
    }

    fn touch(&mut self) {
        self.dirty = true;
    }

    fn note(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.notice = Some((text.into(), ctx.input(|input| input.time) + 4.0));
    }
}

impl eframe::App for LevhaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some((_, until)) = self.notice {
            if ctx.input(|input| input.time) > until {
                self.notice = None;
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            if matches!(self.dialog, Dialog::None) {
                self.composer = None;
            } else {
                self.dialog = Dialog::None;
            }
        }

        self.side_panel(ui);
        self.board_panel(ui);
        self.show_dialog(&ctx);

        if self.dirty {
            if store::save(&self.path, &self.board, self.theme).is_err() {
                self.note(&ctx, "Tahta kaydedilemedi.");
            }
            self.dirty = false;
        }
    }
}

impl LevhaApp {
    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        egui::Panel::left("projects")
            .exact_size(268.0)
            .resizable(false)
            .frame(Frame::new().fill(p.sidebar).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(p.sidebar_text);
                let enabled = matches!(self.dialog, Dialog::None);
                ui.add_enabled_ui(enabled, |ui| self.side_panel_contents(ui));
            });
    }

    fn side_panel_contents(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        brand(ui, p);
        ui.add_space(16.0);
        if clay_button(ui, "Yeni proje", p.accent).clicked() {
            self.dialog = Dialog::NewProject {
                name: String::new(),
            };
        }
        ui.add_space(18.0);
        ui.label(
            RichText::new("PROJELER")
                .size(11.0)
                .color(p.sidebar_text.gamma_multiply(0.62)),
        );
        ui.add_space(6.0);
        let projects: Vec<(u64, String, usize, bool)> = self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
            .map(|project| {
                (
                    project.id,
                    project.name.clone(),
                    Board::card_count(project),
                    self.board.active_project_id == Some(project.id),
                )
            })
            .collect();
        let footer = 132.0;
        let list_height = (ui.available_height() - footer).max(48.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), list_height),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_min_height(list_height);
                ScrollArea::vertical().show(ui, |ui| {
                    if projects.is_empty() {
                        ui.label(
                            RichText::new("Henüz proje yok.")
                                .color(p.sidebar_text.gamma_multiply(0.75)),
                        );
                    }
                    for (id, name, count, active) in projects {
                        let row = Frame::new()
                            .fill(if active {
                                p.sidebar_active
                            } else {
                                Color32::TRANSPARENT
                            })
                            .corner_radius(8)
                            .inner_margin(Margin::symmetric(8, 4));
                        row.show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.set_width(ui.available_width());
                                let name_width = (ui.available_width() - 44.0).max(40.0);
                                let button =
                                    Button::new(RichText::new(name.clone()).color(p.sidebar_text))
                                        .right_text(
                                            RichText::new(count.to_string())
                                                .size(12.0)
                                                .color(p.sidebar_text.gamma_multiply(0.55)),
                                        )
                                        .truncate()
                                        .frame(false)
                                        .min_size(vec2(name_width, 28.0));
                                let response = ui
                                    .allocate_ui(vec2(name_width, 28.0), |ui| {
                                        ui.set_max_width(name_width);
                                        ui.add(button)
                                    })
                                    .inner;
                                if response.clicked() {
                                    self.board.active_project_id = Some(id);
                                    self.composer = None;
                                }
                                response.on_hover_text(&name);
                                overflow_menu(ui, p.sidebar_text, p.ink, |ui| {
                                    if ui.button("Yeniden adlandır").clicked() {
                                        self.dialog = Dialog::RenameProject {
                                            id,
                                            name: name.clone(),
                                        };
                                        ui.close();
                                    }
                                    if ui.button("Projeyi sil").clicked() {
                                        self.dialog = Dialog::DeleteProject { id };
                                        ui.close();
                                    }
                                });
                            });
                        });
                    }
                });
            },
        );
        ui.label(
            RichText::new("Kartlar bu bilgisayarda kalır.")
                .size(12.0)
                .color(p.sidebar_text.gamma_multiply(0.62)),
        );
        ui.add_space(8.0);
        let settings = Button::new(RichText::new("Ayarlar").color(p.sidebar_text))
            .fill(p.sidebar_active)
            .stroke(Stroke::new(1.0, Color32::from_white_alpha(48)))
            .min_size(vec2(ui.available_width(), 34.0))
            .corner_radius(8);
        if ui.add(settings).clicked() {
            self.dialog = Dialog::Settings;
        }
    }

    fn board_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.paper).inner_margin(Margin::same(18)))
            .show(ui, |ui| {
                let enabled = matches!(self.dialog, Dialog::None);
                ui.add_enabled_ui(enabled, |ui| {
                    let Some(project_id) = self.board.active_project_id else {
                        empty_state(ui, &mut self.dialog, p);
                        return;
                    };
                    if self.board.projects.get(&project_id).is_none() {
                        empty_state(ui, &mut self.dialog, p);
                        return;
                    }
                    self.project_header(ui, project_id);
                    if let Some((text, _)) = &self.notice {
                        ui.label(RichText::new(text).color(p.accent));
                    }
                    self.columns(ui, project_id);
                });
            });
    }

    fn project_header(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let name = project.name.clone();
        let columns = project.column_order.len();
        let cards = Board::card_count(project);
        let sample = project.sample;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("PROJE").size(11.0).color(p.muted));
                if ui
                    .add(
                        Button::new(
                            RichText::new(&name)
                                .font(FontId::new(32.0, FontFamily::Name("semibold".into())))
                                .color(p.ink),
                        )
                        .frame(false),
                    )
                    .on_hover_text("Adı değiştir")
                    .clicked()
                {
                    self.dialog = Dialog::RenameProject {
                        id: project_id,
                        name: name.clone(),
                    };
                }
                ui.label(RichText::new(format!("{columns} sütun · {cards} kart")).color(p.muted));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if quiet_button(ui, "Projeyi sil", p.muted).clicked() {
                    self.dialog = Dialog::DeleteProject { id: project_id };
                }
            });
        });
        if sample {
            ui.add_space(8.0);
            Frame::new()
                .fill(p.banner)
                .corner_radius(10)
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    let dismiss = egui::Sides::new().height(40.0).show(
                        ui,
                        |ui| {
                            ui.label(
                                RichText::new("Örnek tahta. Kartı tutup başka sütuna bırak. Sütunların arasındaki artı, araya yeni bir sütun ekler.")
                                    .color(p.ink),
                            );
                        },
                        |ui| {
                            ui.add(
                                Button::new(RichText::new("Anladım").color(Color32::WHITE))
                                    .fill(p.accent)
                                    .corner_radius(8)
                                    .min_size(vec2(88.0, 30.0)),
                            )
                            .clicked()
                        },
                    );
                    if dismiss.1 && self.board.dismiss_sample(project_id) {
                        self.touch();
                    }
                });
        }
        ui.add_space(12.0);
    }

    fn columns(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let project = &self.board.projects[&project_id];
        let order = project.column_order.clone();
        let views: Vec<ColumnView> = order
            .iter()
            .enumerate()
            .filter_map(|(index, column_id)| {
                let column = project.columns.get(column_id)?;
                let cards = column
                    .card_ids
                    .iter()
                    .filter_map(|card_id| project.cards.get(card_id))
                    .map(|card| CardView {
                        id: card.id,
                        title: card.title.clone(),
                        note: card.note.clone(),
                        created_at: card.created_at,
                    })
                    .collect();
                Some(ColumnView {
                    id: column.id,
                    title: column.title.clone(),
                    index,
                    cards,
                    can_move_left: index > 0,
                    can_move_right: index + 1 < order.len(),
                    can_delete: order.len() > 1,
                })
            })
            .collect();

        let mut moves = Vec::new();
        let mut insert_at = None;
        let mut rename_column = None;
        let mut delete_column = None;
        let mut shift = None;
        let height = ui.available_height().max(360.0);

        ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (gap, column) in views.iter().enumerate() {
                        if gap_button(ui, self.palette).clicked() {
                            insert_at = Some(gap);
                        }
                        self.column_ui(
                            ui,
                            column,
                            height,
                            &mut moves,
                            &mut rename_column,
                            &mut delete_column,
                            &mut shift,
                        );
                    }
                    if gap_button(ui, self.palette).clicked() {
                        insert_at = Some(views.len());
                    }
                });
            });

        if let Some(index) = insert_at {
            if order.len() >= MAX_COLUMNS {
                self.note(ui.ctx(), "Bir projede en fazla 16 sütun olabilir.");
            } else {
                self.dialog = Dialog::NewColumn {
                    index,
                    name: String::new(),
                };
            }
        }
        if let Some((id, name)) = rename_column {
            self.dialog = Dialog::RenameColumn { id, name };
        }
        if let Some(id) = delete_column {
            self.dialog = Dialog::DeleteColumn { id };
        }
        if let Some((id, direction)) = shift {
            if self.board.shift_column(project_id, id, direction) {
                self.touch();
            }
        }
        for (card_id, to_column, before) in moves {
            if self.board.relocate(project_id, card_id, to_column, before) {
                self.touch();
            }
        }
    }

    fn column_ui(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        height: f32,
        moves: &mut Vec<(u64, u64, Option<u64>)>,
        rename_column: &mut Option<(u64, String)>,
        delete_column: &mut Option<u64>,
        shift: &mut Option<(u64, i32)>,
    ) {
        let p = self.palette;
        let frame = Frame::new()
            .fill(p.column)
            .corner_radius(14)
            .inner_margin(Margin::same(10));
        ui.allocate_ui_with_layout(vec2(268.0, height), Layout::top_down(Align::Min), |ui| {
            frame.show(ui, |ui| {
                ui.set_width(248.0);
                ui.horizontal(|ui| {
                    ui.set_width(248.0);
                    let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(
                        dot.center(),
                        4.0,
                        p.tones[column.index % p.tones.len()],
                    );
                    ui.label(RichText::new(&column.title).strong().color(p.ink));
                    count_chip(ui, column.cards.len(), p);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        overflow_menu(ui, p.muted, p.ink, |ui| {
                            if ui.button("Yeniden adlandır").clicked() {
                                *rename_column = Some((column.id, column.title.clone()));
                                ui.close();
                            }
                            if ui
                                .add_enabled(column.can_move_left, Button::new("Sola taşı"))
                                .clicked()
                            {
                                *shift = Some((column.id, -1));
                                ui.close();
                            }
                            if ui
                                .add_enabled(column.can_move_right, Button::new("Sağa taşı"))
                                .clicked()
                            {
                                *shift = Some((column.id, 1));
                                ui.close();
                            }
                            ui.separator();
                            if ui
                                .add_enabled(column.can_delete, Button::new("Sütunu sil"))
                                .clicked()
                            {
                                *delete_column = Some(column.id);
                                ui.close();
                            }
                        });
                    });
                });
                ui.add_space(6.0);
                let list_height = (ui.available_height() - 36.0).max(80.0);
                let card_frame = Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.line))
                    .corner_radius(12)
                    .inner_margin(Margin::symmetric(12, 10));
                let (_inner, dropped) =
                    ui.dnd_drop_zone::<CardDrag, _>(Frame::new().fill(p.column), |ui| {
                        ui.set_min_height(list_height);
                        ScrollArea::vertical()
                            .id_salt(("cards", column.id))
                            .max_height(list_height)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                for card in &column.cards {
                                    let (_card_inner, on_card) =
                                        ui.dnd_drop_zone::<CardDrag, _>(card_frame, |ui| {
                                            let response = ui
                                                .dnd_drag_source(
                                                    Id::unique(("card", card.id)),
                                                    CardDrag { card_id: card.id },
                                                    |ui| {
                                                        ui.set_min_width(216.0);
                                                        ui.label(
                                                            RichText::new(&card.title)
                                                                .color(p.ink)
                                                                .strong(),
                                                        );
                                                        if !card.note.is_empty() {
                                                            ui.label(
                                                                RichText::new(note_preview(
                                                                    &card.note,
                                                                ))
                                                                .size(12.0)
                                                                .color(p.muted),
                                                            );
                                                        }
                                                        ui.label(
                                                            RichText::new(format_date(
                                                                card.created_at,
                                                            ))
                                                            .size(11.0)
                                                            .color(p.muted.gamma_multiply(0.9)),
                                                        );
                                                    },
                                                )
                                                .response;
                                            if response.clicked() && !response.dragged() {
                                                self.dialog = Dialog::EditCard {
                                                    id: card.id,
                                                    title: card.title.clone(),
                                                    note: card.note.clone(),
                                                };
                                            }
                                        });
                                    if let Some(payload) = on_card {
                                        moves.push((payload.card_id, column.id, Some(card.id)));
                                    }
                                }
                                if column.cards.is_empty() {
                                    ui.add_space(28.0);
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            RichText::new("Bu sütun boş").size(12.0).color(p.muted),
                                        );
                                    });
                                }
                            });
                    });
                if let Some(payload) = dropped {
                    moves.push((payload.card_id, column.id, None));
                }
                ui.add_space(8.0);
                self.composer_ui(ui, column.id);
            });
        });
    }

    fn composer_ui(&mut self, ui: &mut egui::Ui, column_id: u64) {
        let open = self
            .composer
            .as_ref()
            .is_some_and(|composer| composer.column_id == column_id);
        if !open {
            let add = Button::new(RichText::new("+  Kart ekle").color(self.palette.ink))
                .fill(self.palette.card)
                .stroke(Stroke::new(1.0, self.palette.line))
                .min_size(vec2(ui.available_width(), 32.0))
                .corner_radius(8);
            if ui.add(add).clicked() {
                self.composer = Some(Composer {
                    column_id,
                    title: String::new(),
                    note: String::new(),
                    show_note: false,
                });
            }
            return;
        }
        let mut submit = false;
        let mut cancel = false;
        if let Some(composer) = &mut self.composer {
            ui.label(
                RichText::new("Yeni kart")
                    .size(12.0)
                    .color(self.palette.muted),
            );
            let edit = TextEdit::singleline(&mut composer.title)
                .hint_text("Ne yapılacak?")
                .desired_width(f32::INFINITY);
            let response = ui.add(edit);
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                submit = true;
            }
            if composer.show_note {
                ui.add(
                    TextEdit::multiline(&mut composer.note)
                        .hint_text("Kısa bir not")
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
            } else if ui.small_button("Not ekle").clicked() {
                composer.show_note = true;
            }
            ui.horizontal(|ui| {
                submit |= ui.button("Ekle").clicked();
                cancel = ui.button("Vazgeç").clicked();
            });
        }
        if cancel {
            self.composer = None;
        } else if submit {
            let title = self
                .composer
                .as_ref()
                .map(|composer| composer.title.clone())
                .unwrap_or_default();
            let note = self
                .composer
                .as_ref()
                .map(|composer| composer.note.clone())
                .unwrap_or_default();
            let project_id = self.board.active_project_id;
            if let Some(project_id) = project_id {
                if self
                    .board
                    .add_card(project_id, column_id, &title, &note, now_unix())
                    .is_some()
                {
                    self.touch();
                    if let Some(composer) = &mut self.composer {
                        composer.title.clear();
                        composer.note.clear();
                    }
                }
            }
        }
    }

    fn show_dialog(&mut self, ctx: &egui::Context) {
        let delete_project_name = match &self.dialog {
            Dialog::DeleteProject { id } => self
                .board
                .projects
                .get(id)
                .map(|project| project.name.clone())
                .unwrap_or_default(),
            _ => String::new(),
        };
        let delete_column_info = match &self.dialog {
            Dialog::DeleteColumn { id } => self.board.active().and_then(|project| {
                project
                    .columns
                    .get(id)
                    .map(|column| (column.title.clone(), column.card_ids.len()))
            }),
            _ => None,
        };
        let palette = self.palette;
        let mut close = false;
        let mut action = DialogAction::None;
        let settings_open = matches!(self.dialog, Dialog::Settings);
        if settings_open {
            self.settings_window(ctx, &mut close);
        } else {
            match &mut self.dialog {
                Dialog::None | Dialog::Settings => {}
                Dialog::NewProject { name } => {
                    text_window(
                        ctx,
                        "Yeni proje",
                        "Üç sütunla başlar: Yapılacak, Sürüyor, Bitti.",
                        "Proje adı",
                        "Örneğin mutfak, okul, sprint",
                        name,
                        "Oluştur",
                        &mut close,
                        &mut action,
                        DialogAction::AddProject,
                        palette.muted,
                    );
                }
                Dialog::RenameProject { name, .. } => {
                    text_window(
                        ctx,
                        "Projeyi adlandır",
                        "",
                        "Proje adı",
                        "",
                        name,
                        "Kaydet",
                        &mut close,
                        &mut action,
                        DialogAction::RenameProject,
                        palette.muted,
                    );
                }
                Dialog::NewColumn { name, .. } => {
                    text_window(
                        ctx,
                        "Araya sütun",
                        "Bu sütun seçtiğin yerde açılır.",
                        "Sütun adı",
                        "Örneğin Beklemede",
                        name,
                        "Ekle",
                        &mut close,
                        &mut action,
                        DialogAction::AddColumn,
                        palette.muted,
                    );
                }
                Dialog::RenameColumn { name, .. } => {
                    text_window(
                        ctx,
                        "Sütunu adlandır",
                        "",
                        "Sütun adı",
                        "",
                        name,
                        "Kaydet",
                        &mut close,
                        &mut action,
                        DialogAction::RenameColumn,
                        palette.muted,
                    );
                }
                Dialog::EditCard { title, note, .. } => {
                    egui::Window::new("Kart")
                        .collapsible(false)
                        .resizable(false)
                        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                        .show(ctx, |ui| {
                            ui.set_min_width(360.0);
                            ui.label("Başlık");
                            let response =
                                ui.add(TextEdit::singleline(title).desired_width(f32::INFINITY));
                            if ui.memory(|memory| memory.focused().is_none()) {
                                response.request_focus();
                            }
                            ui.label("Not");
                            ui.add(
                                TextEdit::multiline(note)
                                    .desired_rows(4)
                                    .desired_width(f32::INFINITY),
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Kartı sil").clicked() {
                                    action = DialogAction::DeleteCard;
                                }
                                if ui.button("Vazgeç").clicked() {
                                    close = true;
                                }
                                let shortcut = ui.input(|input| {
                                    input.modifiers.command && input.key_pressed(egui::Key::Enter)
                                });
                                if ui.button("Kaydet").on_hover_text("Ctrl + Enter").clicked()
                                    || shortcut
                                {
                                    action = DialogAction::SaveCard;
                                }
                            });
                        });
                }
                Dialog::DeleteProject { .. } => {
                    confirm_window(
                        ctx,
                        "Proje silinsin mi?",
                        &format!(
                            "\"{delete_project_name}\" ve içindeki bütün sütunlar ile kartlar silinir."
                        ),
                        "Projeyi sil",
                        &mut close,
                        &mut action,
                        DialogAction::ConfirmDeleteProject,
                    );
                }
                Dialog::DeleteColumn { .. } => {
                    let (title, count) =
                        delete_column_info.unwrap_or_else(|| ("Sütun".to_owned(), 0));
                    confirm_window(
                        ctx,
                        "Sütun silinsin mi?",
                        &format!("\"{title}\" ve içindeki {count} kart silinir."),
                        "Sütunu sil",
                        &mut close,
                        &mut action,
                        DialogAction::ConfirmDeleteColumn,
                    );
                }
            }
        }
        if close {
            self.dialog = Dialog::None;
        }
        self.apply_dialog(action);
    }

    fn apply_dialog(&mut self, action: DialogAction) {
        let project_id = self.board.active_project_id;
        match (action, &self.dialog) {
            (DialogAction::AddProject, Dialog::NewProject { name }) => {
                let name = name.clone();
                self.board.add_project(&name);
                self.composer = None;
                self.touch();
                self.dialog = Dialog::None;
            }
            (DialogAction::RenameProject, Dialog::RenameProject { id, name }) => {
                if self.board.rename_project(*id, name) {
                    self.touch();
                }
                self.dialog = Dialog::None;
            }
            (DialogAction::AddColumn, Dialog::NewColumn { index, name }) => {
                if let Some(project_id) = project_id {
                    if self.board.insert_column(project_id, *index, name).is_some() {
                        self.touch();
                    }
                }
                self.dialog = Dialog::None;
            }
            (DialogAction::RenameColumn, Dialog::RenameColumn { id, name }) => {
                if let Some(project_id) = project_id {
                    if self.board.rename_column(project_id, *id, name) {
                        self.touch();
                    }
                }
                self.dialog = Dialog::None;
            }
            (DialogAction::SaveCard, Dialog::EditCard { id, title, note }) => {
                if let Some(project_id) = project_id {
                    if self.board.update_card(project_id, *id, title, note) {
                        self.touch();
                    }
                }
                self.dialog = Dialog::None;
            }
            (DialogAction::DeleteCard, Dialog::EditCard { id, .. }) => {
                if let Some(project_id) = project_id {
                    if self.board.delete_card(project_id, *id) {
                        self.touch();
                    }
                }
                self.dialog = Dialog::None;
            }
            (DialogAction::ConfirmDeleteProject, Dialog::DeleteProject { id }) => {
                if self.board.remove_project(*id) {
                    self.composer = None;
                    self.touch();
                }
                self.dialog = Dialog::None;
            }
            (DialogAction::ConfirmDeleteColumn, Dialog::DeleteColumn { id }) => {
                if let Some(project_id) = project_id {
                    if self.board.delete_column(project_id, *id) {
                        self.touch();
                    }
                }
                self.dialog = Dialog::None;
            }
            _ => {}
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context, close: &mut bool) {
        let mut chosen = None;
        let current = self.theme;
        let p = self.palette;
        egui::Window::new("Ayarlar")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(440.0);
                ui.label(
                    RichText::new("Görünüm")
                        .font(FontId::new(20.0, FontFamily::Name("semibold".into())))
                        .color(p.ink),
                );
                ui.label(
                    RichText::new("Seçtiğin tema bu bilgisayarda kalır.")
                        .size(12.0)
                        .color(p.muted),
                );
                ui.add_space(6.0);
                for theme in ThemeId::ALL {
                    if theme_choice(ui, p, theme, theme == current).clicked() {
                        chosen = Some(theme);
                    }
                    ui.add_space(2.0);
                }
                ui.add_space(6.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Kapat").clicked() {
                        *close = true;
                    }
                });
            });
        if let Some(theme) = chosen {
            self.set_theme(ctx, theme);
        }
    }
}

struct ColumnView {
    id: u64,
    title: String,
    index: usize,
    cards: Vec<CardView>,
    can_move_left: bool,
    can_move_right: bool,
    can_delete: bool,
}

struct CardView {
    id: u64,
    title: String,
    note: String,
    created_at: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogAction {
    None,
    AddProject,
    RenameProject,
    AddColumn,
    RenameColumn,
    SaveCard,
    DeleteCard,
    ConfirmDeleteProject,
    ConfirmDeleteColumn,
}

fn text_window(
    ctx: &egui::Context,
    title: &str,
    description: &str,
    label: &str,
    hint: &str,
    value: &mut String,
    confirm: &str,
    close: &mut bool,
    action: &mut DialogAction,
    confirm_action: DialogAction,
    muted: Color32,
) {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            if !description.is_empty() {
                ui.label(RichText::new(description).color(muted));
            }
            ui.label(label);
            let response = ui.add(
                TextEdit::singleline(value)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY),
            );
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            let submit = ui.ctx().input(|input| input.key_pressed(egui::Key::Enter));
            ui.horizontal(|ui| {
                if ui.button("Vazgeç").clicked() {
                    *close = true;
                }
                if (ui.button(confirm).clicked() || submit) && !value.trim().is_empty() {
                    *action = confirm_action;
                }
            });
        });
}

fn confirm_window(
    ctx: &egui::Context,
    title: &str,
    description: &str,
    confirm: &str,
    close: &mut bool,
    action: &mut DialogAction,
    confirm_action: DialogAction,
) {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.label(description);
            ui.horizontal(|ui| {
                if ui.button("Vazgeç").clicked() {
                    *close = true;
                }
                if ui.button(confirm).clicked() {
                    *action = confirm_action;
                }
            });
        });
}

fn empty_state(ui: &mut egui::Ui, dialog: &mut Dialog, palette: Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(80.0);
        ui.label(RichText::new("İlk projeni aç").font(FontId::new(32.0, FontFamily::Name("semibold".into()))).color(palette.ink));
        ui.add_space(8.0);
        ui.label("Her proje üç sütunla başlar: Yapılacak, Sürüyor ve Bitti.\nİstersen aralarına yeni sütunlar eklersin.");
        ui.add_space(12.0);
        if clay_button(ui, "Proje oluştur", palette.accent).clicked() {
            *dialog = Dialog::NewProject { name: String::new() };
        }
    });
}

fn theme_choice(
    ui: &mut egui::Ui,
    active: Palette,
    theme: ThemeId,
    selected: bool,
) -> egui::Response {
    let sample = theme.palette();
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 64.0), egui::Sense::click());
    let fill = if selected {
        active.banner
    } else {
        active.field
    };
    let stroke = Stroke::new(
        if selected { 2.0 } else { 1.0 },
        if selected { active.accent } else { active.line },
    );
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 12.0, fill);
    painter.rect_stroke(rect, 12.0, stroke, egui::StrokeKind::Inside);

    let content = rect.shrink(12.0);
    ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
        ui.horizontal_centered(|ui| {
            let (swatch, _) = ui.allocate_exact_size(vec2(72.0, 40.0), egui::Sense::hover());
            let painter = ui.painter().clone();
            painter.rect_filled(swatch, 8.0, sample.sidebar);
            let board = egui::Rect::from_min_size(swatch.min + vec2(22.0, 6.0), vec2(44.0, 28.0));
            painter.rect_filled(board, 4.0, sample.paper);
            painter.rect_filled(
                egui::Rect::from_min_size(board.min + vec2(5.0, 6.0), vec2(16.0, 16.0)),
                3.0,
                sample.card,
            );
            painter.circle_filled(board.min + vec2(32.0, 14.0), 4.0, sample.accent);
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.set_width(180.0);
                ui.add(
                    egui::Label::new(RichText::new(theme.label()).strong().color(active.ink))
                        .sense(egui::Sense::hover()),
                );
                ui.add(
                    egui::Label::new(RichText::new(theme.blurb()).size(12.0).color(active.muted))
                        .sense(egui::Sense::hover()),
                );
            });
            if selected {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    Frame::new()
                        .fill(active.accent)
                        .corner_radius(8)
                        .inner_margin(Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new("Seçili").size(11.0).color(Color32::WHITE),
                                )
                                .sense(egui::Sense::hover()),
                            );
                        });
                });
            }
        });
    });
    response
}

/// Keeps long notes from stretching a card: at most three lines and 140 characters.
fn note_preview(note: &str) -> String {
    const MAX_LINES: usize = 3;
    const MAX_CHARS: usize = 140;
    let lines: Vec<&str> = note
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let mut text = lines
        .iter()
        .take(MAX_LINES)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    let mut cut = lines.len() > MAX_LINES;
    if text.chars().count() > MAX_CHARS {
        text = text
            .chars()
            .take(MAX_CHARS)
            .collect::<String>()
            .trim_end()
            .to_owned();
        cut = true;
    }
    if cut {
        text.push('…');
    }
    text
}

fn overflow_menu(
    ui: &mut egui::Ui,
    color: Color32,
    ink: Color32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let button = Button::new(RichText::new("...").color(color).size(16.0))
        .frame(false)
        .min_size(vec2(28.0, 24.0));
    egui::menu::MenuButton::from_button(button).ui(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(ink);
        add_contents(ui);
    });
}

fn gap_button(ui: &mut egui::Ui, palette: Palette) -> egui::Response {
    ui.vertical(|ui| {
        ui.add_space(8.0);
        ui.add(
            Button::new(RichText::new("+").size(18.0).color(palette.ink))
                .min_size(vec2(32.0, 32.0))
                .corner_radius(16)
                .fill(palette.card)
                .stroke(Stroke::new(1.0, palette.line)),
        )
        .on_hover_text("Araya sütun ekle")
    })
    .inner
}

fn count_chip(ui: &mut egui::Ui, count: usize, palette: Palette) {
    Frame::new()
        .fill(palette.card)
        .corner_radius(8)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(count.to_string())
                    .size(11.0)
                    .color(palette.muted),
            );
        });
}

fn quiet_button(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(color))
            .frame(false)
            .min_size(vec2(0.0, 28.0)),
    )
}

fn clay_button(ui: &mut egui::Ui, text: &str, accent: Color32) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE))
            .fill(accent)
            .min_size(vec2(ui.available_width().max(140.0), 34.0))
            .corner_radius(8),
    )
}

fn brand(ui: &mut egui::Ui, palette: Palette) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), egui::Sense::hover());
        let painter = ui.painter().clone();
        painter.rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(40));
        let bars = [
            (6.0, 20.0, Color32::from_rgb(224, 138, 82)),
            (15.0, 14.0, Color32::from_rgb(226, 181, 106)),
            (24.0, 9.0, Color32::from_rgb(143, 175, 134)),
        ];
        for (x, h, color) in bars {
            let bar = egui::Rect::from_min_size(rect.min + vec2(x, 8.0), vec2(5.0, h));
            painter.rect_filled(bar, 2.0, color);
        }
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Levha")
                    .font(FontId::new(22.0, FontFamily::Name("semibold".into())))
                    .color(palette.sidebar_text),
            );
            ui.label(
                RichText::new("Proje tahtası")
                    .size(12.0)
                    .color(palette.sidebar_text.gamma_multiply(0.7)),
            );
        });
    });
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "opensans".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/OpenSans-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "opensans-semibold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/OpenSans-SemiBold.ttf"
        ))),
    );
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .expect("proportional family")
        .insert(0, "opensans".to_owned());
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        vec!["opensans-semibold".to_owned(), "opensans".to_owned()],
    );
    ctx.set_fonts(fonts);
}
