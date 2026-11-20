use std::sync::Arc;

use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Frame, Id, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Vec2, vec2,
};

use crate::model::{format_date, Board, MAX_COLUMNS};
use crate::store::{self, now_unix};

const PAPER: Color32 = Color32::from_rgb(243, 239, 230);
const INK: Color32 = Color32::from_rgb(48, 40, 32);
const MUTED: Color32 = Color32::from_rgb(120, 104, 88);
const CARD: Color32 = Color32::from_rgb(255, 253, 248);
const COLUMN: Color32 = Color32::from_rgb(232, 225, 212);
const SIDEBAR: Color32 = Color32::from_rgb(43, 36, 30);
const SIDEBAR_TEXT: Color32 = Color32::from_rgb(244, 236, 224);
const CLAY: Color32 = Color32::from_rgb(184, 92, 56);
const LINE: Color32 = Color32::from_rgb(214, 204, 188);
const TONES: [Color32; 5] = [
    Color32::from_rgb(196, 106, 58),
    Color32::from_rgb(196, 146, 58),
    Color32::from_rgb(95, 143, 98),
    Color32::from_rgb(61, 109, 140),
    Color32::from_rgb(122, 98, 73),
];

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
    NewProject { name: String },
    RenameProject { id: u64, name: String },
    NewColumn { index: usize, name: String },
    RenameColumn { id: u64, name: String },
    EditCard { id: u64, title: String, note: String },
    DeleteProject { id: u64 },
    DeleteColumn { id: u64 },
}

pub struct LevhaApp {
    board: Board,
    path: std::path::PathBuf,
    dirty: bool,
    dialog: Dialog,
    composer: Option<Composer>,
    notice: Option<(String, f64)>,
}

impl LevhaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        install_theme(&cc.egui_ctx);
        let path = store::data_path().join("levha.json");
        let (board, loaded) = store::load(&path);
        Self {
            board,
            path,
            dirty: !loaded,
            dialog: Dialog::None,
            composer: None,
            notice: None,
        }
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
        if !matches!(self.dialog, Dialog::None)
            && ctx.input(|input| input.key_pressed(egui::Key::Escape))
        {
            self.dialog = Dialog::None;
        }

        self.side_panel(ui);
        self.board_panel(ui);
        self.show_dialog(&ctx);

        if self.dirty {
            if store::save(&self.path, &self.board).is_err() {
                self.note(&ctx, "Tahta kaydedilemedi.");
            }
            self.dirty = false;
        }
    }
}

impl LevhaApp {
    fn side_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("projects")
            .exact_size(268.0)
            .resizable(false)
            .frame(Frame::new().fill(SIDEBAR).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(SIDEBAR_TEXT);
                brand(ui);
                ui.add_space(16.0);
                if clay_button(ui, "Yeni proje").clicked() {
                    self.dialog = Dialog::NewProject { name: String::new() };
                }
                ui.add_space(18.0);
                ui.label(
                    RichText::new("PROJELER")
                        .size(11.0)
                        .color(SIDEBAR_TEXT.gamma_multiply(0.62)),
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
                if projects.is_empty() {
                    ui.label(RichText::new("Henüz proje yok.").color(SIDEBAR_TEXT.gamma_multiply(0.75)));
                }
                for (id, name, count, active) in projects {
                    ui.horizontal(|ui| {
                        let fill = if active {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 28)
                        } else {
                            Color32::TRANSPARENT
                        };
                        let button = Button::new(RichText::new(format!("{name}   {count}")).color(SIDEBAR_TEXT))
                            .fill(fill)
                            .frame(false)
                            .min_size(vec2(ui.available_width() - 28.0, 32.0));
                        if ui.add(button).clicked() {
                            self.board.active_project_id = Some(id);
                            self.composer = None;
                        }
                        overflow_menu(ui, SIDEBAR_TEXT, |ui| {
                            if ui.button("Yeniden adlandır").clicked() {
                                self.dialog = Dialog::RenameProject { id, name: name.clone() };
                                ui.close();
                            }
                            if ui.button("Projeyi sil").clicked() {
                                self.dialog = Dialog::DeleteProject { id };
                                ui.close();
                            }
                        });
                    });
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Kartlar bu bilgisayarda kalır. Bir proje üç sütunla açılır; araya yenilerini ekleyebilirsin.")
                            .size(12.0)
                            .color(SIDEBAR_TEXT.gamma_multiply(0.68)),
                    );
                });
            });
    }

    fn board_panel(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(PAPER).inner_margin(Margin::same(18)))
            .show(ui, |ui| {
                let enabled = matches!(self.dialog, Dialog::None);
                ui.add_enabled_ui(enabled, |ui| {
                    let Some(project_id) = self.board.active_project_id else {
                        empty_state(ui, &mut self.dialog);
                        return;
                    };
                    if self.board.projects.get(&project_id).is_none() {
                        empty_state(ui, &mut self.dialog);
                        return;
                    }
                    self.project_header(ui, project_id);
                    if let Some((text, _)) = &self.notice {
                        ui.label(RichText::new(text).color(CLAY));
                    }
                    self.columns(ui, project_id);
                });
            });
    }

    fn project_header(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let project = &self.board.projects[&project_id];
        let name = project.name.clone();
        let columns = project.column_order.len();
        let cards = Board::card_count(project);
        let sample = project.sample;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("PROJE").size(11.0).color(MUTED));
                if ui
                    .add(
                        Button::new(
                            RichText::new(&name).font(FontId::new(32.0, FontFamily::Name("semibold".into()))).color(INK),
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
                ui.label(RichText::new(format!("{columns} sütun · {cards} kart")).color(MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Projeyi sil").clicked() {
                    self.dialog = Dialog::DeleteProject { id: project_id };
                }
            });
        });
        if sample {
            ui.add_space(8.0);
            Frame::new()
                .fill(Color32::from_rgb(243, 228, 206))
                .corner_radius(10)
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Örnek tahta. Kartı tutup başka sütuna bırak. Sütunların arasındaki artı, araya yeni bir sütun ekler.");
                        if ui.button("Anladım").clicked() && self.board.dismiss_sample(project_id) {
                            self.touch();
                        }
                    });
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
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (gap, column) in views.iter().enumerate() {
                        if insert_button(ui).clicked() {
                            insert_at = Some(gap);
                        }
                        self.column_ui(ui, column, height, &mut moves, &mut rename_column, &mut delete_column, &mut shift);
                    }
                    if insert_button(ui).clicked() {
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
        let frame = Frame::new()
            .fill(COLUMN)
            .corner_radius(14)
            .inner_margin(Margin::same(10));
        ui.allocate_ui_with_layout(vec2(292.0, height), Layout::top_down(Align::Min), |ui| {
            frame.show(ui, |ui| {
                ui.set_width(272.0);
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, TONES[column.index % TONES.len()]);
                    ui.label(RichText::new(&column.title).strong().color(INK));
                    ui.label(RichText::new(column.cards.len().to_string()).color(MUTED).size(12.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        overflow_menu(ui, MUTED, |ui| {
                            if ui.button("Yeniden adlandır").clicked() {
                                *rename_column = Some((column.id, column.title.clone()));
                                ui.close();
                            }
                            if ui.add_enabled(column.can_move_left, Button::new("Sola taşı")).clicked() {
                                *shift = Some((column.id, -1));
                                ui.close();
                            }
                            if ui.add_enabled(column.can_move_right, Button::new("Sağa taşı")).clicked() {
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
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, LINE))
                    .corner_radius(10)
                    .inner_margin(Margin::same(8));
                let (_inner, dropped) = ui.dnd_drop_zone::<CardDrag, _>(Frame::new().fill(COLUMN), |ui| {
                    ui.set_min_height(list_height);
                    for card in &column.cards {
                        let (_card_inner, on_card) =
                            ui.dnd_drop_zone::<CardDrag, _>(card_frame, |ui| {
                            let response = ui
                                .dnd_drag_source(Id::unique(("card", card.id)), CardDrag { card_id: card.id }, |ui| {
                                    ui.set_min_width(240.0);
                                    ui.label(RichText::new(&card.title).color(INK).strong());
                                    if !card.note.is_empty() {
                                        ui.label(RichText::new(&card.note).size(12.0).color(MUTED));
                                    }
                                    ui.label(
                                        RichText::new(format_date(card.created_at))
                                            .size(11.0)
                                            .color(MUTED.gamma_multiply(0.9)),
                                    );
                                })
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
                        ui.add_space(24.0);
                        ui.label(RichText::new("Bu sütun boş").size(12.0).color(MUTED));
                    }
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
        let open = self.composer.as_ref().is_some_and(|composer| composer.column_id == column_id);
        if !open {
            if ui.button("+  Kart ekle").clicked() {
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
            ui.label(RichText::new("Yeni kart").size(12.0).color(MUTED));
            let edit = TextEdit::singleline(&mut composer.title)
                .hint_text("Ne yapılacak?")
                .desired_width(f32::INFINITY);
            ui.add(edit);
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
                submit = ui.button("Ekle").clicked();
                cancel = ui.button("Vazgeç").clicked();
            });
        }
        if cancel {
            self.composer = None;
        } else if submit {
            let title = self.composer.as_ref().map(|composer| composer.title.clone()).unwrap_or_default();
            let note = self.composer.as_ref().map(|composer| composer.note.clone()).unwrap_or_default();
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
        let mut close = false;
        let mut action = DialogAction::None;
        match &mut self.dialog {
            Dialog::None => {}
            Dialog::NewProject { name } => {
                text_window(ctx, "Yeni proje", "Üç sütunla başlar: Yapılacak, Sürüyor, Bitti.", "Proje adı", "Örneğin mutfak, okul, sprint", name, "Oluştur", &mut close, &mut action, DialogAction::AddProject);
            }
            Dialog::RenameProject { name, .. } => {
                text_window(ctx, "Projeyi adlandır", "", "Proje adı", "", name, "Kaydet", &mut close, &mut action, DialogAction::RenameProject);
            }
            Dialog::NewColumn { name, .. } => {
                text_window(ctx, "Araya sütun", "Bu sütun seçtiğin yerde açılır.", "Sütun adı", "Örneğin Beklemede", name, "Ekle", &mut close, &mut action, DialogAction::AddColumn);
            }
            Dialog::RenameColumn { name, .. } => {
                text_window(ctx, "Sütunu adlandır", "", "Sütun adı", "", name, "Kaydet", &mut close, &mut action, DialogAction::RenameColumn);
            }
            Dialog::EditCard { title, note, .. } => {
                egui::Window::new("Kart")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.set_min_width(360.0);
                        ui.label("Başlık");
                        ui.add(TextEdit::singleline(title).desired_width(f32::INFINITY));
                        ui.label("Not");
                        ui.add(TextEdit::multiline(note).desired_rows(4).desired_width(f32::INFINITY));
                        ui.horizontal(|ui| {
                            if ui.button("Kartı sil").clicked() {
                                action = DialogAction::DeleteCard;
                            }
                            if ui.button("Vazgeç").clicked() {
                                close = true;
                            }
                            if ui.button("Kaydet").clicked() {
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
                let (title, count) = delete_column_info.unwrap_or_else(|| ("Sütun".to_owned(), 0));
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
) {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            if !description.is_empty() {
                ui.label(RichText::new(description).color(MUTED));
            }
            ui.label(label);
            ui.add(TextEdit::singleline(value).hint_text(hint).desired_width(f32::INFINITY));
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

fn empty_state(ui: &mut egui::Ui, dialog: &mut Dialog) {
    ui.vertical_centered(|ui| {
        ui.add_space(80.0);
        ui.label(RichText::new("İlk projeni aç").font(FontId::new(32.0, FontFamily::Name("semibold".into()))).color(INK));
        ui.add_space(8.0);
        ui.label("Her proje üç sütunla başlar: Yapılacak, Sürüyor ve Bitti.\nİstersen aralarına yeni sütunlar eklersin.");
        ui.add_space(12.0);
        if clay_button(ui, "Proje oluştur").clicked() {
            *dialog = Dialog::NewProject { name: String::new() };
        }
    });
}

fn overflow_menu(ui: &mut egui::Ui, color: Color32, add_contents: impl FnOnce(&mut egui::Ui)) {
    let button = Button::new(RichText::new("...").color(color).size(16.0))
        .frame(false)
        .min_size(vec2(28.0, 24.0));
    egui::menu::MenuButton::from_button(button).ui(ui, |ui| {
        ui.visuals_mut().override_text_color = Some(INK);
        add_contents(ui);
    });
}

fn insert_button(ui: &mut egui::Ui) -> egui::Response {
    ui.add(
        Button::new(RichText::new("+").size(16.0).color(INK))
            .min_size(vec2(28.0, 28.0))
            .corner_radius(14)
            .fill(CARD)
            .stroke(Stroke::new(1.0, LINE)),
    )
    .on_hover_text("Araya sütun ekle")
}

fn clay_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(text).color(Color32::WHITE))
            .fill(CLAY)
            .min_size(vec2(ui.available_width().max(140.0), 34.0))
            .corner_radius(8),
    )
}

fn brand(ui: &mut egui::Ui) {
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
            let bar = egui::Rect::from_min_size(
                rect.min + vec2(x, 8.0),
                vec2(5.0, h),
            );
            painter.rect_filled(bar, 2.0, color);
        }
        ui.vertical(|ui| {
            ui.label(RichText::new("Levha").font(FontId::new(22.0, FontFamily::Name("semibold".into()))).color(SIDEBAR_TEXT));
            ui.label(RichText::new("Proje tahtası").size(12.0).color(SIDEBAR_TEXT.gamma_multiply(0.7)));
        });
    });
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "opensans".to_owned(),
        Arc::new(FontData::from_static(include_bytes!("../assets/OpenSans-Regular.ttf"))),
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

fn install_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Light);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let visuals = &mut style.visuals;
            visuals.window_fill = CARD;
            visuals.panel_fill = PAPER;
            visuals.extreme_bg_color = CARD;
            visuals.faint_bg_color = COLUMN;
            visuals.widgets.noninteractive.bg_fill = PAPER;
            visuals.widgets.noninteractive.fg_stroke.color = INK;
            visuals.widgets.inactive.weak_bg_fill = CARD;
            visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(255, 246, 236);
            visuals.widgets.active.weak_bg_fill = Color32::from_rgb(236, 214, 196);
            visuals.selection.bg_fill = CLAY;
            visuals.hyperlink_color = CLAY;
            visuals.window_corner_radius = CornerRadius::same(12);
            style.spacing.item_spacing = vec2(8.0, 8.0);
            style.spacing.button_padding = vec2(10.0, 6.0);
        });
    }
}
