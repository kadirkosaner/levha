use std::sync::Arc;

use chrono::{Datelike, NaiveDate};
use eframe::egui::{
    self, Align, Button, Color32, FontData, FontDefinitions, FontFamily, Frame, Id, Layout, Margin,
    PopupCloseBehavior, Rect, RichText, ScrollArea, Sense, Stroke, TextEdit, pos2, vec2,
};

use crate::model::{BACKGROUND_COUNT, Board, Card, Label, MAX_COLUMNS};
use crate::store::{self, now_unix};
use crate::theme::{Palette, ThemeId, label_color};
use crate::widgets::{
    accent_button, background, background_swatch, brand, card_badges, clay_button, has_badges,
    label_pill, modal_frame, overflow_menu, paint_gradient, quiet_button, semibold, top_rounded,
};

const LIST_WIDTH: f32 = 272.0;
const LIST_INNER: f32 = LIST_WIDTH - 16.0;

#[derive(Clone, Copy)]
struct CardDrag {
    card_id: u64,
}

struct Composer {
    column_id: u64,
    title: String,
}

/// The open card window keeps an editable copy of the card.
/// Every change is written back to the board as it happens.
pub(crate) struct CardEditor {
    pub id: u64,
    pub draft: Card,
    pub new_item: String,
    pub show_checklist: bool,
    pub focus_new_item: bool,
    pub month: NaiveDate,
    pub label_edit: Option<LabelEdit>,
    pub confirm_delete: bool,
}

impl CardEditor {
    fn new(card: Card, today: NaiveDate) -> Self {
        let month = card.due.unwrap_or(today).with_day(1).unwrap_or(today);
        Self {
            id: card.id,
            show_checklist: !card.checklist.is_empty(),
            draft: card,
            new_item: String::new(),
            focus_new_item: false,
            month,
            label_edit: None,
            confirm_delete: false,
        }
    }
}

pub(crate) struct LabelEdit {
    pub id: Option<u64>,
    pub name: String,
    pub color: u8,
}

pub(crate) enum Dialog {
    None,
    NewProject { name: String },
    RenameProject { id: u64, name: String },
    NewColumn { index: usize, name: String },
    RenameColumn { id: u64, name: String },
    Card(Box<CardEditor>),
    DeleteProject { id: u64 },
    DeleteColumn { id: u64 },
    Settings,
}

enum BoardAction {
    InsertColumn(usize),
    RenameColumn(u64, String),
    DeleteColumn(u64),
    ShiftColumn(u64, i32),
    MoveCard(u64, u64, Option<u64>),
    OpenCard(u64),
}

enum Outcome {
    Open,
    Close,
    Confirm,
}

pub struct LevhaApp {
    pub(crate) board: Board,
    path: std::path::PathBuf,
    theme: ThemeId,
    pub(crate) palette: Palette,
    dirty: bool,
    dialog: Dialog,
    composer: Option<Composer>,
    list_composer: Option<String>,
    notice: Option<(String, f64)>,
    pub(crate) today: NaiveDate,
}

impl LevhaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let path = store::data_path().join("levha.json");
        let loaded = store::load(&path);
        let palette = loaded.theme.palette();
        palette.apply(&cc.egui_ctx);
        // The notice stays up for the first minute when the save file had to be set aside.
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
            list_composer: None,
            notice,
            today: chrono::Local::now().date_naive(),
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

    pub(crate) fn touch(&mut self) {
        self.dirty = true;
    }

    fn note(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.notice = Some((text.into(), ctx.input(|input| input.time) + 4.0));
    }
}

impl eframe::App for LevhaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.today = chrono::Local::now().date_naive();
        if let Some((_, until)) = self.notice
            && ctx.input(|input| input.time) > until
        {
            self.notice = None;
        }
        // Open windows close themselves on Esc; without one, Esc closes the composers.
        if matches!(self.dialog, Dialog::None)
            && ctx.input(|input| input.key_pressed(egui::Key::Escape))
        {
            self.composer = None;
            self.list_composer = None;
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
            .exact_size(260.0)
            .resizable(false)
            .frame(Frame::new().fill(p.sidebar).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(p.sidebar_text);
                self.side_panel_contents(ui);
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
        let projects: Vec<(u64, String, usize, u8, bool)> = self
            .board
            .project_order
            .iter()
            .filter_map(|id| self.board.projects.get(id))
            .map(|project| {
                (
                    project.id,
                    project.name.clone(),
                    Board::card_count(project),
                    project.background,
                    self.board.active_project_id == Some(project.id),
                )
            })
            .collect();
        let footer = 92.0;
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
                    for (id, name, count, bg, active) in projects {
                        self.project_row(ui, id, &name, count, bg, active);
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
        let settings = Button::new(RichText::new("Görünüm ve tema").color(p.sidebar_text))
            .fill(p.sidebar_active)
            .stroke(Stroke::new(1.0, Color32::from_white_alpha(48)))
            .min_size(vec2(ui.available_width(), 34.0))
            .corner_radius(8);
        if ui.add(settings).clicked() {
            self.dialog = Dialog::Settings;
        }
    }

    fn project_row(
        &mut self,
        ui: &mut egui::Ui,
        id: u64,
        name: &str,
        count: usize,
        bg: u8,
        active: bool,
    ) {
        let p = self.palette;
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
                let swatch = background_swatch(ui, bg, p, vec2(22.0, 16.0), false);
                if swatch.clicked() {
                    self.open_project(id);
                }
                let name_width = (ui.available_width() - 40.0).max(40.0);
                let button = Button::new(RichText::new(name).color(p.sidebar_text))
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
                    self.open_project(id);
                }
                response.on_hover_text(name);
                overflow_menu(ui, p.sidebar_text, p.ink, |ui| {
                    if ui.button("Yeniden adlandır").clicked() {
                        self.dialog = Dialog::RenameProject {
                            id,
                            name: name.to_owned(),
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

    fn open_project(&mut self, id: u64) {
        self.board.active_project_id = Some(id);
        self.composer = None;
        self.list_composer = None;
    }

    fn board_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let bg = self.board.active().map(|project| project.background);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.paper)
                    .inner_margin(Margin::symmetric(16, 14)),
            )
            .show(ui, |ui| {
                let colors = bg.and_then(background);
                if let Some((top, bottom)) = colors {
                    let full = ui.max_rect().expand2(vec2(16.0, 14.0));
                    paint_gradient(ui.painter(), full, top, bottom);
                }
                let Some(project_id) = self.board.active_project_id else {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                };
                if !self.board.projects.contains_key(&project_id) {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                }
                let on_color = colors.is_some();
                self.project_header(ui, project_id, on_color);
                if let Some((text, _)) = &self.notice {
                    Frame::new()
                        .fill(p.banner)
                        .corner_radius(8)
                        .inner_margin(Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.label(RichText::new(text).color(p.ink));
                        });
                    ui.add_space(8.0);
                }
                self.columns(ui, project_id, on_color);
            });
    }

    fn project_header(&mut self, ui: &mut egui::Ui, project_id: u64, on_color: bool) {
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let name = project.name.clone();
        let columns = project.column_order.len();
        let cards = Board::card_count(project);
        let sample = project.sample;
        let current_bg = project.background;
        let (ink, muted) = if on_color {
            (Color32::WHITE, Color32::from_white_alpha(210))
        } else {
            (p.ink, p.muted)
        };
        let bar = if on_color {
            Color32::from_black_alpha(56)
        } else {
            Color32::TRANSPARENT
        };
        let mut chosen_bg = None;
        Frame::new()
            .fill(bar)
            .corner_radius(10)
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let title = Button::new(RichText::new(&name).font(semibold(22.0)).color(ink))
                        .frame(false);
                    if ui.add(title).on_hover_text("Adı değiştir").clicked() {
                        self.dialog = Dialog::RenameProject {
                            id: project_id,
                            name: name.clone(),
                        };
                    }
                    ui.label(RichText::new(format!("{columns} liste · {cards} kart")).color(muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if quiet_button(ui, "Projeyi sil", muted).clicked() {
                            self.dialog = Dialog::DeleteProject { id: project_id };
                        }
                        let fill = if on_color {
                            Color32::from_white_alpha(40)
                        } else {
                            p.card
                        };
                        let stroke = if on_color {
                            Stroke::NONE
                        } else {
                            Stroke::new(1.0, p.line)
                        };
                        let button = Button::new(RichText::new("Arka plan").color(ink))
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(6)
                            .min_size(vec2(0.0, 30.0));
                        let response = ui.add(button);
                        egui::Popup::from_toggle_button_response(&response)
                            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                            .show(|ui| {
                                ui.label(
                                    RichText::new("Tahta arka planı")
                                        .font(semibold(14.0))
                                        .color(p.ink),
                                );
                                ui.add_space(4.0);
                                egui::Grid::new("backgrounds").spacing(vec2(8.0, 8.0)).show(
                                    ui,
                                    |ui| {
                                        for index in 0..BACKGROUND_COUNT {
                                            if background_swatch(
                                                ui,
                                                index,
                                                p,
                                                vec2(80.0, 48.0),
                                                index == current_bg,
                                            )
                                            .clicked()
                                            {
                                                chosen_bg = Some(index);
                                            }
                                            if index % 3 == 2 {
                                                ui.end_row();
                                            }
                                        }
                                    },
                                );
                            });
                    });
                });
            });
        if let Some(index) = chosen_bg
            && self.board.set_background(project_id, index)
        {
            self.touch();
        }
        if sample {
            ui.add_space(8.0);
            Frame::new()
                .fill(p.banner)
                .corner_radius(10)
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    let dismiss = egui::Sides::new().height(32.0).show(
                        ui,
                        |ui| {
                            ui.label(
                                RichText::new("Örnek tahta. Kartı tutup başka listeye bırak; açmak için üstüne tıkla. Etiket, son tarih, kapak ve yapılacaklar kartın içinde.")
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

    fn columns(&mut self, ui: &mut egui::Ui, project_id: u64, on_color: bool) {
        let project = &self.board.projects[&project_id];
        let labels = project.labels.clone();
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
                    .cloned()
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

        let mut actions = Vec::new();
        let height = ui.available_height().max(240.0);
        // The edge fade is painted in the panel color, which shows as a pale band
        // over a colored board; keep it only inside the lists.
        let fade = ui.spacing().scroll.fade.strength;
        ui.spacing_mut().scroll.fade.strength = 0.0;
        ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().scroll.fade.strength = fade;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for column in &views {
                        self.column_ui(ui, column, &labels, height, &mut actions);
                    }
                    self.add_list_ui(ui, project_id, views.len(), on_color);
                });
            });

        for action in actions {
            match action {
                BoardAction::InsertColumn(index) => {
                    if order.len() >= MAX_COLUMNS {
                        self.note(ui.ctx(), "Bir projede en fazla 16 liste olabilir.");
                    } else {
                        self.dialog = Dialog::NewColumn {
                            index,
                            name: String::new(),
                        };
                    }
                }
                BoardAction::RenameColumn(id, name) => {
                    self.dialog = Dialog::RenameColumn { id, name };
                }
                BoardAction::DeleteColumn(id) => self.dialog = Dialog::DeleteColumn { id },
                BoardAction::ShiftColumn(id, direction) => {
                    if self.board.shift_column(project_id, id, direction) {
                        self.touch();
                    }
                }
                BoardAction::MoveCard(card_id, to_column, before) => {
                    if self.board.relocate(project_id, card_id, to_column, before) {
                        self.touch();
                    }
                }
                BoardAction::OpenCard(card_id) => {
                    let card = self.board.projects[&project_id]
                        .cards
                        .get(&card_id)
                        .cloned();
                    if let Some(card) = card {
                        self.composer = None;
                        self.dialog = Dialog::Card(Box::new(CardEditor::new(card, self.today)));
                    }
                }
            }
        }
    }

    fn column_ui(
        &mut self,
        ui: &mut egui::Ui,
        column: &ColumnView,
        labels: &[Label],
        height: f32,
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        let frame = Frame::new()
            .fill(p.column)
            .corner_radius(12)
            .inner_margin(Margin::same(8));
        ui.allocate_ui_with_layout(
            vec2(LIST_WIDTH, height),
            Layout::top_down(Align::Min),
            |ui| {
                let list = frame.show(ui, |ui| {
                    ui.set_width(LIST_INNER);
                    ui.horizontal(|ui| {
                        ui.set_width(LIST_INNER);
                        ui.add_space(4.0);
                        let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                        ui.painter().circle_filled(
                            dot.center(),
                            4.0,
                            p.tones[column.index % p.tones.len()],
                        );
                        let title = Button::new(
                            RichText::new(&column.title)
                                .font(semibold(14.0))
                                .color(p.ink),
                        )
                        .frame(false)
                        .truncate();
                        if ui.add(title).on_hover_text("Adı değiştir").clicked() {
                            actions
                                .push(BoardAction::RenameColumn(column.id, column.title.clone()));
                        }
                        ui.label(
                            RichText::new(column.cards.len().to_string())
                                .size(12.0)
                                .color(p.muted),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            overflow_menu(ui, p.muted, p.ink, |ui| {
                                if ui.button("Yeniden adlandır").clicked() {
                                    actions.push(BoardAction::RenameColumn(
                                        column.id,
                                        column.title.clone(),
                                    ));
                                    ui.close();
                                }
                                if ui.button("Soluna liste ekle").clicked() {
                                    actions.push(BoardAction::InsertColumn(column.index));
                                    ui.close();
                                }
                                if ui.button("Sağına liste ekle").clicked() {
                                    actions.push(BoardAction::InsertColumn(column.index + 1));
                                    ui.close();
                                }
                                ui.separator();
                                if ui
                                    .add_enabled(column.can_move_left, Button::new("Sola taşı"))
                                    .clicked()
                                {
                                    actions.push(BoardAction::ShiftColumn(column.id, -1));
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(column.can_move_right, Button::new("Sağa taşı"))
                                    .clicked()
                                {
                                    actions.push(BoardAction::ShiftColumn(column.id, 1));
                                    ui.close();
                                }
                                ui.separator();
                                if ui
                                    .add_enabled(column.can_delete, Button::new("Listeyi sil"))
                                    .clicked()
                                {
                                    actions.push(BoardAction::DeleteColumn(column.id));
                                    ui.close();
                                }
                            });
                        });
                    });
                    ui.add_space(2.0);
                    let composer_open = self
                        .composer
                        .as_ref()
                        .is_some_and(|composer| composer.column_id == column.id);
                    let footer = if composer_open { 92.0 } else { 44.0 };
                    let list_max = (ui.available_height() - footer).max(60.0);
                    ui.scope(|ui| {
                        ui.set_width(LIST_INNER);
                        ui.set_min_height(if column.cards.is_empty() { 28.0 } else { 4.0 });
                        ScrollArea::vertical()
                            .id_salt(("cards", column.id))
                            .max_height(list_max)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 8.0;
                                for (index, card) in column.cards.iter().enumerate() {
                                    self.card_ui(ui, card, index, column, labels, actions);
                                }
                            });
                    });
                    ui.add_space(4.0);
                    self.composer_ui(ui, column.id);
                });
                // Anywhere else in the list counts as "drop at the end". A card that
                // took the drop has already claimed the payload.
                let response = list.response;
                if response.dnd_hover_payload::<CardDrag>().is_some() {
                    ui.painter().rect_stroke(
                        response.rect,
                        12.0,
                        Stroke::new(2.0, p.accent),
                        egui::StrokeKind::Inside,
                    );
                }
                if let Some(payload) = response.dnd_release_payload::<CardDrag>() {
                    actions.push(BoardAction::MoveCard(payload.card_id, column.id, None));
                }
            },
        );
    }

    /// Draws one card. The card is both a drag source and a drop target:
    /// a card dropped on it takes its place.
    fn card_ui(
        &self,
        ui: &mut egui::Ui,
        card: &Card,
        index: usize,
        column: &ColumnView,
        labels: &[Label],
        actions: &mut Vec<BoardAction>,
    ) {
        let p = self.palette;
        let frame = Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.line))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(12, 8))
            .shadow(egui::Shadow {
                offset: [0, 1],
                blur: 2,
                spread: 0,
                color: Color32::from_black_alpha(28),
            });
        // The frame sits inside the drag source so the card keeps its look while it moves.
        let response = ui
            .dnd_drag_source(
                Id::unique(("card", card.id)),
                CardDrag { card_id: card.id },
                |ui| {
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 6.0;
                        if let Some(color) = card.cover {
                            let (rect, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 26.0),
                                Sense::hover(),
                            );
                            let band = Rect::from_min_max(
                                pos2(rect.min.x - 12.0, rect.min.y - 8.0),
                                pos2(rect.max.x + 12.0, rect.max.y),
                            );
                            ui.painter()
                                .rect_filled(band, top_rounded(8), label_color(color));
                        }
                        let worn: Vec<&Label> = card
                            .labels
                            .iter()
                            .filter_map(|id| labels.iter().find(|label| label.id == *id))
                            .collect();
                        if !worn.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                                for label in worn {
                                    label_pill(ui, label, true, None, Sense::hover());
                                }
                            });
                        }
                        ui.label(RichText::new(&card.title).color(p.ink));
                        if has_badges(card) {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                                card_badges(ui, card, self.today, p);
                            });
                        }
                    });
                },
            )
            .response;
        // A drag source only senses drags, so a click shows up as a drag
        // that ends where it began.
        if response.drag_stopped() && ui.input(|input| input.pointer.any_click()) {
            actions.push(BoardAction::OpenCard(card.id));
        }
        // Mark where a dragged card would land. Within one list a card moving
        // down lands after the card it is dropped on, so the mark goes below.
        if let Some(payload) = response.dnd_hover_payload::<CardDrag>()
            && payload.card_id != card.id
        {
            let from = column.cards.iter().position(|c| c.id == payload.card_id);
            let y = if from.is_some_and(|from| from < index) {
                response.rect.bottom() + 4.0
            } else {
                response.rect.top() - 4.0
            };
            ui.painter()
                .hline(response.rect.x_range(), y, Stroke::new(3.0, p.accent));
        }
        if let Some(payload) = response.dnd_release_payload::<CardDrag>() {
            actions.push(BoardAction::MoveCard(
                payload.card_id,
                column.id,
                Some(card.id),
            ));
        }
    }

    fn composer_ui(&mut self, ui: &mut egui::Ui, column_id: u64) {
        let p = self.palette;
        let open = self
            .composer
            .as_ref()
            .is_some_and(|composer| composer.column_id == column_id);
        if !open {
            let add = Button::new(RichText::new("+  Kart ekle").color(p.muted))
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .min_size(vec2(ui.available_width(), 32.0))
                .corner_radius(8);
            if ui.add(add).clicked() {
                self.list_composer = None;
                self.composer = Some(Composer {
                    column_id,
                    title: String::new(),
                });
            }
            return;
        }
        let mut submit = false;
        let mut cancel = false;
        if let Some(composer) = &mut self.composer {
            let edit = TextEdit::singleline(&mut composer.title)
                .hint_text("Bu kart için bir başlık girin…")
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 8));
            let response = ui.add(edit);
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                submit = true;
            }
            ui.horizontal(|ui| {
                submit |= accent_button(ui, "Kart ekle", p).clicked();
                cancel = ui
                    .add(Button::new("×").frame(false).min_size(vec2(30.0, 30.0)))
                    .on_hover_text("Vazgeç")
                    .clicked();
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
            if let Some(project_id) = self.board.active_project_id
                && self
                    .board
                    .add_card(project_id, column_id, &title, "", now_unix())
                    .is_some()
            {
                self.touch();
                if let Some(composer) = &mut self.composer {
                    composer.title.clear();
                }
            }
        }
    }

    /// The translucent box after the last list, like Trello's "Add another list".
    fn add_list_ui(&mut self, ui: &mut egui::Ui, project_id: u64, count: usize, on_color: bool) {
        let p = self.palette;
        let open = self.list_composer.is_some();
        let (fill, ink) = match (open, on_color) {
            (true, _) => (p.column, p.ink),
            (false, true) => (Color32::from_white_alpha(56), Color32::WHITE),
            (false, false) => (p.column.gamma_multiply(0.6), p.ink),
        };
        let mut submit = false;
        let mut cancel = false;
        ui.allocate_ui_with_layout(
            vec2(LIST_WIDTH, 120.0),
            Layout::top_down(Align::Min),
            |ui| {
                Frame::new()
                    .fill(fill)
                    .corner_radius(12)
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(LIST_INNER);
                        match &mut self.list_composer {
                            None => {
                                let button = Button::new(RichText::new("+  Liste ekle").color(ink))
                                    .frame(false)
                                    .min_size(vec2(LIST_INNER, 32.0));
                                if ui.add(button).clicked() {
                                    self.composer = None;
                                    self.list_composer = Some(String::new());
                                }
                            }
                            Some(name) => {
                                let response = ui.add(
                                    TextEdit::singleline(name)
                                        .hint_text("Liste adı")
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(10, 8)),
                                );
                                if ui.memory(|memory| memory.focused().is_none()) {
                                    response.request_focus();
                                }
                                if response.lost_focus()
                                    && ui.input(|input| input.key_pressed(egui::Key::Enter))
                                {
                                    submit = true;
                                }
                                ui.horizontal(|ui| {
                                    submit |= accent_button(ui, "Liste ekle", p).clicked();
                                    cancel = ui
                                        .add(
                                            Button::new("×")
                                                .frame(false)
                                                .min_size(vec2(30.0, 30.0)),
                                        )
                                        .on_hover_text("Vazgeç")
                                        .clicked();
                                });
                            }
                        }
                    });
            },
        );
        if cancel {
            self.list_composer = None;
        } else if submit {
            let name = self.list_composer.clone().unwrap_or_default();
            if name.trim().is_empty() {
                return;
            }
            if count >= MAX_COLUMNS {
                self.note(ui.ctx(), "Bir projede en fazla 16 liste olabilir.");
            } else if self.board.insert_column(project_id, count, &name).is_some() {
                self.touch();
                self.list_composer = Some(String::new());
            }
        }
    }

    fn show_dialog(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let mut dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        let project_id = self.board.active_project_id;
        let keep = match &mut dialog {
            Dialog::None => false,
            Dialog::Settings => self.settings_modal(ctx),
            Dialog::Card(editor) => self.card_modal(ctx, editor),
            Dialog::NewProject { name } => match text_modal(
                ctx,
                p,
                "Yeni proje",
                "Üç listeyle başlar: Yapılacak, Sürüyor, Bitti.",
                "Proje adı",
                "Örneğin mutfak, okul, sprint",
                name,
                "Oluştur",
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    self.board.add_project(name);
                    self.composer = None;
                    self.list_composer = None;
                    self.touch();
                    false
                }
            },
            Dialog::RenameProject { id, name } => {
                match text_modal(
                    ctx,
                    p,
                    "Projeyi adlandır",
                    "",
                    "Proje adı",
                    "",
                    name,
                    "Kaydet",
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if self.board.rename_project(*id, name) {
                            self.touch();
                        }
                        false
                    }
                }
            }
            Dialog::NewColumn { index, name } => match text_modal(
                ctx,
                p,
                "Liste ekle",
                "Bu liste seçtiğin yerde açılır.",
                "Liste adı",
                "Örneğin Beklemede",
                name,
                "Ekle",
            ) {
                Outcome::Open => true,
                Outcome::Close => false,
                Outcome::Confirm => {
                    if let Some(project_id) = project_id
                        && self.board.insert_column(project_id, *index, name).is_some()
                    {
                        self.touch();
                    }
                    false
                }
            },
            Dialog::RenameColumn { id, name } => {
                match text_modal(
                    ctx,
                    p,
                    "Listeyi adlandır",
                    "",
                    "Liste adı",
                    "",
                    name,
                    "Kaydet",
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if let Some(project_id) = project_id
                            && self.board.rename_column(project_id, *id, name)
                        {
                            self.touch();
                        }
                        false
                    }
                }
            }
            Dialog::DeleteProject { id } => {
                let name = self
                    .board
                    .projects
                    .get(id)
                    .map(|project| project.name.clone())
                    .unwrap_or_default();
                match confirm_modal(
                    ctx,
                    p,
                    "Proje silinsin mi?",
                    &format!("\"{name}\" ve içindeki bütün listeler ile kartlar silinir."),
                    "Projeyi sil",
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if self.board.remove_project(*id) {
                            self.composer = None;
                            self.list_composer = None;
                            self.touch();
                        }
                        false
                    }
                }
            }
            Dialog::DeleteColumn { id } => {
                let (title, count) = self
                    .board
                    .active()
                    .and_then(|project| project.columns.get(id))
                    .map(|column| (column.title.clone(), column.card_ids.len()))
                    .unwrap_or_else(|| ("Liste".to_owned(), 0));
                match confirm_modal(
                    ctx,
                    p,
                    "Liste silinsin mi?",
                    &format!("\"{title}\" ve içindeki {count} kart silinir."),
                    "Listeyi sil",
                ) {
                    Outcome::Open => true,
                    Outcome::Close => false,
                    Outcome::Confirm => {
                        if let Some(project_id) = project_id
                            && self.board.delete_column(project_id, *id)
                        {
                            self.touch();
                        }
                        false
                    }
                }
            }
        };
        if keep && matches!(self.dialog, Dialog::None) {
            self.dialog = dialog;
        }
    }

    fn settings_modal(&mut self, ctx: &egui::Context) -> bool {
        let p = self.palette;
        let current = self.theme;
        let mut chosen = None;
        let mut keep = true;
        let response = egui::Modal::new(Id::unique("settings"))
            .frame(modal_frame(p, p.card, 20))
            .show(ctx, |ui| {
                ui.set_width(492.0);
                ui.label(RichText::new("Görünüm").font(semibold(20.0)).color(p.ink));
                ui.label(
                    RichText::new("Seçtiğin tema bu bilgisayarda kalır. Her projenin arka planını tahtanın üstündeki “Arka plan” düğmesinden ayrıca seçebilirsin.")
                        .size(12.0)
                        .color(p.muted),
                );
                ui.add_space(8.0);
                egui::Grid::new("themes")
                    .num_columns(2)
                    .spacing(vec2(8.0, 8.0))
                    .show(ui, |ui| {
                        for (index, theme) in ThemeId::ALL.into_iter().enumerate() {
                            if theme_choice(ui, p, theme, theme == current, 242.0).clicked() {
                                chosen = Some(theme);
                            }
                            if index % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Kapat").clicked() {
                        keep = false;
                    }
                });
            });
        if response.should_close() {
            keep = false;
        }
        if let Some(theme) = chosen {
            self.set_theme(ctx, theme);
        }
        keep
    }
}

struct ColumnView {
    id: u64,
    title: String,
    index: usize,
    cards: Vec<Card>,
    can_move_left: bool,
    can_move_right: bool,
    can_delete: bool,
}

#[allow(clippy::too_many_arguments)]
fn text_modal(
    ctx: &egui::Context,
    p: Palette,
    title: &str,
    description: &str,
    label: &str,
    hint: &str,
    value: &mut String,
    confirm: &str,
) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique(("text-modal", title)))
        .frame(modal_frame(p, p.card, 20))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(18.0)).color(p.ink));
            if !description.is_empty() {
                ui.label(RichText::new(description).color(p.muted));
            }
            ui.add_space(4.0);
            ui.label(label);
            let response = ui.add(
                TextEdit::singleline(value)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(10, 8)),
            );
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            let submit = ui.input(|input| input.key_pressed(egui::Key::Enter));
            ui.add_space(4.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if (accent_button(ui, confirm, p).clicked() || submit) && !value.trim().is_empty() {
                    outcome = Outcome::Confirm;
                }
                if ui.button("Vazgeç").clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

fn confirm_modal(
    ctx: &egui::Context,
    p: Palette,
    title: &str,
    description: &str,
    confirm: &str,
) -> Outcome {
    let mut outcome = Outcome::Open;
    let response = egui::Modal::new(Id::unique(("confirm-modal", title)))
        .frame(modal_frame(p, p.card, 20))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(18.0)).color(p.ink));
            ui.label(description);
            ui.add_space(4.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let danger = Button::new(RichText::new(confirm).color(Color32::WHITE))
                    .fill(label_color(3))
                    .corner_radius(6)
                    .min_size(vec2(0.0, 30.0));
                if ui.add(danger).clicked() {
                    outcome = Outcome::Confirm;
                }
                if ui.button("Vazgeç").clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

fn empty_state(ui: &mut egui::Ui, dialog: &mut Dialog, palette: Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(80.0);
        ui.label(
            RichText::new("İlk projeni aç")
                .font(semibold(32.0))
                .color(palette.ink),
        );
        ui.add_space(8.0);
        ui.label("Her proje üç listeyle başlar: Yapılacak, Sürüyor ve Bitti.\nİstersen yanlarına yeni listeler eklersin.");
        ui.add_space(12.0);
        if clay_button(ui, "Proje oluştur", palette.accent).clicked() {
            *dialog = Dialog::NewProject {
                name: String::new(),
            };
        }
    });
}

fn theme_choice(
    ui: &mut egui::Ui,
    active: Palette,
    theme: ThemeId,
    selected: bool,
    width: f32,
) -> egui::Response {
    let sample = theme.palette();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 60.0), Sense::click());
    let fill = if selected {
        active.banner
    } else if response.hovered() {
        active.hover
    } else {
        active.field
    };
    let stroke = Stroke::new(
        if selected { 2.0 } else { 1.0 },
        if selected { active.accent } else { active.line },
    );
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 10.0, fill);
    painter.rect_stroke(rect, 10.0, stroke, egui::StrokeKind::Inside);

    let swatch = Rect::from_min_size(rect.min + vec2(10.0, 10.0), vec2(64.0, 40.0));
    painter.rect_filled(swatch, 6.0, sample.sidebar);
    let board = Rect::from_min_size(swatch.min + vec2(18.0, 5.0), vec2(42.0, 30.0));
    painter.rect_filled(board, 3.0, sample.paper);
    painter.rect_filled(
        Rect::from_min_size(board.min + vec2(4.0, 4.0), vec2(16.0, 22.0)),
        2.0,
        sample.column,
    );
    painter.rect_filled(
        Rect::from_min_size(board.min + vec2(6.0, 7.0), vec2(12.0, 7.0)),
        2.0,
        sample.card,
    );
    painter.circle_filled(board.min + vec2(31.0, 10.0), 4.0, sample.accent);

    let text_x = swatch.max.x + 12.0;
    painter.text(
        pos2(text_x, rect.min.y + 12.0),
        egui::Align2::LEFT_TOP,
        theme.label(),
        semibold(14.0),
        active.ink,
    );
    painter.text(
        pos2(text_x, rect.min.y + 32.0),
        egui::Align2::LEFT_TOP,
        theme.blurb(),
        egui::FontId::proportional(12.0),
        active.muted,
    );
    if selected {
        let tick = pos2(rect.max.x - 18.0, rect.center().y);
        painter.circle_filled(tick, 8.0, active.accent);
        painter.text(
            tick,
            egui::Align2::CENTER_CENTER,
            "✔",
            egui::FontId::proportional(10.0),
            Color32::WHITE,
        );
    }
    response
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
    // Icons such as 🕒 and ☑ fall back to egui's built-in emoji fonts.
    let mut semibold = vec!["opensans-semibold".to_owned(), "opensans".to_owned()];
    semibold.extend(
        fonts.families[&FontFamily::Proportional]
            .iter()
            .skip(1)
            .cloned(),
    );
    fonts
        .families
        .insert(FontFamily::Name("semibold".into()), semibold);
    ctx.set_fonts(fonts);
}
