use eframe::egui::{self, Color32, CornerRadius, Stroke, vec2};
use serde::{Deserialize, Serialize};

/// Four quiet themes. The interface itself is neutral; color is kept for
/// meaning: label dots, late and finished due dates.
///
/// Files from earlier versions still load: the Turkish names of these four
/// (acik, kum, koyu, grafit) and each of the ten older themes map to the
/// closest one here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    #[default]
    #[serde(alias = "acik", alias = "deniz", alias = "lavanta", alias = "kontrast")]
    Light,
    #[serde(alias = "kum", alias = "kagit", alias = "zeytin", alias = "gul")]
    Sand,
    #[serde(alias = "koyu", alias = "lacivert", alias = "orman")]
    Dark,
    #[serde(alias = "grafit", alias = "gece")]
    Graphite,
}

impl ThemeId {
    pub const ALL: [ThemeId; 4] = [
        ThemeId::Light,
        ThemeId::Sand,
        ThemeId::Dark,
        ThemeId::Graphite,
    ];

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|theme| *theme == self)
            .unwrap_or(0)
    }

    pub fn label(self) -> &'static str {
        crate::i18n::t().theme_names[self.index()]
    }

    pub fn blurb(self) -> &'static str {
        crate::i18n::t().theme_blurbs[self.index()]
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemeId::Light => Palette {
                board: rgb(250, 250, 250),
                sidebar: rgb(244, 244, 245),
                column: rgb(241, 241, 242),
                card: rgb(255, 255, 255),
                raised: rgb(255, 255, 255),
                chip: rgb(239, 239, 241),
                field: rgb(255, 255, 255),
                ink: rgb(24, 24, 27),
                text_secondary: rgb(95, 95, 104),
                text_tertiary: rgb(122, 122, 130),
                line: rgb(228, 228, 231),
                line_strong: rgb(209, 209, 214),
                accent: rgb(24, 24, 27),
                on_accent: rgb(255, 255, 255),
                focus: rgb(59, 130, 246),
                sidebar_active: rgb(255, 255, 255),
                hover: Color32::from_black_alpha(13),
                danger: rgb(185, 28, 28),
                danger_bg: rgb(254, 242, 242),
                warning: rgb(161, 98, 7),
                warning_bg: rgb(254, 249, 231),
                success: rgb(21, 128, 61),
                backgrounds: [
                    rgb(250, 250, 250),
                    rgb(238, 238, 235),
                    rgb(237, 240, 243),
                    rgb(246, 242, 234),
                ],
                cover_alpha: 0.32,
                dark: false,
            },
            ThemeId::Sand => Palette {
                board: rgb(247, 246, 243),
                sidebar: rgb(241, 239, 234),
                column: rgb(239, 237, 232),
                card: rgb(255, 255, 255),
                raised: rgb(255, 255, 255),
                chip: rgb(241, 239, 234),
                field: rgb(255, 255, 255),
                ink: rgb(28, 26, 23),
                text_secondary: rgb(102, 97, 90),
                text_tertiary: rgb(126, 120, 111),
                line: rgb(230, 226, 218),
                line_strong: rgb(211, 206, 196),
                accent: rgb(28, 26, 23),
                on_accent: rgb(255, 255, 255),
                focus: rgb(59, 130, 246),
                sidebar_active: rgb(255, 255, 255),
                hover: Color32::from_rgba_unmultiplied(28, 26, 23, 13),
                danger: rgb(180, 50, 31),
                danger_bg: rgb(251, 239, 236),
                warning: rgb(154, 103, 0),
                warning_bg: rgb(251, 245, 230),
                success: rgb(47, 122, 74),
                backgrounds: [
                    rgb(247, 246, 243),
                    rgb(236, 234, 229),
                    rgb(236, 238, 239),
                    rgb(243, 238, 228),
                ],
                cover_alpha: 0.32,
                dark: false,
            },
            ThemeId::Dark => Palette {
                board: rgb(15, 15, 16),
                sidebar: rgb(11, 11, 12),
                column: rgb(22, 22, 24),
                card: rgb(29, 29, 32),
                raised: rgb(34, 34, 38),
                chip: rgb(38, 38, 42),
                field: rgb(18, 18, 20),
                ink: rgb(237, 237, 239),
                text_secondary: rgb(161, 161, 170),
                text_tertiary: rgb(131, 131, 141),
                line: rgb(42, 42, 46),
                line_strong: rgb(58, 58, 64),
                accent: rgb(237, 237, 239),
                on_accent: rgb(17, 17, 19),
                focus: rgb(96, 165, 250),
                sidebar_active: Color32::from_white_alpha(15),
                hover: Color32::from_white_alpha(15),
                danger: rgb(248, 113, 113),
                danger_bg: rgb(58, 32, 32),
                warning: rgb(251, 191, 36),
                warning_bg: rgb(51, 42, 20),
                success: rgb(74, 222, 128),
                backgrounds: [
                    rgb(15, 15, 16),
                    rgb(20, 20, 20),
                    rgb(16, 19, 26),
                    rgb(21, 19, 15),
                ],
                cover_alpha: 0.45,
                dark: true,
            },
            ThemeId::Graphite => Palette {
                board: rgb(21, 20, 18),
                sidebar: rgb(17, 16, 14),
                column: rgb(28, 27, 25),
                card: rgb(36, 35, 32),
                raised: rgb(41, 40, 37),
                chip: rgb(45, 44, 41),
                field: rgb(24, 23, 21),
                ink: rgb(236, 234, 230),
                text_secondary: rgb(168, 163, 155),
                text_tertiary: rgb(142, 137, 129),
                line: rgb(48, 46, 42),
                line_strong: rgb(64, 61, 56),
                accent: rgb(236, 234, 230),
                on_accent: rgb(21, 20, 18),
                focus: rgb(122, 176, 245),
                sidebar_active: Color32::from_white_alpha(15),
                hover: Color32::from_white_alpha(15),
                danger: rgb(240, 128, 110),
                danger_bg: rgb(58, 38, 34),
                warning: rgb(232, 182, 76),
                warning_bg: rgb(53, 45, 28),
                success: rgb(108, 203, 139),
                backgrounds: [
                    rgb(21, 20, 18),
                    rgb(24, 23, 21),
                    rgb(19, 21, 26),
                    rgb(26, 23, 18),
                ],
                cover_alpha: 0.45,
                dark: true,
            },
        }
    }
}

/// Color roles every theme fills in. Accent is the ink itself, so buttons are
/// black on light themes and white on dark ones.
#[derive(Clone, Copy)]
pub struct Palette {
    pub board: Color32,
    pub sidebar: Color32,
    pub column: Color32,
    pub card: Color32,
    /// Windows and popovers.
    pub raised: Color32,
    /// Label chips, count pills, quiet buttons.
    pub chip: Color32,
    /// Text fields.
    pub field: Color32,
    pub ink: Color32,
    /// At least 4.5:1 against the board.
    pub text_secondary: Color32,
    /// Hints only.
    pub text_tertiary: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub focus: Color32,
    pub sidebar_active: Color32,
    pub hover: Color32,
    pub danger: Color32,
    pub danger_bg: Color32,
    pub warning: Color32,
    pub warning_bg: Color32,
    pub success: Color32,
    /// Board grounds: Plain, Stone, Mist, Paper.
    pub backgrounds: [Color32; crate::model::BACKGROUND_COUNT as usize],
    /// How strongly a cover color shows over the card.
    pub cover_alpha: f32,
    pub dark: bool,
}

impl Palette {
    pub fn background(&self, index: u8) -> Color32 {
        self.backgrounds[(index as usize).min(self.backgrounds.len() - 1)]
    }

    /// A cover band: the label color softened toward the card.
    pub fn cover(&self, color: u8) -> Color32 {
        mix(self.card, label_color(color), self.cover_alpha)
    }

    pub fn apply(self, ctx: &egui::Context) {
        let preference = if self.dark {
            egui::ThemePreference::Dark
        } else {
            egui::ThemePreference::Light
        };
        ctx.set_theme(preference);
        // The window's own title bar follows too (dark on Windows 10 and 11
        // instead of a white strip above a dark board).
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if self.dark {
            egui::SystemTheme::Dark
        } else {
            egui::SystemTheme::Light
        }));
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.style_mut_of(theme, |style| {
                let visuals = &mut style.visuals;
                visuals.window_fill = self.raised;
                visuals.panel_fill = self.board;
                visuals.extreme_bg_color = self.field;
                visuals.text_edit_bg_color = Some(self.field);
                visuals.faint_bg_color = self.column;
                visuals.code.bg_color = self.column;
                visuals.override_text_color = None;
                visuals.widgets.noninteractive.bg_fill = self.board;
                visuals.widgets.noninteractive.fg_stroke.color = self.ink;
                visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.line);
                // Unticked boxes and radio buttons.
                visuals.widgets.inactive.bg_fill = mix(self.chip, self.ink, 0.14);
                visuals.widgets.inactive.weak_bg_fill = self.chip;
                visuals.widgets.inactive.fg_stroke.color = self.ink;
                visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.line_strong);
                visuals.widgets.hovered.bg_fill = mix(self.chip, self.ink, 0.08);
                visuals.widgets.hovered.weak_bg_fill = mix(self.chip, self.ink, 0.08);
                visuals.widgets.hovered.fg_stroke.color = self.ink;
                visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.line_strong);
                visuals.widgets.active.bg_fill = mix(self.chip, self.ink, 0.14);
                visuals.widgets.active.weak_bg_fill = mix(self.chip, self.ink, 0.14);
                visuals.widgets.active.fg_stroke.color = self.ink;
                visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.line_strong);
                visuals.widgets.open.weak_bg_fill = mix(self.chip, self.ink, 0.10);
                visuals.widgets.open.fg_stroke.color = self.ink;
                visuals.selection.bg_fill = self.focus.gamma_multiply(0.35);
                visuals.selection.stroke = Stroke::new(1.0, self.ink);
                visuals.hyperlink_color = self.ink;
                visuals.window_corner_radius = CornerRadius::same(12);
                visuals.menu_corner_radius = CornerRadius::same(10);
                visuals.window_stroke = Stroke::new(1.0, self.line);
                visuals.window_shadow = egui::Shadow {
                    offset: [0, 10],
                    blur: 28,
                    spread: 0,
                    color: Color32::from_black_alpha(if self.dark { 150 } else { 30 }),
                };
                visuals.popup_shadow = visuals.window_shadow;
                for widgets in [
                    &mut visuals.widgets.inactive,
                    &mut visuals.widgets.hovered,
                    &mut visuals.widgets.active,
                    &mut visuals.widgets.open,
                ] {
                    widgets.corner_radius = CornerRadius::same(6);
                }
                style.spacing.item_spacing = vec2(8.0, 8.0);
                style.spacing.button_padding = vec2(10.0, 5.0);
                style.spacing.scroll = egui::style::ScrollStyle::floating();
                // A slim bar in a lane of its own: it never covers the text
                // fields and buttons at the right edge of what it scrolls.
                style.spacing.scroll.bar_width = 6.0;
                style.spacing.scroll.floating_width = 6.0;
                style.spacing.scroll.floating_allocated_width = 10.0;
                // The text colour, softened, so it shows in both themes
                // without turning into a bright block.
                style.spacing.scroll.active_handle_opacity = 0.3;
                style.spacing.scroll.interact_handle_opacity = 0.5;
                style.spacing.scroll.active_background_opacity = 0.0;
                style.spacing.scroll.interact_background_opacity = 0.0;
                // Bars stay hidden until the pointer is over the scroll area.
                style.spacing.scroll.dormant_background_opacity = 0.0;
                style.spacing.scroll.dormant_handle_opacity = 0.0;
                // Selectable text would grab the pointer, so dragging a card by its
                // title would select the title instead of moving the card.
                style.interaction.selectable_labels = false;
            });
        }
    }
}

/// Label and cover colors, in the order stored on disk. Softened so they read
/// as small dots, not as blocks of color.
/// Their names are in `i18n::Strings::color_names`, in the same order.
pub const LABEL_COLORS: [Color32; crate::model::COLOR_COUNT as usize] = [
    rgb(79, 157, 105),
    rgb(212, 167, 44),
    rgb(217, 130, 43),
    rgb(209, 73, 91),
    rgb(139, 108, 196),
    rgb(74, 127, 193),
    rgb(60, 154, 158),
    rgb(147, 175, 58),
    rgb(200, 103, 155),
    rgb(138, 143, 152),
];

pub fn label_color(index: u8) -> Color32 {
    LABEL_COLORS[(index as usize).min(LABEL_COLORS.len() - 1)]
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color32) -> f32 {
        let channel = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn every_theme_has_its_own_name_and_two_are_dark() {
        let mut names: Vec<_> = ThemeId::ALL.iter().map(|t| t.label()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 4);
        let dark: Vec<_> = ThemeId::ALL
            .into_iter()
            .filter(|t| t.palette().dark)
            .collect();
        assert_eq!(dark, [ThemeId::Dark, ThemeId::Graphite]);
    }

    #[test]
    fn text_is_readable_in_every_theme() {
        for theme in ThemeId::ALL {
            let p = theme.palette();
            for ground in [p.board, p.column, p.card, p.sidebar] {
                assert!(contrast(p.ink, ground) >= 7.0, "{:?} ink", theme);
                assert!(
                    contrast(p.text_secondary, ground) >= 4.5,
                    "{:?} secondary on {:?}",
                    theme,
                    ground
                );
            }
            assert!(contrast(p.on_accent, p.accent) >= 7.0, "{:?} button", theme);
            assert!(contrast(p.danger, p.danger_bg) >= 4.5, "{:?} late", theme);
        }
    }

    #[test]
    fn old_theme_names_land_on_the_closest_new_theme() {
        let read = |name: &str| serde_json::from_value::<ThemeId>(serde_json::json!(name)).unwrap();
        assert_eq!(read("kagit"), ThemeId::Sand);
        assert_eq!(read("deniz"), ThemeId::Light);
        assert_eq!(read("gece"), ThemeId::Graphite);
        assert_eq!(read("lacivert"), ThemeId::Dark);
        assert_eq!(read("grafit"), ThemeId::Graphite);
        assert_eq!(read("acik"), ThemeId::Light);
        assert_eq!(read("kum"), ThemeId::Sand);
        assert_eq!(read("koyu"), ThemeId::Dark);
    }

    #[test]
    fn themes_are_saved_under_their_english_names() {
        let written: Vec<String> = ThemeId::ALL
            .iter()
            .map(|theme| {
                serde_json::to_value(theme)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        assert_eq!(written, ["light", "sand", "dark", "graphite"]);
    }
}
