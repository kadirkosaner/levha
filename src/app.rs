use std::sync::Arc;

use chrono::{Datelike, NaiveDate};
use eframe::egui::{
    self, Align, Button, Color32, FontData, FontDefinitions, FontFamily, Frame, Id, Key,
    KeyboardShortcut, Layout, Margin, Modifiers, PopupCloseBehavior, Rect, RichText, ScrollArea,
    Sense, Stroke, TextEdit, pos2, vec2,
};

use crate::filter::Filter;
use crate::model::{BACKGROUND_COUNT, Board, Card, DueState, Label, MAX_COLUMNS};
use crate::store::{self, now_unix};
use crate::theme::{Palette, ThemeId, label_color};
use crate::widgets::{
    accent_button, brand, card_badges, count_pill, danger_button, danger_menu_item, ground_swatch,
    has_badges, label_chip, medium, modal_frame, outline_button, overflow_menu, overline,
    quiet_button, quiet_icon, semibold, top_rounded,
};

const SIDEBAR_WIDTH: f32 = 240.0;
const LIST_WIDTH: f32 = 272.0;
const LIST_INNER: f32 = LIST_WIDTH - 16.0;
const FIND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);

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
    filter: Filter,
    focus_search: bool,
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
            filter: Filter::default(),
            focus_search: false,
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
        if matches!(self.dialog, Dialog::None) {
            if ctx.input_mut(|input| input.consume_shortcut(&FIND)) {
                self.focus_search = true;
            }
            // Open windows close themselves on Esc; without one, Esc closes the composers.
            if ctx.input(|input| input.key_pressed(Key::Escape)) {
                self.composer = None;
                self.list_composer = None;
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
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.line))
                    .inner_margin(Margin::symmetric(12, 14)),
            )
            .show(ui, |ui| self.side_panel_contents(ui));
    }

    fn side_panel_contents(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        brand(ui, p);
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            overline(ui, "Projeler", p);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if quiet_icon(ui, "+", p).on_hover_text("Yeni proje").clicked() {
                    self.dialog = Dialog::NewProject {
                        name: String::new(),
                    };
                }
            });
        });
        ui.add_space(2.0);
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
        let footer = 44.0;
        let list_height = (ui.available_height() - footer).max(48.0);
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), list_height),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_min_height(list_height);
                ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if projects.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            ui.label(RichText::new("Henüz proje yok.").color(p.text_secondary));
                        });
                    }
                    for (id, name, count, active) in projects {
                        self.project_row(ui, id, &name, count, active);
                    }
                });
            },
        );
        let settings = Button::new(RichText::new("Görünüm ve tema").color(p.text_secondary))
            .frame_when_inactive(false)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(vec2(ui.available_width(), 32.0));
        if ui.add(settings).clicked() {
            self.dialog = Dialog::Settings;
        }
    }

    fn project_row(&mut self, ui: &mut egui::Ui, id: u64, name: &str, count: usize, active: bool) {
        let p = self.palette;
        let hover_id = Id::unique(("project-row-hover", id));
        let hovered = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hover_id))
            .unwrap_or(false);
        let row = Frame::new()
            .fill(if active {
                p.sidebar_active
            } else if hovered {
                p.hover
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if active && !p.dark {
                Stroke::new(1.0, p.line)
            } else {
                Stroke::NONE
            })
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 2));
        let response = row
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 28.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 4.0, project_color(id));
                    let name_width = (ui.available_width() - 32.0).max(40.0);
                    let text = if active {
                        RichText::new(name).font(medium(13.0)).color(p.ink)
                    } else {
                        RichText::new(name).size(13.0).color(p.ink)
                    };
                    let button = Button::new(text)
                        .right_text(
                            RichText::new(count.to_string())
                                .size(12.0)
                                .color(p.text_tertiary),
                        )
                        .truncate()
                        .frame(false)
                        .min_size(vec2(name_width, 28.0));
                    let clicked = ui
                        .allocate_ui(vec2(name_width, 28.0), |ui| {
                            ui.set_max_width(name_width);
                            ui.add(button).on_hover_text(name).clicked()
                        })
                        .inner;
                    if clicked {
                        self.open_project(id);
                    }
                    if active || hovered {
                        overflow_menu(ui, p, |ui| {
                            if ui.button("Yeniden adlandır").clicked() {
                                self.dialog = Dialog::RenameProject {
                                    id,
                                    name: name.to_owned(),
                                };
                                ui.close();
                            }
                            ui.separator();
                            if danger_menu_item(ui, "Projeyi sil…", p).clicked() {
                                self.dialog = Dialog::DeleteProject { id };
                                ui.close();
                            }
                        });
                    }
                });
            })
            .response;
        let now_hovered = ui.rect_contains_pointer(response.rect);
        ui.ctx().data_mut(|d| d.insert_temp(hover_id, now_hovered));
    }

    fn open_project(&mut self, id: u64) {
        self.board.active_project_id = Some(id);
        self.composer = None;
        self.list_composer = None;
        self.filter.clear();
    }

    fn board_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        let ground = self
            .board
            .active()
            .map(|project| project.ground)
            .unwrap_or(0);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(p.background(ground))
                    .inner_margin(Margin {
                        left: 24,
                        right: 0,
                        top: 12,
                        bottom: 12,
                    }),
            )
            .show(ui, |ui| {
                let Some(project_id) = self.board.active_project_id else {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                };
                if !self.board.projects.contains_key(&project_id) {
                    empty_state(ui, &mut self.dialog, p);
                    return;
                }
                self.project_header(ui, project_id);
                if let Some((text, _)) = &self.notice {
                    Frame::new()
                        .fill(p.chip)
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.label(RichText::new(text).size(12.0).color(p.ink));
                        });
                    ui.add_space(6.0);
                }
                self.columns(ui, project_id);
            });
    }

    fn project_header(&mut self, ui: &mut egui::Ui, project_id: u64) {
        let p = self.palette;
        let project = &self.board.projects[&project_id];
        let name = project.name.clone();
        let column_count = project.column_order.len();
        let cards = Board::card_count(project);
        let sample = project.sample;
        let current_ground = project.ground;
        let labels = project.labels.clone();
        let mut chosen_ground = None;
        ui.horizontal(|ui| {
            ui.set_height(40.0);
            let title = Button::new(RichText::new(&name).font(semibold(18.0)).color(p.ink))
                .frame(false)
                .truncate();
            if ui.add(title).on_hover_text("Adı değiştir").clicked() {
                self.dialog = Dialog::RenameProject {
                    id: project_id,
                    name: name.clone(),
                };
            }
            ui.label(
                RichText::new(format!("{column_count} liste · {cards} kart"))
                    .size(12.0)
                    .color(p.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(24.0);
                overflow_menu(ui, p, |ui| {
                    if ui.button("Yeniden adlandır").clicked() {
                        self.dialog = Dialog::RenameProject {
                            id: project_id,
                            name: name.clone(),
                        };
                        ui.close();
                    }
                    ui.separator();
                    if danger_menu_item(ui, "Projeyi sil…", p).clicked() {
                        self.dialog = Dialog::DeleteProject { id: project_id };
                        ui.close();
                    }
                });

                let ground_button = outline_button(ui, "Zemin", p);
                egui::Popup::from_toggle_button_response(&ground_button)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .show(|ui| {
                        overline(ui, "Tahta zemini", p);
                        ui.horizontal(|ui| {
                            for index in 0..BACKGROUND_COUNT {
                                if ground_swatch(
                                    ui,
                                    index,
                                    p,
                                    vec2(52.0, 36.0),
                                    index == current_ground,
                                )
                                .clicked()
                                {
                                    chosen_ground = Some(index);
                                }
                            }
                        });
                    });

                let choices = self.filter.choice_count();
                let filter_text = if choices > 0 {
                    format!("Filtre · {choices}")
                } else {
                    "Filtre".to_owned()
                };
                let filter_button = outline_button(ui, &filter_text, p);
                egui::Popup::from_toggle_button_response(&filter_button)
                    .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                    .width(240.0)
                    .show(|ui| self.filter_popup(ui, &labels));

                let search_width = if self.filter.text.is_empty() {
                    200.0
                } else {
                    240.0
                };
                let search = ui.add(
                    TextEdit::singleline(&mut self.filter.text)
                        .id_salt("board-search")
                        .hint_text("Ara  (Ctrl+F)")
                        .desired_width(search_width)
                        .margin(Margin::symmetric(10, 6)),
                );
                if self.focus_search {
                    search.request_focus();
                    self.focus_search = false;
                }
            });
        });
        if let Some(index) = chosen_ground
            && self.board.set_ground(project_id, index)
        {
            self.touch();
        }
        if sample {
            ui.add_space(2.0);
            let mut dismiss = false;
            Frame::new()
                .fill(p.chip)
                .corner_radius(6)
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                "İpucu: Karta tıklayınca ayrıntılar açılır, tutup sürükleyince taşınır.",
                            )
                            .size(12.0)
                            .color(p.text_secondary),
                        );
                        dismiss = ui
                            .add(
                                Button::new(
                                    RichText::new("Anladım")
                                        .font(medium(12.0))
                                        .underline()
                                        .color(p.ink),
                                )
                                .frame(false),
                            )
                            .clicked();
                    });
                });
            if dismiss && self.board.dismiss_sample(project_id) {
                self.touch();
            }
        }
        ui.add_space(12.0);
    }

    fn filter_popup(&mut self, ui: &mut egui::Ui, labels: &[Label]) {
        let p = self.palette;
        ui.set_width(240.0);
        overline(ui, "Etiket", p);
        for label in labels {
            ui.horizontal(|ui| {
                let mut on = self.filter.labels.contains(&label.id);
                let was = on;
                ui.checkbox(&mut on, "");
                if label_chip(ui, label, p, false, None, Sense::click()).clicked() {
                    on = !on;
                }
                if on != was {
                    if on {
                        self.filter.labels.push(label.id);
                    } else {
                        self.filter.labels.retain(|id| *id != label.id);
                    }
                }
            });
        }
        ui.add_space(4.0);
        overline(ui, "Son tarih", p);
        let due = &mut self.filter.due;
        ui.radio_value(due, None, "Hepsi");
        ui.radio_value(due, Some(DueState::Overdue), "Gecikenler");
        ui.radio_value(due, Some(DueState::Soon), "Bugün ya da yarın");
        ui.radio_value(due, Some(DueState::Done), "Tamamlananlar");
        ui.add_space(4.0);
        if self.filter.is_active()
            && quiet_button(ui, "Filtreyi temizle", p.text_secondary).clicked()
        {
            self.filter.clear();
        }
    }

    fn columns(&mut self, ui: &mut egui::Ui, project_id: u64) {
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
        ScrollArea::horizontal()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    for column in &views {
                        self.column_ui(ui, column, &labels, height, &mut actions);
                    }
                    self.add_list_ui(ui, project_id, views.len());
                    ui.add_space(8.0);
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
            .inner_margin(Margin {
                left: 8,
                right: 8,
                top: 4,
                bottom: 6,
            });
        ui.allocate_ui_with_layout(
            vec2(LIST_WIDTH, height),
            Layout::top_down(Align::Min),
            |ui| {
                let list = frame.show(ui, |ui| {
                    ui.set_width(LIST_INNER);
                    ui.horizontal(|ui| {
                        ui.set_width(LIST_INNER);
                        ui.set_min_height(36.0);
                        ui.add_space(4.0);
                        let title = Button::new(
                            RichText::new(&column.title)
                                .font(semibold(13.0))
                                .color(p.ink),
                        )
                        .frame(false)
                        .truncate();
                        if ui.add(title).on_hover_text("Adı değiştir").clicked() {
                            actions
                                .push(BoardAction::RenameColumn(column.id, column.title.clone()));
                        }
                        count_pill(
                            ui,
                            &column.cards.len().to_string(),
                            p.text_secondary,
                            crate::theme::mix(p.column, p.ink, 0.07),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            overflow_menu(ui, p, |ui| {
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
                                if column.can_delete
                                    && danger_menu_item(ui, "Listeyi sil…", p).clicked()
                                {
                                    actions.push(BoardAction::DeleteColumn(column.id));
                                    ui.close();
                                }
                            });
                        });
                    });
                    let composer_open = self
                        .composer
                        .as_ref()
                        .is_some_and(|composer| composer.column_id == column.id);
                    let footer = if composer_open { 92.0 } else { 40.0 };
                    let list_max = (ui.available_height() - footer).max(60.0);
                    ui.scope(|ui| {
                        ui.set_width(LIST_INNER);
                        ui.set_min_height(if column.cards.is_empty() { 24.0 } else { 2.0 });
                        ScrollArea::vertical()
                            .id_salt(("cards", column.id))
                            .max_height(list_max)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 8.0;
                                ui.add_space(2.0);
                                for (index, card) in column.cards.iter().enumerate() {
                                    let dim = self.filter.is_active()
                                        && !self.filter.matches(card, self.today);
                                    ui.scope(|ui| {
                                        if dim {
                                            ui.multiply_opacity(0.3);
                                        }
                                        self.card_ui(ui, card, index, column, labels, actions);
                                    });
                                }
                            });
                    });
                    ui.add_space(2.0);
                    self.composer_ui(ui, column.id);
                });
                // Anywhere else in the list counts as "drop at the end". A card that
                // took the drop has already claimed the payload.
                let response = list.response;
                if response.dnd_hover_payload::<CardDrag>().is_some() {
                    ui.painter().rect_stroke(
                        response.rect,
                        12.0,
                        Stroke::new(1.5, p.line_strong),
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
        let drag_id = Id::unique(("card", card.id));
        let hover_id = drag_id.with("hover");
        let hovered = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hover_id))
            .unwrap_or(false);
        let lifted = ui.ctx().is_being_dragged(drag_id);
        let (offset, blur, alpha) = match (lifted, hovered) {
            (true, _) => (8, 24, if p.dark { 150 } else { 40 }),
            (false, true) => (2, 6, if p.dark { 110 } else { 18 }),
            _ => (1, 2, if p.dark { 90 } else { 10 }),
        };
        let frame = Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(
                1.0,
                if hovered { p.line_strong } else { p.line },
            ))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(12, 10))
            .shadow(egui::Shadow {
                offset: [0, offset],
                blur,
                spread: 0,
                color: Color32::from_black_alpha(alpha),
            });
        // The frame sits inside the drag source so the card keeps its look while it moves.
        let response = ui
            .dnd_drag_source(drag_id, CardDrag { card_id: card.id }, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 6.0;
                    if let Some(color) = card.cover {
                        let (rect, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
                        let band = Rect::from_min_max(
                            pos2(rect.min.x - 12.0, rect.min.y - 10.0),
                            pos2(rect.max.x + 12.0, rect.max.y),
                        );
                        ui.painter()
                            .rect_filled(band, top_rounded(8), p.cover(color));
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
                                label_chip(ui, label, p, false, None, Sense::hover());
                            }
                        });
                    }
                    ui.label(RichText::new(&card.title).size(14.0).color(p.ink));
                    if has_badges(card) {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(10.0, 4.0);
                            card_badges(ui, card, self.today, p);
                        });
                    }
                });
            })
            .response;
        ui.ctx()
            .data_mut(|d| d.insert_temp(hover_id, response.hovered()));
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
                .hline(response.rect.x_range(), y, Stroke::new(2.0, p.focus));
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
            let add = Button::new(RichText::new("+  Kart ekle").color(p.text_secondary))
                .frame_when_inactive(false)
                .stroke(Stroke::NONE)
                .min_size(vec2(ui.available_width(), 32.0))
                .corner_radius(6);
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
                .hint_text("Bu kart için bir başlık gir…")
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 8));
            let response = ui.add(edit);
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            if response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                submit = true;
            }
            ui.horizontal(|ui| {
                submit |= accent_button(ui, "Kart ekle", p).clicked();
                cancel = quiet_button(ui, "Vazgeç", p.text_secondary).clicked();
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

    /// The outlined box after the last list.
    fn add_list_ui(&mut self, ui: &mut egui::Ui, project_id: u64, count: usize) {
        let p = self.palette;
        let open = self.list_composer.is_some();
        let mut submit = false;
        let mut cancel = false;
        ui.allocate_ui_with_layout(
            vec2(LIST_WIDTH, 120.0),
            Layout::top_down(Align::Min),
            |ui| {
                Frame::new()
                    .fill(if open { p.column } else { Color32::TRANSPARENT })
                    .stroke(if open {
                        Stroke::NONE
                    } else {
                        Stroke::new(1.0, p.line_strong)
                    })
                    .corner_radius(12)
                    .inner_margin(Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width(LIST_WIDTH - 12.0);
                        match &mut self.list_composer {
                            None => {
                                let button = Button::new(
                                    RichText::new("+  Liste ekle").color(p.text_secondary),
                                )
                                .frame_when_inactive(false)
                                .stroke(Stroke::NONE)
                                .corner_radius(8)
                                .min_size(vec2(LIST_WIDTH - 12.0, 32.0));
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
                                    && ui.input(|input| input.key_pressed(Key::Enter))
                                {
                                    submit = true;
                                }
                                ui.horizontal(|ui| {
                                    submit |= accent_button(ui, "Liste ekle", p).clicked();
                                    cancel = quiet_button(ui, "Vazgeç", p.text_secondary).clicked();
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
                    self.filter.clear();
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
                            self.filter.clear();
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
        let folder = self
            .path
            .parent()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        let response = egui::Modal::new(Id::unique("settings"))
            .frame(modal_frame(p, 24))
            .show(ctx, |ui| {
                ui.set_width(492.0);
                ui.label(RichText::new("Görünüm").font(semibold(18.0)).color(p.ink));
                ui.label(
                    RichText::new("Seçtiğin tema bu bilgisayarda kalır.")
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(10.0);
                egui::Grid::new("themes")
                    .num_columns(2)
                    .spacing(vec2(12.0, 12.0))
                    .show(ui, |ui| {
                        for (index, theme) in ThemeId::ALL.into_iter().enumerate() {
                            if theme_choice(ui, p, theme, theme == current, 240.0).clicked() {
                                chosen = Some(theme);
                            }
                            if index % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(14.0);
                ui.label(
                    RichText::new(format!("Kartlar bu bilgisayarda kalır: {folder}"))
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(6.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if accent_button(ui, "Kapat", p).clicked() {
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

pub(crate) struct ColumnView {
    id: u64,
    title: String,
    index: usize,
    cards: Vec<Card>,
    can_move_left: bool,
    can_move_right: bool,
    can_delete: bool,
}

/// A steady color per project, used for the small dot in the sidebar.
fn project_color(id: u64) -> Color32 {
    label_color((id % 10) as u8)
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
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(17.0)).color(p.ink));
            if !description.is_empty() {
                ui.label(
                    RichText::new(description)
                        .size(13.0)
                        .color(p.text_secondary),
                );
            }
            ui.add_space(6.0);
            overline(ui, label, p);
            let response = ui.add(
                TextEdit::singleline(value)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY)
                    .margin(Margin::symmetric(10, 8)),
            );
            if ui.memory(|memory| memory.focused().is_none()) {
                response.request_focus();
            }
            let submit = ui.input(|input| input.key_pressed(Key::Enter));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if (accent_button(ui, confirm, p).clicked() || submit) && !value.trim().is_empty() {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, "Vazgeç", p.text_secondary).clicked() {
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
        .frame(modal_frame(p, 24))
        .show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new(title).font(semibold(17.0)).color(p.ink));
            ui.label(
                RichText::new(description)
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if danger_button(ui, confirm, p).clicked() {
                    outcome = Outcome::Confirm;
                }
                if quiet_button(ui, "Vazgeç", p.text_secondary).clicked() {
                    outcome = Outcome::Close;
                }
            });
        });
    if matches!(outcome, Outcome::Open) && response.should_close() {
        outcome = Outcome::Close;
    }
    outcome
}

fn empty_state(ui: &mut egui::Ui, dialog: &mut Dialog, p: Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(120.0);
        ui.label(
            RichText::new("İlk projeni aç")
                .font(semibold(22.0))
                .color(p.ink),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new("Her proje üç listeyle başlar: Yapılacak, Sürüyor ve Bitti.")
                .color(p.text_secondary),
        );
        ui.add_space(14.0);
        if accent_button(ui, "Proje oluştur", p).clicked() {
            *dialog = Dialog::NewProject {
                name: String::new(),
            };
        }
    });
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
    let (rect, response) = ui.allocate_exact_size(vec2(width, 132.0), Sense::click());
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
        egui::CornerRadius {
            nw: 10,
            ne: 0,
            sw: 0,
            se: 0,
        },
        sample.sidebar,
    );
    painter.vline(side.right(), side.y_range(), Stroke::new(1.0, sample.line));
    for (row, width_bar) in [(0.0, 28.0), (12.0, 22.0), (24.0, 30.0)] {
        painter.rect_filled(
            Rect::from_min_size(side.min + vec2(10.0, 16.0 + row), vec2(width_bar, 5.0)),
            2.0,
            sample.text_tertiary,
        );
    }
    for column in 0..3 {
        let list = Rect::from_min_size(
            preview.min + vec2(64.0 + column as f32 * 56.0, 12.0),
            vec2(48.0, 56.0),
        );
        painter.rect_filled(list, 5.0, sample.column);
        for card in 0..(3 - column) {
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
        egui::CornerRadius {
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
        pos2(rect.left() + 12.0, footer.top() + 10.0),
        egui::Align2::LEFT_TOP,
        theme.label(),
        semibold(13.0),
        active.ink,
    );
    painter.text(
        pos2(rect.left() + 12.0, footer.top() + 30.0),
        egui::Align2::LEFT_TOP,
        theme.blurb(),
        egui::FontId::proportional(11.0),
        active.text_secondary,
    );
    if selected {
        let tick = pos2(rect.right() - 18.0, footer.center().y);
        painter.circle_filled(tick, 8.0, active.accent);
        painter.text(
            tick,
            egui::Align2::CENTER_CENTER,
            "✔",
            egui::FontId::proportional(10.0),
            active.on_accent,
        );
    }
    response
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            "inter",
            include_bytes!("../assets/Inter-Regular.ttf").as_slice(),
        ),
        (
            "inter-medium",
            include_bytes!("../assets/Inter-Medium.ttf").as_slice(),
        ),
        (
            "inter-semibold",
            include_bytes!("../assets/Inter-SemiBold.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let proportional = fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .expect("proportional family");
    proportional.insert(0, "inter".to_owned());
    // Icons such as 🕒 and ☑ fall back to egui's built-in emoji fonts.
    let fallbacks: Vec<String> = fonts.families[&FontFamily::Proportional]
        .iter()
        .skip(1)
        .cloned()
        .collect();
    for (family, face) in [("semibold", "inter-semibold"), ("medium", "inter-medium")] {
        let mut stack = vec![face.to_owned()];
        stack.extend(fallbacks.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family.into()), stack);
    }
    ctx.set_fonts(fonts);
}
