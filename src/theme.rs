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
}

impl ThemeId {
    pub const ALL: [ThemeId; 4] = [
        ThemeId::Kagit,
        ThemeId::Gece,
        ThemeId::Deniz,
        ThemeId::Zeytin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeId::Kagit => "Kağıt",
            ThemeId::Gece => "Gece",
            ThemeId::Deniz => "Deniz",
            ThemeId::Zeytin => "Zeytin",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            ThemeId::Kagit => "Sıcak kâğıt",
            ThemeId::Gece => "Koyu mod",
            ThemeId::Deniz => "Serin mavi",
            ThemeId::Zeytin => "Yumuşak yeşil",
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
            });
        }
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_has_its_own_name_and_gece_is_dark() {
        let mut names = Vec::new();
        for theme in ThemeId::ALL {
            names.push(theme.label());
            let palette = theme.palette();
            assert_eq!(palette.dark, theme == ThemeId::Gece);
        }
        names.sort();
        names.dedup();
        assert_eq!(names.len(), ThemeId::ALL.len());
    }
}
