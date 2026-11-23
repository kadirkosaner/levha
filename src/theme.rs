use eframe::egui::{self, Color32, CornerRadius, Stroke, vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    #[default]
    Kagit,
    Gece,
    Deniz,
    Zeytin,
    Lavanta,
    Gul,
    Kontrast,
    Lacivert,
    Orman,
    Grafit,
}

impl ThemeId {
    pub const ALL: [ThemeId; 10] = [
        ThemeId::Kagit,
        ThemeId::Deniz,
        ThemeId::Zeytin,
        ThemeId::Lavanta,
        ThemeId::Gul,
        ThemeId::Kontrast,
        ThemeId::Gece,
        ThemeId::Lacivert,
        ThemeId::Orman,
        ThemeId::Grafit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeId::Kagit => "Kağıt",
            ThemeId::Gece => "Gece",
            ThemeId::Deniz => "Deniz",
            ThemeId::Zeytin => "Zeytin",
            ThemeId::Lavanta => "Lavanta",
            ThemeId::Gul => "Gül",
            ThemeId::Kontrast => "Kontrast",
            ThemeId::Lacivert => "Lacivert",
            ThemeId::Orman => "Orman",
            ThemeId::Grafit => "Grafit",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            ThemeId::Kagit => "Sıcak kâğıt",
            ThemeId::Gece => "Koyu mod",
            ThemeId::Deniz => "Serin mavi",
            ThemeId::Zeytin => "Yumuşak yeşil",
            ThemeId::Lavanta => "Açık mor",
            ThemeId::Gul => "Pembe tonlar",
            ThemeId::Kontrast => "Keskin, okunaklı",
            ThemeId::Lacivert => "Koyu mavi",
            ThemeId::Orman => "Koyu yeşil",
            ThemeId::Grafit => "Koyu gri",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemeId::Kagit => Palette {
                paper: rgb(243, 239, 230),
                ink: rgb(48, 40, 32),
                muted: rgb(120, 104, 88),
                card: rgb(255, 253, 248),
                field: rgb(255, 253, 248),
                column: rgb(232, 225, 212),
                sidebar: rgb(43, 36, 30),
                sidebar_text: rgb(244, 236, 224),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                accent: rgb(184, 92, 56),
                line: rgb(214, 204, 188),
                banner: rgb(243, 228, 206),
                hover: rgb(255, 246, 236),
                pressed: rgb(236, 214, 196),
                tones: [
                    rgb(196, 106, 58),
                    rgb(196, 146, 58),
                    rgb(95, 143, 98),
                    rgb(61, 109, 140),
                    rgb(122, 98, 73),
                ],
                dark: false,
            },
            ThemeId::Gece => Palette {
                paper: rgb(27, 26, 24),
                ink: rgb(242, 234, 222),
                muted: rgb(186, 174, 158),
                card: rgb(58, 53, 48),
                field: rgb(22, 20, 18),
                column: rgb(40, 37, 34),
                sidebar: rgb(16, 15, 14),
                sidebar_text: rgb(242, 234, 222),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                accent: rgb(224, 132, 84),
                line: rgb(98, 88, 76),
                banner: rgb(78, 56, 40),
                hover: rgb(72, 66, 58),
                pressed: rgb(90, 74, 60),
                tones: [
                    rgb(224, 138, 82),
                    rgb(226, 181, 106),
                    rgb(143, 175, 134),
                    rgb(126, 170, 198),
                    rgb(196, 160, 120),
                ],
                dark: true,
            },
            ThemeId::Deniz => Palette {
                paper: rgb(232, 238, 244),
                ink: rgb(24, 40, 54),
                muted: rgb(86, 108, 126),
                card: rgb(248, 251, 253),
                field: rgb(248, 251, 253),
                column: rgb(214, 224, 232),
                sidebar: rgb(22, 42, 60),
                sidebar_text: rgb(228, 238, 246),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                accent: rgb(28, 122, 158),
                line: rgb(186, 202, 214),
                banner: rgb(206, 228, 234),
                hover: rgb(226, 240, 246),
                pressed: rgb(198, 220, 230),
                tones: [
                    rgb(28, 122, 158),
                    rgb(64, 150, 138),
                    rgb(196, 140, 70),
                    rgb(86, 108, 176),
                    rgb(120, 92, 84),
                ],
                dark: false,
            },
            ThemeId::Zeytin => Palette {
                paper: rgb(236, 234, 220),
                ink: rgb(40, 44, 28),
                muted: rgb(104, 108, 82),
                card: rgb(250, 249, 240),
                field: rgb(250, 249, 240),
                column: rgb(220, 218, 198),
                sidebar: rgb(36, 42, 26),
                sidebar_text: rgb(236, 234, 214),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                accent: rgb(108, 122, 46),
                line: rgb(196, 194, 170),
                banner: rgb(224, 222, 186),
                hover: rgb(242, 240, 216),
                pressed: rgb(210, 208, 170),
                tones: [
                    rgb(108, 122, 46),
                    rgb(176, 140, 52),
                    rgb(70, 122, 86),
                    rgb(90, 110, 70),
                    rgb(140, 96, 58),
                ],
                dark: false,
            },
            ThemeId::Lavanta => Palette {
                paper: rgb(238, 234, 246),
                ink: rgb(40, 34, 58),
                muted: rgb(108, 98, 130),
                card: rgb(252, 250, 255),
                field: rgb(252, 250, 255),
                column: rgb(224, 218, 238),
                sidebar: rgb(44, 36, 66),
                sidebar_text: rgb(238, 232, 250),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                accent: rgb(118, 84, 190),
                line: rgb(206, 198, 226),
                banner: rgb(226, 216, 246),
                hover: rgb(244, 238, 254),
                pressed: rgb(216, 204, 240),
                tones: [
                    rgb(118, 84, 190),
                    rgb(190, 96, 150),
                    rgb(70, 130, 180),
                    rgb(90, 150, 120),
                    rgb(180, 140, 70),
                ],
                dark: false,
            },
            ThemeId::Gul => Palette {
                paper: rgb(246, 236, 236),
                ink: rgb(58, 32, 36),
                muted: rgb(128, 96, 100),
                card: rgb(255, 251, 251),
                field: rgb(255, 251, 251),
                column: rgb(236, 220, 221),
                sidebar: rgb(62, 30, 38),
                sidebar_text: rgb(250, 234, 236),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                accent: rgb(186, 64, 88),
                line: rgb(226, 204, 206),
                banner: rgb(246, 218, 222),
                hover: rgb(255, 240, 242),
                pressed: rgb(240, 210, 214),
                tones: [
                    rgb(186, 64, 88),
                    rgb(214, 130, 80),
                    rgb(150, 100, 160),
                    rgb(80, 140, 130),
                    rgb(110, 110, 160),
                ],
                dark: false,
            },
            ThemeId::Kontrast => Palette {
                paper: rgb(255, 255, 255),
                ink: rgb(0, 0, 0),
                muted: rgb(64, 64, 64),
                card: rgb(255, 255, 255),
                field: rgb(255, 255, 255),
                column: rgb(232, 232, 232),
                sidebar: rgb(0, 0, 0),
                sidebar_text: rgb(255, 255, 255),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 48),
                accent: rgb(0, 82, 204),
                line: rgb(96, 96, 96),
                banner: rgb(220, 232, 255),
                hover: rgb(230, 240, 255),
                pressed: rgb(200, 220, 255),
                tones: [
                    rgb(0, 82, 204),
                    rgb(180, 60, 0),
                    rgb(0, 120, 60),
                    rgb(150, 0, 120),
                    rgb(80, 80, 80),
                ],
                dark: false,
            },
            ThemeId::Lacivert => Palette {
                paper: rgb(16, 24, 38),
                ink: rgb(226, 234, 246),
                muted: rgb(150, 166, 190),
                card: rgb(36, 48, 68),
                field: rgb(12, 18, 30),
                column: rgb(24, 34, 52),
                sidebar: rgb(10, 16, 28),
                sidebar_text: rgb(226, 234, 246),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                accent: rgb(88, 150, 240),
                line: rgb(60, 76, 102),
                banner: rgb(30, 56, 96),
                hover: rgb(46, 62, 88),
                pressed: rgb(54, 76, 112),
                tones: [
                    rgb(88, 150, 240),
                    rgb(110, 200, 190),
                    rgb(230, 180, 90),
                    rgb(200, 120, 200),
                    rgb(150, 170, 200),
                ],
                dark: true,
            },
            ThemeId::Orman => Palette {
                paper: rgb(20, 28, 22),
                ink: rgb(226, 238, 226),
                muted: rgb(156, 178, 158),
                card: rgb(42, 56, 46),
                field: rgb(14, 20, 16),
                column: rgb(29, 39, 32),
                sidebar: rgb(12, 18, 14),
                sidebar_text: rgb(226, 238, 226),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                accent: rgb(110, 184, 120),
                line: rgb(66, 86, 70),
                banner: rgb(40, 70, 48),
                hover: rgb(52, 70, 56),
                pressed: rgb(62, 86, 66),
                tones: [
                    rgb(110, 184, 120),
                    rgb(210, 180, 90),
                    rgb(120, 170, 200),
                    rgb(200, 130, 100),
                    rgb(160, 150, 120),
                ],
                dark: true,
            },
            ThemeId::Grafit => Palette {
                paper: rgb(29, 33, 37),
                ink: rgb(222, 228, 234),
                muted: rgb(159, 173, 188),
                card: rgb(44, 50, 56),
                field: rgb(22, 25, 28),
                column: rgb(16, 18, 20),
                sidebar: rgb(18, 20, 23),
                sidebar_text: rgb(222, 228, 234),
                sidebar_active: Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                accent: rgb(87, 157, 255),
                line: rgb(62, 68, 76),
                banner: rgb(28, 43, 65),
                hover: rgb(54, 60, 68),
                pressed: rgb(62, 72, 86),
                tones: [
                    rgb(87, 157, 255),
                    rgb(75, 206, 151),
                    rgb(245, 205, 71),
                    rgb(248, 113, 104),
                    rgb(159, 143, 239),
                ],
                dark: true,
            },
        }
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub paper: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub card: Color32,
    pub field: Color32,
    pub column: Color32,
    pub sidebar: Color32,
    pub sidebar_text: Color32,
    pub sidebar_active: Color32,
    pub accent: Color32,
    pub line: Color32,
    pub banner: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub tones: [Color32; 5],
    pub dark: bool,
}

impl Palette {
    pub fn apply(self, ctx: &egui::Context) {
        let preference = if self.dark {
            egui::ThemePreference::Dark
        } else {
            egui::ThemePreference::Light
        };
        ctx.set_theme(preference);
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.style_mut_of(theme, |style| {
                let visuals = &mut style.visuals;
                visuals.window_fill = self.card;
                visuals.panel_fill = self.paper;
                visuals.extreme_bg_color = self.field;
                visuals.text_edit_bg_color = Some(self.field);
                visuals.faint_bg_color = self.column;
                visuals.code_bg_color = self.column;
                visuals.widgets.noninteractive.bg_fill = self.paper;
                visuals.widgets.noninteractive.fg_stroke.color = self.ink;
                visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.line);
                visuals.widgets.inactive.weak_bg_fill = self.card;
                visuals.widgets.inactive.fg_stroke.color = self.ink;
                visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.line);
                visuals.widgets.hovered.weak_bg_fill = self.hover;
                visuals.widgets.hovered.fg_stroke.color = self.ink;
                visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent);
                visuals.widgets.active.weak_bg_fill = self.pressed;
                visuals.widgets.active.fg_stroke.color = self.ink;
                visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent);
                visuals.widgets.open.weak_bg_fill = self.pressed;
                visuals.widgets.open.fg_stroke.color = self.ink;
                visuals.selection.bg_fill = self.accent;
                visuals.selection.stroke.color = self.card;
                visuals.hyperlink_color = self.accent;
                visuals.window_corner_radius = CornerRadius::same(12);
                visuals.window_stroke = Stroke::new(1.0, self.line);
                style.spacing.item_spacing = vec2(8.0, 8.0);
                style.spacing.button_padding = vec2(10.0, 6.0);
                // Selectable text would grab the pointer, so dragging a card by its
                // title would select the title instead of moving the card.
                style.interaction.selectable_labels = false;
            });
        }
    }
}

/// Label and cover colors, in the order stored on disk.
pub const LABEL_COLORS: [(&str, Color32); crate::model::COLOR_COUNT as usize] = [
    ("Yeşil", rgb(31, 145, 96)),
    ("Sarı", rgb(226, 178, 20)),
    ("Turuncu", rgb(230, 118, 36)),
    ("Kırmızı", rgb(207, 58, 58)),
    ("Mor", rgb(132, 88, 200)),
    ("Mavi", rgb(30, 108, 210)),
    ("Turkuaz", rgb(18, 146, 166)),
    ("Limon", rgb(122, 170, 40)),
    ("Pembe", rgb(204, 74, 148)),
    ("Gri", rgb(104, 112, 124)),
];

pub fn label_color(index: u8) -> Color32 {
    LABEL_COLORS[(index as usize).min(LABEL_COLORS.len() - 1)].1
}

/// Dark ink on light colors, white on dark ones.
pub fn text_on(fill: Color32) -> Color32 {
    let [r, g, b, _] = fill.to_array();
    let luma = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
    if luma > 160.0 {
        rgb(29, 28, 24)
    } else {
        Color32::WHITE
    }
}

/// Board backgrounds: a name and the two ends of a diagonal gradient.
/// Index 0 means the theme's own paper color.
pub const BACKGROUNDS: [(&str, Color32, Color32); crate::model::BACKGROUND_COUNT as usize] = [
    ("Tema", Color32::TRANSPARENT, Color32::TRANSPARENT),
    ("Okyanus", rgb(0, 92, 160), rgb(38, 168, 200)),
    ("Gün batımı", rgb(196, 70, 70), rgb(240, 170, 80)),
    ("Orman", rgb(24, 96, 62), rgb(104, 160, 84)),
    ("Lavanta", rgb(98, 70, 176), rgb(206, 128, 190)),
    ("Gece", rgb(18, 26, 56), rgb(70, 42, 110)),
    ("Şeftali", rgb(206, 100, 84), rgb(242, 196, 140)),
    ("Grafit", rgb(52, 58, 68), rgb(98, 108, 122)),
    ("Nane", rgb(20, 128, 112), rgb(120, 200, 160)),
];

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_has_its_own_name_and_four_are_dark() {
        let mut names = Vec::new();
        for theme in ThemeId::ALL {
            names.push(theme.label());
        }
        let dark: Vec<_> = ThemeId::ALL
            .into_iter()
            .filter(|theme| theme.palette().dark)
            .collect();
        assert_eq!(
            dark,
            [
                ThemeId::Gece,
                ThemeId::Lacivert,
                ThemeId::Orman,
                ThemeId::Grafit
            ]
        );
        names.sort();
        names.dedup();
        assert_eq!(names.len(), ThemeId::ALL.len());
    }

    #[test]
    fn light_label_colors_get_dark_text() {
        assert_eq!(text_on(label_color(1)), rgb(29, 28, 24));
        assert_eq!(text_on(label_color(3)), Color32::WHITE);
    }
}
