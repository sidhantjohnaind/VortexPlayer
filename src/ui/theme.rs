#![allow(dead_code)]

use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2};
pub use crate::config::ThemeMode;
use std::sync::RwLock;

#[derive(Debug, Clone, Copy)]
pub struct SkinColors {
    pub bg_canvas: Color32,
    pub bg_titlebar: Color32,
    pub bg_toolbar: Color32,
    pub bg_panel: Color32,
    pub bg_btn: Color32,
    pub bg_btn_hover: Color32,
    pub bg_btn_active: Color32,
    pub accent_primary: Color32,
    pub accent_bright: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub border_dark: Color32,
    pub border_light: Color32,
}

/// Global active skin – updated by `VortexTheme::apply()`.
static CURRENT_SKIN: RwLock<Option<SkinColors>> = RwLock::new(None);

pub struct VortexTheme;

impl VortexTheme {
    pub const VORTEX_YELLOW: Color32        = Color32::from_rgb(245, 166, 35);
    pub const VORTEX_YELLOW_BRIGHT: Color32 = Color32::from_rgb(255, 185, 45);
    pub const VORTEX_CYAN: Color32          = Color32::from_rgb(60, 165, 240);
    pub const VORTEX_LIME_OSD: Color32      = Color32::from_rgb(0, 255, 80);
    pub const VORTEX_RED: Color32           = Color32::from_rgb(235, 40, 40);

    // Compatibility aliases
    pub const VORTEX_PURPLE: Color32     = Self::VORTEX_YELLOW;
        pub const VORTEX_BLUE: Color32       = Color32::from_rgb(60, 140, 240);
    pub const TEXT_PRIMARY: Color32      = Color32::from_rgb(230, 233, 240);
    pub const TEXT_SECONDARY: Color32    = Color32::from_rgb(155, 160, 175);
    pub const TEXT_MUTED: Color32        = Color32::from_rgb(100, 105, 118);
    pub const BORDER_DARK: Color32       = Color32::from_rgb(32, 34, 42);
    pub const BORDER_BASE: Color32       = Self::BORDER_DARK;
    pub const BG_CARD: Color32           = Color32::from_rgb(32, 34, 40);
    pub const BG_ACTIVE: Color32         = Color32::from_rgb(58, 62, 75);
    pub const BG_HOVER: Color32          = Color32::from_rgb(46, 50, 60);

    /// Returns the currently active skin (set by the last `apply()` call).
    /// Falls back to VortexClassic if apply() has never been called.
    pub fn current_skin() -> SkinColors {
        CURRENT_SKIN
            .read()
            .ok()
            .and_then(|guard| *guard)
            .unwrap_or_else(|| Self::get_skin(ThemeMode::VortexClassic))
    }

    pub fn get_skin(mode: ThemeMode) -> SkinColors {
        match mode {
            ThemeMode::VortexClassic => SkinColors {
                bg_canvas: Color32::from_rgb(12, 13, 15),
                bg_titlebar: Color32::from_rgb(22, 23, 27),
                bg_toolbar: Color32::from_rgb(24, 25, 30),
                bg_panel: Color32::from_rgb(18, 19, 23),
                bg_btn: Color32::from_rgb(32, 34, 40),
                bg_btn_hover: Color32::from_rgb(46, 50, 60),
                bg_btn_active: Color32::from_rgb(60, 65, 78),
                accent_primary: Color32::from_rgb(245, 166, 35),
                accent_bright: Color32::from_rgb(255, 185, 45),
                text_primary: Color32::from_rgb(230, 233, 240),
                text_secondary: Color32::from_rgb(155, 160, 175),
                text_muted: Color32::from_rgb(100, 105, 118),
                border_dark: Color32::from_rgb(32, 34, 42),
                border_light: Color32::from_rgb(48, 52, 64),
            },
            ThemeMode::OnyxDiamond => SkinColors {
                bg_canvas: Color32::from_rgb(0, 0, 0),
                bg_titlebar: Color32::from_rgb(10, 10, 10),
                bg_toolbar: Color32::from_rgb(12, 12, 12),
                bg_panel: Color32::from_rgb(8, 8, 8),
                bg_btn: Color32::from_rgb(20, 20, 20),
                bg_btn_hover: Color32::from_rgb(35, 35, 35),
                bg_btn_active: Color32::from_rgb(50, 50, 50),
                accent_primary: Color32::from_rgb(0, 230, 118),
                accent_bright: Color32::from_rgb(50, 255, 150),
                text_primary: Color32::from_rgb(240, 240, 240),
                text_secondary: Color32::from_rgb(160, 160, 160),
                text_muted: Color32::from_rgb(90, 90, 90),
                border_dark: Color32::from_rgb(24, 24, 24),
                border_light: Color32::from_rgb(40, 40, 40),
            },
            ThemeMode::MidnightNavy => SkinColors {
                bg_canvas: Color32::from_rgb(8, 12, 22),
                bg_titlebar: Color32::from_rgb(14, 20, 35),
                bg_toolbar: Color32::from_rgb(16, 24, 42),
                bg_panel: Color32::from_rgb(10, 16, 28),
                bg_btn: Color32::from_rgb(22, 34, 60),
                bg_btn_hover: Color32::from_rgb(32, 48, 82),
                bg_btn_active: Color32::from_rgb(45, 65, 110),
                accent_primary: Color32::from_rgb(0, 180, 255),
                accent_bright: Color32::from_rgb(50, 210, 255),
                text_primary: Color32::from_rgb(225, 235, 250),
                text_secondary: Color32::from_rgb(145, 165, 195),
                text_muted: Color32::from_rgb(90, 105, 130),
                border_dark: Color32::from_rgb(24, 38, 65),
                border_light: Color32::from_rgb(38, 56, 95),
            },
            ThemeMode::CyberpunkNeon => SkinColors {
                bg_canvas: Color32::from_rgb(14, 8, 26),
                bg_titlebar: Color32::from_rgb(24, 14, 44),
                bg_toolbar: Color32::from_rgb(28, 16, 52),
                bg_panel: Color32::from_rgb(18, 10, 34),
                bg_btn: Color32::from_rgb(40, 20, 75),
                bg_btn_hover: Color32::from_rgb(58, 28, 105),
                bg_btn_active: Color32::from_rgb(80, 38, 145),
                accent_primary: Color32::from_rgb(236, 72, 153),
                accent_bright: Color32::from_rgb(244, 114, 182),
                text_primary: Color32::from_rgb(245, 230, 255),
                text_secondary: Color32::from_rgb(185, 155, 215),
                text_muted: Color32::from_rgb(120, 95, 150),
                border_dark: Color32::from_rgb(45, 25, 80),
                border_light: Color32::from_rgb(68, 38, 120),
            },
            ThemeMode::TitaniumSilver => SkinColors {
                bg_canvas: Color32::from_rgb(18, 20, 24),
                bg_titlebar: Color32::from_rgb(30, 33, 40),
                bg_toolbar: Color32::from_rgb(34, 38, 46),
                bg_panel: Color32::from_rgb(24, 27, 33),
                bg_btn: Color32::from_rgb(44, 49, 60),
                bg_btn_hover: Color32::from_rgb(60, 66, 80),
                bg_btn_active: Color32::from_rgb(76, 84, 102),
                accent_primary: Color32::from_rgb(56, 189, 248),
                accent_bright: Color32::from_rgb(125, 211, 252),
                text_primary: Color32::from_rgb(240, 243, 248),
                text_secondary: Color32::from_rgb(165, 175, 190),
                text_muted: Color32::from_rgb(110, 120, 135),
                border_dark: Color32::from_rgb(45, 50, 62),
                border_light: Color32::from_rgb(65, 72, 88),
            },
            ThemeMode::EmeraldForest => SkinColors {
                bg_canvas: Color32::from_rgb(10, 16, 14),
                bg_titlebar: Color32::from_rgb(16, 28, 24),
                bg_toolbar: Color32::from_rgb(20, 34, 28),
                bg_panel: Color32::from_rgb(13, 22, 19),
                bg_btn: Color32::from_rgb(26, 46, 38),
                bg_btn_hover: Color32::from_rgb(38, 66, 54),
                bg_btn_active: Color32::from_rgb(50, 86, 70),
                accent_primary: Color32::from_rgb(16, 185, 129),
                accent_bright: Color32::from_rgb(52, 211, 153),
                text_primary: Color32::from_rgb(230, 245, 238),
                text_secondary: Color32::from_rgb(150, 185, 170),
                text_muted: Color32::from_rgb(95, 125, 112),
                border_dark: Color32::from_rgb(28, 48, 40),
                border_light: Color32::from_rgb(42, 70, 58),
            },
            ThemeMode::CrimsonRuby => SkinColors {
                bg_canvas: Color32::from_rgb(18, 8, 12),
                bg_titlebar: Color32::from_rgb(30, 14, 20),
                bg_toolbar: Color32::from_rgb(36, 16, 24),
                bg_panel: Color32::from_rgb(24, 10, 16),
                bg_btn: Color32::from_rgb(50, 20, 32),
                bg_btn_hover: Color32::from_rgb(72, 28, 46),
                bg_btn_active: Color32::from_rgb(96, 36, 60),
                accent_primary: Color32::from_rgb(244, 63, 94),
                accent_bright: Color32::from_rgb(251, 113, 133),
                text_primary: Color32::from_rgb(250, 230, 235),
                text_secondary: Color32::from_rgb(195, 150, 165),
                text_muted: Color32::from_rgb(135, 95, 108),
                border_dark: Color32::from_rgb(52, 24, 35),
                border_light: Color32::from_rgb(78, 35, 52),
            },
            ThemeMode::NordicFrost => SkinColors {
                bg_canvas: Color32::from_rgb(14, 17, 23),
                bg_titlebar: Color32::from_rgb(24, 28, 38),
                bg_toolbar: Color32::from_rgb(28, 34, 46),
                bg_panel: Color32::from_rgb(19, 23, 31),
                bg_btn: Color32::from_rgb(36, 44, 58),
                bg_btn_hover: Color32::from_rgb(50, 60, 80),
                bg_btn_active: Color32::from_rgb(65, 78, 104),
                accent_primary: Color32::from_rgb(125, 211, 252),
                accent_bright: Color32::from_rgb(186, 230, 253),
                text_primary: Color32::from_rgb(241, 245, 249),
                text_secondary: Color32::from_rgb(160, 175, 195),
                text_muted: Color32::from_rgb(105, 118, 136),
                border_dark: Color32::from_rgb(38, 46, 62),
                border_light: Color32::from_rgb(55, 68, 90),
            },
            ThemeMode::SolarizedDark => SkinColors {
                bg_canvas: Color32::from_rgb(0, 43, 54),
                bg_titlebar: Color32::from_rgb(7, 54, 66),
                bg_toolbar: Color32::from_rgb(10, 60, 74),
                bg_panel: Color32::from_rgb(4, 34, 43),
                bg_btn: Color32::from_rgb(15, 68, 82),
                bg_btn_hover: Color32::from_rgb(22, 85, 102),
                bg_btn_active: Color32::from_rgb(32, 105, 124),
                accent_primary: Color32::from_rgb(181, 137, 0),
                accent_bright: Color32::from_rgb(203, 75, 22),
                text_primary: Color32::from_rgb(147, 161, 161),
                text_secondary: Color32::from_rgb(101, 123, 131),
                text_muted: Color32::from_rgb(88, 110, 117),
                border_dark: Color32::from_rgb(7, 54, 66),
                border_light: Color32::from_rgb(14, 75, 92),
            },
            ThemeMode::Dracula => SkinColors {
                bg_canvas: Color32::from_rgb(40, 42, 54),
                bg_titlebar: Color32::from_rgb(33, 34, 44),
                bg_toolbar: Color32::from_rgb(36, 38, 50),
                bg_panel: Color32::from_rgb(30, 31, 41),
                bg_btn: Color32::from_rgb(68, 71, 90),
                bg_btn_hover: Color32::from_rgb(98, 103, 130),
                bg_btn_active: Color32::from_rgb(120, 126, 160),
                accent_primary: Color32::from_rgb(189, 147, 249),
                accent_bright: Color32::from_rgb(255, 121, 198),
                text_primary: Color32::from_rgb(248, 248, 242),
                text_secondary: Color32::from_rgb(180, 185, 205),
                text_muted: Color32::from_rgb(98, 114, 164),
                border_dark: Color32::from_rgb(50, 52, 68),
                border_light: Color32::from_rgb(75, 78, 102),
            },
            ThemeMode::TokyoNight => SkinColors {
                bg_canvas: Color32::from_rgb(26, 27, 38),
                bg_titlebar: Color32::from_rgb(22, 22, 30),
                bg_toolbar: Color32::from_rgb(31, 35, 53),
                bg_panel: Color32::from_rgb(20, 20, 28),
                bg_btn: Color32::from_rgb(41, 46, 66),
                bg_btn_hover: Color32::from_rgb(56, 63, 90),
                bg_btn_active: Color32::from_rgb(72, 80, 115),
                accent_primary: Color32::from_rgb(122, 162, 247),
                accent_bright: Color32::from_rgb(125, 207, 255),
                text_primary: Color32::from_rgb(192, 202, 245),
                text_secondary: Color32::from_rgb(154, 165, 206),
                text_muted: Color32::from_rgb(86, 95, 137),
                border_dark: Color32::from_rgb(38, 42, 60),
                border_light: Color32::from_rgb(58, 64, 92),
            },
            ThemeMode::GruvboxDark => SkinColors {
                bg_canvas: Color32::from_rgb(40, 40, 40),
                bg_titlebar: Color32::from_rgb(29, 32, 33),
                bg_toolbar: Color32::from_rgb(50, 48, 47),
                bg_panel: Color32::from_rgb(32, 30, 29),
                bg_btn: Color32::from_rgb(60, 56, 54),
                bg_btn_hover: Color32::from_rgb(80, 73, 69),
                bg_btn_active: Color32::from_rgb(102, 92, 84),
                accent_primary: Color32::from_rgb(254, 128, 25),
                accent_bright: Color32::from_rgb(250, 189, 47),
                text_primary: Color32::from_rgb(235, 219, 178),
                text_secondary: Color32::from_rgb(189, 174, 147),
                text_muted: Color32::from_rgb(146, 131, 116),
                border_dark: Color32::from_rgb(50, 48, 47),
                border_light: Color32::from_rgb(80, 73, 69),
            },
            ThemeMode::MonokaiPro => SkinColors {
                bg_canvas: Color32::from_rgb(45, 42, 46),
                bg_titlebar: Color32::from_rgb(34, 31, 34),
                bg_toolbar: Color32::from_rgb(38, 35, 38),
                bg_panel: Color32::from_rgb(28, 25, 28),
                bg_btn: Color32::from_rgb(64, 60, 65),
                bg_btn_hover: Color32::from_rgb(84, 80, 86),
                bg_btn_active: Color32::from_rgb(105, 100, 108),
                accent_primary: Color32::from_rgb(255, 216, 102),
                accent_bright: Color32::from_rgb(255, 97, 136),
                text_primary: Color32::from_rgb(252, 252, 250),
                text_secondary: Color32::from_rgb(180, 178, 182),
                text_muted: Color32::from_rgb(114, 112, 116),
                border_dark: Color32::from_rgb(55, 52, 57),
                border_light: Color32::from_rgb(80, 76, 83),
            },
            ThemeMode::Synthwave84 => SkinColors {
                bg_canvas: Color32::from_rgb(38, 35, 53),
                bg_titlebar: Color32::from_rgb(28, 25, 42),
                bg_toolbar: Color32::from_rgb(33, 30, 48),
                bg_panel: Color32::from_rgb(24, 21, 35),
                bg_btn: Color32::from_rgb(55, 48, 80),
                bg_btn_hover: Color32::from_rgb(75, 65, 110),
                bg_btn_active: Color32::from_rgb(95, 82, 140),
                accent_primary: Color32::from_rgb(255, 126, 219),
                accent_bright: Color32::from_rgb(54, 249, 246),
                text_primary: Color32::from_rgb(249, 248, 245),
                text_secondary: Color32::from_rgb(195, 185, 215),
                text_muted: Color32::from_rgb(120, 110, 145),
                border_dark: Color32::from_rgb(50, 44, 72),
                border_light: Color32::from_rgb(85, 72, 120),
            },
        }
    }

    pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
        let skin = Self::get_skin(mode);
        // Store globally so current_skin() works everywhere
        if let Ok(mut guard) = CURRENT_SKIN.write() {
            *guard = Some(skin);
        }
        let mut visuals = egui::Visuals::dark();

        visuals.override_text_color                  = Some(skin.text_primary);
        visuals.panel_fill                           = skin.bg_canvas;
        visuals.window_fill                          = skin.bg_panel;
        visuals.extreme_bg_color                     = skin.bg_canvas;
        visuals.window_stroke                        = Stroke::new(1.0, skin.border_light);
        visuals.window_corner_radius                 = CornerRadius::same(6);
        visuals.menu_corner_radius                   = CornerRadius::same(6);

        visuals.window_shadow = egui::Shadow {
            offset: [0, 6],
            blur: 24,
            spread: 2,
            color: Color32::from_black_alpha(200),
        };
        visuals.popup_shadow = egui::Shadow {
            offset: [0, 6],
            blur: 24,
            spread: 2,
            color: Color32::from_black_alpha(200),
        };

        // Tooltip & Non-interactive widgets styling
        visuals.widgets.noninteractive.bg_fill       = skin.bg_panel;
        visuals.widgets.noninteractive.bg_stroke     = Stroke::new(1.0, skin.border_dark);
        visuals.widgets.noninteractive.fg_stroke     = Stroke::new(1.0, skin.text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);

        visuals.widgets.inactive.bg_fill             = skin.bg_btn;
        visuals.widgets.inactive.bg_stroke           = Stroke::new(1.0, skin.border_dark);
        visuals.widgets.inactive.fg_stroke           = Stroke::new(1.0, skin.text_primary);
        visuals.widgets.inactive.corner_radius       = CornerRadius::same(4);

        visuals.widgets.hovered.bg_fill              = skin.bg_btn_hover;
        visuals.widgets.hovered.bg_stroke            = Stroke::new(1.0, skin.border_light);
        visuals.widgets.hovered.fg_stroke            = Stroke::new(1.0, Color32::WHITE);
        visuals.widgets.hovered.corner_radius        = CornerRadius::same(4);

        visuals.widgets.active.bg_fill               = skin.bg_btn_active;
        visuals.widgets.active.bg_stroke             = Stroke::new(1.0, skin.accent_primary);
        visuals.widgets.active.fg_stroke             = Stroke::new(1.0, Color32::WHITE);
        visuals.widgets.active.corner_radius         = CornerRadius::same(4);

        visuals.selection.bg_fill                    = skin.accent_primary.gamma_multiply(0.35);
        visuals.selection.stroke                     = Stroke::new(1.0, skin.accent_primary);

        ctx.set_visuals(visuals);

        ctx.style_mut_of(egui::Theme::Dark, |style| {
            style.animation_time         = 0.0; // Instant snappy native response - zero sliding motion
            style.spacing.item_spacing   = Vec2::new(4.0, 4.0);
            style.spacing.window_margin  = Margin::symmetric(4, 4);
            style.spacing.button_padding = Vec2::new(6.0, 3.0);
            style.spacing.tooltip_width  = 380.0;
            style.spacing.icon_spacing   = 4.0;

            // One type scale for the whole app. Every explicit size in the UI
            // (RichText::size / FontId::proportional) sits on one of these
            // steps, and the implicit text styles are pinned to the same
            // scale so an unstyled label matches a styled one:
            //
            //   micro   9.5   fixed-size boxes only (EQ bands, HUD cells)
            //   small  10.5   captions, badges, secondary rows
            //   body   11.5   compact rows, dialog labels
            //   base   13.0   default body / buttons / monospace
            //   sub    15.0   dialog section titles
            //   head   18.0   dialog titles, large readouts
            //   disp   24.0   timecode, hero numbers
            //
            // egui already defaults Body/Button/Monospace to 13.0 and Heading
            // to 18.0; only Small (9.0) was off-scale.
            use egui::FontFamily::Proportional;
            style.text_styles.insert(egui::TextStyle::Small, egui::FontId::new(10.5, Proportional));
            style.text_styles.insert(egui::TextStyle::Body, egui::FontId::new(13.0, Proportional));
            style.text_styles.insert(egui::TextStyle::Button, egui::FontId::new(13.0, Proportional));
            style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::new(18.0, Proportional));
            style.text_styles.insert(
                egui::TextStyle::Monospace,
                egui::FontId::new(13.0, egui::FontFamily::Monospace),
            );
        });
    }

    /// Build lean base font definitions without loading 18+ MB CJK TTC packs until CJK glyphs are needed.
    fn build_base_fonts() -> egui::FontDefinitions {
        let mut fonts = egui::FontDefinitions::default();

        fonts.font_data.insert(
            "inter_medium".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/fonts/Inter-Medium.ttf"
            ))),
        );
        fonts.font_data.insert(
            "inter_regular".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                "../../assets/fonts/Inter-Regular.ttf"
            ))),
        );
        if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            prop.insert(0, "inter_medium".to_owned());
            prop.insert(1, "inter_regular".to_owned());
        }

        let mut loaded_paths: Vec<&str> = Vec::new();
        let latin_candidates = [
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/liberation-sans/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        ];
        for path in latin_candidates {
            if let Ok(data) = std::fs::read(path) {
                loaded_paths.push(path);
                fonts.font_data.insert(
                    "primary_ui_font".to_owned(),
                    std::sync::Arc::new(egui::FontData::from_owned(data)),
                );
                if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                    prop.push("primary_ui_font".to_owned());
                }
                break;
            }
        }

        // Load only lightweight UI icon & symbol fallbacks (skip multi-MB legacy/historic scripts).
        let symbol_candidates = [
            "C:\\Windows\\Fonts\\segmdl2.ttf",
            "C:\\Windows\\Fonts\\seguisym.ttf",
            "/System/Library/Fonts/Apple Symbols.ttf",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            "/usr/share/fonts/truetype/noto/NotoSansSymbols-Regular.ttf",
            "/usr/share/fonts/google-noto/NotoSansSymbols-Regular.ttf",
            "/usr/share/fonts/noto/NotoSansSymbols-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ];
        for path in symbol_candidates {
            if loaded_paths.contains(&path) {
                continue;
            }
            if let Ok(data) = std::fs::read(path) {
                loaded_paths.push(path);
                let font_name = format!(
                    "ui_symbol_{}",
                    std::path::Path::new(path)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("font")
                );
                fonts.font_data.insert(
                    font_name.clone(),
                    std::sync::Arc::new(egui::FontData::from_owned(data)),
                );
                if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                    prop.push(font_name.clone());
                }
                if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                    mono.push(font_name);
                }
            }
        }

        fonts
    }

    pub fn setup_unicode_fonts(ctx: &egui::Context) {
        ctx.set_fonts(Self::build_base_fonts());
    }

    /// Lazily load CJK (~19MB) and/or Indic/Devanagari (~5MB) fallback fonts only when needed.
    pub fn ensure_cjk_fonts_for_text(ctx: &egui::Context, text: &str) {
        use std::sync::atomic::{AtomicBool, Ordering};
        static CJK_LOADED: AtomicBool = AtomicBool::new(false);
        static INDIC_LOADED: AtomicBool = AtomicBool::new(false);

        let needs_cjk = !CJK_LOADED.load(Ordering::Relaxed) && text.chars().any(|c| c >= '\u{2E80}');
        let needs_indic = !INDIC_LOADED.load(Ordering::Relaxed)
            && text.chars().any(|c| ('\u{0900}'..='\u{0DFF}').contains(&c));

        if !needs_cjk && !needs_indic {
            return;
        }

        if needs_cjk {
            CJK_LOADED.store(true, Ordering::Release);
        }
        if needs_indic {
            INDIC_LOADED.store(true, Ordering::Release);
        }

        let mut fonts = Self::build_base_fonts();
        let mut added_any = false;

        let push_fallback = |fonts: &mut egui::FontDefinitions, key: &str, candidates: &[&str]| -> bool {
            for path in candidates {
                if let Ok(data) = std::fs::read(path) {
                    fonts.font_data.insert(
                        key.to_owned(),
                        std::sync::Arc::new(egui::FontData::from_owned(data)),
                    );
                    if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                        prop.push(key.to_owned());
                    }
                    if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                        mono.push(key.to_owned());
                    }
                    return true;
                }
            }
            false
        };

        if INDIC_LOADED.load(Ordering::Acquire) {
            let indic_candidates = [
                "C:\\Windows\\Fonts\\Nirmala.ttc",
                "C:\\Windows\\Fonts\\Nirmala.ttf",
                "C:\\Windows\\Fonts\\mangal.ttf",
                "/System/Library/Fonts/Kohinoor.ttc",
                "/System/Library/Fonts/Supplemental/Devanagari Sangam MN.ttc",
                "/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf",
                "/usr/share/fonts/google-noto/NotoSansDevanagari-Regular.ttf",
                "/usr/share/fonts/google-noto-vf/NotoSansDevanagari[wght].ttf",
                "/usr/share/fonts/noto/NotoSansDevanagari-Regular.ttf",
                "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
                "/usr/share/fonts/gnu-free/FreeSans.ttf",
            ];
            added_any |= push_fallback(&mut fonts, "unicode_indic_fallback", &indic_candidates);
        }

        if CJK_LOADED.load(Ordering::Acquire) {
            let cjk_candidates = [
                "C:\\Windows\\Fonts\\msyh.ttc",
                "C:\\Windows\\Fonts\\msyh.ttf",
                "C:\\Windows\\Fonts\\malgun.ttf",
                "C:\\Windows\\Fonts\\msgothic.ttc",
                "/System/Library/Fonts/PingFang.ttc",
                "/System/Library/Fonts/Hiragino Sans GB.ttc",
                "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
                "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/google-noto-sans-cjk-fonts/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
            ];
            added_any |= push_fallback(&mut fonts, "unicode_cjk_fallback", &cjk_candidates);
        }

        if added_any {
            ctx.set_fonts(fonts);
        }
    }
}
