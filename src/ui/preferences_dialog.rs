//! preferences_dialog.rs — Advanced In-Depth Vortex-Style Preferences Studio

#![allow(dead_code)]

use super::theme::{SkinColors, VortexTheme};
use crate::config::{AppConfig, DoubleClickAction, PlaylistEndAction, ThemeMode};
use crate::engine::audio_dsp::{FREQS, VORTEX_EQ_PRESETS};
use crate::engine::shaders::{Anime4kPreset, VideoScaler};
use crate::engine::surround_eq::{ChannelId, SURROUND_EQ_FREQS, SURROUND_EQ_LABELS};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use std::collections::HashSet;

#[inline]
pub fn contrast_text_on(bg: Color32) -> Color32 {
    let luma = 0.299 * (bg.r() as f32) + 0.587 * (bg.g() as f32) + 0.114 * (bg.b() as f32);
    if luma > 145.0 {
        Color32::from_rgb(18, 20, 26)
    } else {
        Color32::WHITE
    }
}

#[inline]
pub fn row_divider(ui: &mut egui::Ui, skin: &SkinColors) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 6.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().line_segment(
        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
        Stroke::new(1.0, skin.border_dark),
    );
}

/// Modern Animated Pill Toggle Switch (100% skin-tokenized)
pub fn fluent_switch(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let skin = VortexTheme::current_skin();
    let desired_size = Vec2::new(40.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = if *value { 1.0 } else { 0.0 };
        let track_color = if *value {
            if response.hovered() {
                skin.accent_bright
            } else {
                skin.accent_primary
            }
        } else if response.hovered() {
            skin.bg_btn_hover
        } else {
            skin.bg_btn
        };
        let border_color = if *value {
            skin.accent_bright
        } else if response.hovered() {
            skin.border_light
        } else {
            skin.border_dark
        };
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(10), track_color);
        painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, border_color), StrokeKind::Inside);
        let radius = 7.0;
        let x = egui::lerp((rect.min.x + 10.0)..=(rect.max.x - 10.0), how_on);
        let center = Pos2::new(x, rect.center().y);
        let knob_color = if *value {
            contrast_text_on(skin.accent_primary)
        } else {
            skin.text_primary
        };
        painter.circle_filled(center, radius, knob_color);
    }
    response
}

/// Elevated Settings Group Card Container (using active skin panel surface)
pub fn settings_card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let skin = VortexTheme::current_skin();
    egui::Frame::new()
        .fill(skin.bg_panel)
        .stroke(Stroke::new(1.0, skin.border_dark))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(16, 13))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            add_contents(ui)
        })
        .inner
}

/// Bounded Settings Row: clean wrapped text column on left, crisp right-aligned control on right
pub fn settings_row<R>(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    control: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let skin = VortexTheme::current_skin();
    let avail_w = ui.available_width();
    let left_max_w = (avail_w * 0.56).clamp(150.0, 440.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(left_max_w);
            ui.add(egui::Label::new(RichText::new(title).size(12.8).strong().color(skin.text_primary)).wrap());
            if !description.is_empty() {
                ui.add(egui::Label::new(RichText::new(description).size(10.8).color(skin.text_muted)).wrap());
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            control(ui)
        })
        .inner
    })
    .inner
}

/// Bounded Settings Row with modified dot indicator and 1-click Reset button
pub fn settings_row_resettable<R>(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    is_modified: bool,
    mut on_reset: impl FnMut(),
    control: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let skin = VortexTheme::current_skin();
    let avail_w = ui.available_width();
    let left_max_w = (avail_w * 0.56).clamp(150.0, 440.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(left_max_w);
            ui.horizontal(|ui| {
                if is_modified {
                    let (resp, painter) = ui.allocate_painter(Vec2::new(7.0, 7.0), Sense::hover());
                    painter.circle_filled(resp.rect.center(), 2.5, skin.accent_primary);
                }
                ui.add(egui::Label::new(RichText::new(title).size(12.8).strong().color(skin.text_primary)).wrap());
                if is_modified {
                    let reset_btn = ui.add(
                        egui::Button::new(RichText::new("↺").size(11.0).color(skin.text_muted))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                    );
                    if reset_btn.on_hover_text("Reset this setting to default").clicked() {
                        on_reset();
                    }
                }
            });
            if !description.is_empty() {
                ui.add(egui::Label::new(RichText::new(description).size(10.8).color(skin.text_muted)).wrap());
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            control(ui)
        })
        .inner
    })
    .inner
}

pub fn recommended_badge(ui: &mut egui::Ui) {
    let skin = VortexTheme::current_skin();
    egui::Frame::new()
        .fill(skin.accent_primary.gamma_multiply(0.16))
        .stroke(Stroke::new(1.0, skin.accent_primary.gamma_multiply(0.65)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new("RECOMMENDED").size(9.0).strong().color(skin.accent_bright));
        });
}

pub fn info_tooltip(ui: &mut egui::Ui, text: &str) {
    let skin = VortexTheme::current_skin();
    ui.label(RichText::new("i").size(11.0).strong().color(skin.text_muted))
        .on_hover_text(text);
}

/// Crisp Section Header with two-tone breadcrumb, title, subtitle, and subtle hairline rule
pub fn section_header(ui: &mut egui::Ui, breadcrumb: &str, title: &str, description: &str) {
    let skin = VortexTheme::current_skin();
    if let Some((cat, sub)) = breadcrumb.split_once('›') {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(RichText::new(cat.trim()).size(10.5).color(skin.text_muted));
            ui.label(RichText::new("/").size(10.5).color(skin.text_muted));
            ui.label(RichText::new(sub.trim()).size(10.5).strong().color(skin.accent_primary));
        });
    } else {
        ui.label(RichText::new(breadcrumb).size(10.5).color(skin.accent_primary));
    }
    ui.add_space(2.0);
    ui.label(RichText::new(title).size(19.0).strong().color(skin.text_primary));
    if !description.is_empty() {
        ui.add_space(1.0);
        ui.add(egui::Label::new(RichText::new(description).size(11.5).color(skin.text_secondary)).wrap());
    }
    ui.add_space(4.0);
    row_divider(ui, &skin);
    ui.add_space(4.0);
}

pub fn append_lang_tags(target: &mut String, tags: &str) {
    let mut parts: Vec<String> = target.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    for subtag in tags.split(',') {
        let sub = subtag.trim();
        if !sub.is_empty() && !parts.iter().any(|p| p.eq_ignore_ascii_case(sub)) {
            parts.push(sub.to_string());
        }
    }
    *target = parts.join(",");
}

pub fn parse_hex_color(hex: &str) -> Color32 {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let Ok(val) = u32::from_str_radix(s, 16) {
            let r = ((val >> 16) & 0xFF) as u8;
            let g = ((val >> 8) & 0xFF) as u8;
            let b = (val & 0xFF) as u8;
            return Color32::from_rgb(r, g, b);
        }
    } else if s.len() == 8 {
        if let Ok(val) = u32::from_str_radix(s, 16) {
            let a = ((val >> 24) & 0xFF) as u8;
            let r = ((val >> 16) & 0xFF) as u8;
            let g = ((val >> 8) & 0xFF) as u8;
            let b = (val & 0xFF) as u8;
            return Color32::from_rgba_unmultiplied(r, g, b, a);
        }
    }
    Color32::WHITE
}

pub fn color_to_hex(c: Color32) -> String {
    if c.a() == 255 {
        format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", c.a(), c.r(), c.g(), c.b())
    }
}

pub fn render_subtitle_preview(ui: &mut egui::Ui, config: &AppConfig) {
    let skin = VortexTheme::current_skin();
    ui.add_space(2.0);
    settings_card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Live Subtitle Preview").size(11.5).strong().color(skin.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("Real-time rendering sample").size(10.5).color(skin.text_muted));
            });
        });
        ui.add_space(4.0);

        let preview_h = 75.0;
        let preview_w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(preview_w, preview_h), Sense::hover());

        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(6), skin.bg_canvas);
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, skin.border_dark), StrokeKind::Inside);

        let sample_text = "The quick brown fox jumps over the lazy dog";
        let sub_color = parse_hex_color(&config.subtitle_color);
        let border_color = parse_hex_color(&config.subtitle_outline_color);
        let shadow_color = parse_hex_color(&config.subtitle_shadow_color);
        let box_color = parse_hex_color(&config.subtitle_background_color);

        let display_size = (config.subtitle_font_size * 0.70).clamp(13.0, 24.0);
        let font_id = FontId::new(display_size, egui::FontFamily::Proportional);

        let text_center = Pos2::new(rect.center().x, rect.center().y);

        // Draw background box if enabled
        if config.subtitle_background_box {
            let padding = Vec2::new(16.0, 5.0);
            let approx_box_rect = Rect::from_center_size(text_center, Vec2::new((preview_w - 40.0).max(200.0), display_size + padding.y * 2.0));
            painter.rect_filled(approx_box_rect, CornerRadius::same(4), box_color);
        }

        // Draw shadow if offset > 0
        if config.subtitle_shadow_offset > 0.0 {
            let s_off = Vec2::new(config.subtitle_shadow_offset * 0.7, config.subtitle_shadow_offset * 0.7);
            painter.text(
                text_center + s_off,
                Align2::CENTER_CENTER,
                sample_text,
                font_id.clone(),
                shadow_color,
            );
        }

        // Draw outline / stroke
        if config.subtitle_outline_width > 0.0 {
            let b_w = (config.subtitle_outline_width * 0.6).clamp(0.8, 3.5);
            for (dx, dy) in &[
                (-b_w, 0.0), (b_w, 0.0), (0.0, -b_w), (0.0, b_w),
                (-b_w, -b_w), (b_w, b_w), (-b_w, b_w), (b_w, -b_w),
            ] {
                painter.text(
                    text_center + Vec2::new(*dx, *dy),
                    Align2::CENTER_CENTER,
                    sample_text,
                    font_id.clone(),
                    border_color,
                );
            }
        }

        // Draw primary text
        painter.text(
            text_center,
            Align2::CENTER_CENTER,
            sample_text,
            font_id,
            sub_color,
        );
    });
}

pub fn render_osd_preview(ui: &mut egui::Ui, config: &AppConfig) {
    let skin = VortexTheme::current_skin();
    ui.add_space(2.0);
    settings_card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Live On-Screen Display (OSD) Preview").size(11.5).strong().color(skin.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("y = 48px below Top Bar").size(10.5).color(skin.text_muted));
            });
        });
        ui.add_space(4.0);

        let preview_h = 70.0;
        let preview_w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(preview_w, preview_h), Sense::hover());
        let painter = ui.painter();

        painter.rect_filled(rect, CornerRadius::same(6), skin.bg_canvas);
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, skin.border_dark), StrokeKind::Inside);

        let bar_rect = Rect::from_min_size(rect.left_top(), Vec2::new(preview_w, 16.0));
        painter.rect_filled(bar_rect, CornerRadius::ZERO, skin.bg_titlebar);
        painter.text(bar_rect.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, "VortexPlayer - BigBuckBunny_4K.mkv", FontId::proportional(9.5), skin.text_secondary);

        let font_sz = (config.osd_font_size * 0.75).clamp(11.0, 20.0);
        let pill_text = "Volume 80%";
        let pill_w = 115.0;
        let pill_h = font_sz + 8.0;
        let pill_center = Pos2::new(rect.center().x, rect.top() + 24.0 + (pill_h / 2.0));
        let pill_rect = Rect::from_center_size(pill_center, Vec2::new(pill_w, pill_h));

        painter.rect_filled(pill_rect, CornerRadius::same((pill_h / 2.0) as u8), skin.bg_toolbar.gamma_multiply(0.92));
        painter.rect_stroke(pill_rect, CornerRadius::same((pill_h / 2.0) as u8), Stroke::new(1.0, skin.border_light), StrokeKind::Inside);
        painter.text(pill_center, Align2::CENTER_CENTER, pill_text, FontId::proportional(font_sz), skin.text_primary);
    });
}

pub fn render_color_tuning_preview(ui: &mut egui::Ui, config: &AppConfig) {
    let skin = VortexTheme::current_skin();
    ui.add_space(2.0);
    settings_card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Live Video Tone & Color Calibration Preview").size(11.5).strong().color(skin.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("Real-time shader emulation").size(10.5).color(skin.text_muted));
            });
        });
        ui.add_space(4.0);

        let preview_h = 42.0;
        let preview_w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(preview_w, preview_h), Sense::hover());
        let painter = ui.painter();

        painter.rect_filled(rect, CornerRadius::same(6), skin.bg_canvas);
        painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, skin.border_dark), StrokeKind::Inside);

        let b_factor = (config.video_brightness / 100.0) as f32;
        let c_factor = (config.video_contrast / 100.0) as f32;
        let s_factor = (config.video_saturation / 100.0) as f32;

        let adjust_color = |r: u8, g: u8, b: u8| -> Color32 {
            let mut rf = (r as f32) / 255.0;
            let mut gf = (g as f32) / 255.0;
            let mut bf = (b as f32) / 255.0;

            rf = ((rf - 0.5) * c_factor + 0.5) * b_factor;
            gf = ((gf - 0.5) * c_factor + 0.5) * b_factor;
            bf = ((bf - 0.5) * c_factor + 0.5) * b_factor;

            let gray = 0.299 * rf + 0.587 * gf + 0.114 * bf;
            rf = gray + (rf - gray) * s_factor;
            gf = gray + (gf - gray) * s_factor;
            bf = gray + (bf - gray) * s_factor;

            Color32::from_rgb(
                (rf.clamp(0.0, 1.0) * 255.0) as u8,
                (gf.clamp(0.0, 1.0) * 255.0) as u8,
                (bf.clamp(0.0, 1.0) * 255.0) as u8,
            )
        };

        let bar_count = 8;
        let bar_w = (rect.width() - 8.0) / (bar_count as f32);
        let base_colors = [
            (240, 240, 240), // White
            (220, 220, 40),  // Yellow
            (40, 220, 220),  // Cyan
            (40, 220, 40),   // Green
            (220, 40, 220),  // Magenta
            (220, 40, 40),   // Red
            (40, 40, 220),   // Blue
            (30, 30, 30),    // Dark Gray
        ];

        for (i, &(r, g, b)) in base_colors.iter().enumerate() {
            let bar_rect = Rect::from_min_size(
                Pos2::new(rect.left() + 4.0 + (i as f32) * bar_w, rect.top() + 4.0),
                Vec2::new(bar_w - 2.0, rect.height() - 8.0),
            );
            let adj = adjust_color(r, g, b);
            painter.rect_filled(bar_rect, CornerRadius::same(3), adj);
        }
    });
}

pub struct SearchEntry {
    pub category: &'static str,
    pub sub_category: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub keywords: &'static str,
}

pub const SEARCH_DATABASE: &[SearchEntry] = &[
    SearchEntry { category: "General", sub_category: "Basic & Startup", title: "Theme Palette & Skin", description: "Aesthetic color theme for all window frames and dialogs", keywords: "theme dark light fluent skin appearance color" },
    SearchEntry { category: "General", sub_category: "System, Tray & Associations", title: "Single-Instance Mode & Multi-Window", description: "Reuse running window when opening files (like PotPlayer) or allow multiple instances", keywords: "single instance multiple window enqueue potplayer explorer" },
    SearchEntry { category: "General", sub_category: "System, Tray & Associations", title: "Windows System Tray & Minimize on Close", description: "Show tray icon in Windows notification area and minimize on window close", keywords: "tray notification icon minimize close background hide" },
    SearchEntry { category: "General", sub_category: "System, Tray & Associations", title: "Windows File Associations", description: "Register MKV, MP4, FLAC, MP3, M3U, DPL formats and Explorer Enqueue menu", keywords: "file association default player extension mkv mp4 flac registry windows" },
    SearchEntry { category: "General", sub_category: "System, Tray & Associations", title: "Discord Rich Presence", description: "Broadcast now-playing media status and progress to Discord", keywords: "discord rpc rich presence status privacy" },
    SearchEntry { category: "General", sub_category: "Keyboard Shortcuts", title: "Keyboard Shortcuts & Keybinder", description: "Search and customize playback, subtitle, audio, and window shortcuts", keywords: "keyboard shortcut hotkey keybind rebind cheat sheet" },
    SearchEntry { category: "Audio", sub_category: "Soxr Resampling & ReplayGain", title: "ReplayGain Mode & Preamp Gain", description: "Track/album loudness normalization and dB preamp boost", keywords: "replaygain preamp gain volume loudness track album" },
    SearchEntry { category: "Advanced", sub_category: "Streaming & yt-dlp Auth", title: "yt-dlp Cookies, SponsorBlock & Proxy", description: "Pass cookies.txt for signed-in streams, mark SponsorBlock segments, and set HTTP proxy", keywords: "ytdl yt-dlp youtube cookies sponsorblock proxy user-agent format" },
    SearchEntry { category: "General", sub_category: "Basic & Startup", title: "Auto-Resume Playback", description: "Remember and seek to last played timestamp upon opening media", keywords: "resume remember timestamp position seek auto" },
    SearchEntry { category: "General", sub_category: "Basic & Startup", title: "Auto-Queue Neighboring Episodes", description: "Scan folder for next sequential episodes and queue them", keywords: "playlist next episode binge anime series queue" },
    SearchEntry { category: "General", sub_category: "Power & Performance", title: "Prevent System Sleep During Video", description: "Keep display awake and prevent computer standby", keywords: "sleep standby screen saver suspend power" },
    SearchEntry { category: "General", sub_category: "Window & Screen", title: "Always on Top", description: "Keep the player window floating above other desktop applications", keywords: "top topmost float pin floating window" },
    SearchEntry { category: "General", sub_category: "Window & Screen", title: "Window Corner Style (Rectangle / Rounded)", description: "Configure rectangular corners vs rounded corners for tiled and windowed modes", keywords: "corner round square rectangle tile snap border dwm" },
    SearchEntry { category: "General", sub_category: "OSD Diagnostics", title: "OSD Font Size & Notification Placement", description: "Configure translucent on-screen telemetry pills and toast alerts", keywords: "osd overlay pills font text volume timecode duration" },
    SearchEntry { category: "Playback", sub_category: "Time & Seeking", title: "Seek Step Durations", description: "Configure Left/Right arrow jump intervals in seconds", keywords: "seek skip arrows jump step interval seconds" },
    SearchEntry { category: "Playback", sub_category: "Speed & Pitch", title: "Playback Speed & Pitch Correction", description: "Maintain natural voice pitch when speeding up or slowing down", keywords: "speed pitch scaletempo fast slow rate audio" },
    SearchEntry { category: "Playback", sub_category: "Auto-Skip & Chapters", title: "Intro & Outro Auto-Skip", description: "Automatically jump over anime openings and episode intros", keywords: "skip intro opening op ed outro chapters" },
    SearchEntry { category: "Playback", sub_category: "Smart Skip, Trakt & JumpScares", title: "5-Tier Smart Skip, IntroDB, JumpScare & Trakt", description: "AnimeSkip, SkipDB, IntroHater, AniSkip, IntroDB submission, notscare.me & Trakt scrobbling", keywords: "animeskip skipdb introhater aniskip introdb trakt scrobble jumpscare notscare debrid" },
    SearchEntry { category: "Video", sub_category: "Hardware Video Decoder", title: if cfg!(windows) { "Hardware Acceleration (D3D11VA / NVDEC)" } else { "Hardware Acceleration (VA-API / NVDEC)" }, description: "GPU hardware accelerated decoding pipeline", keywords: "hwdec gpu nvdec vaapi d3d11va cuda dxva intel amd nvidia acceleration" },
    SearchEntry { category: "Video", sub_category: "Pixel Scalers & Anime4K", title: "Upscaling & Downscaling Filters", description: "Lanczos, EWA Spline, Bicubic scaling algorithms and deband", keywords: "scaler upscaler lanczos spline bicubic anime4k deband" },
    SearchEntry { category: "Video", sub_category: "Color Adjustments", title: "Brightness, Contrast, Saturation & Gamma", description: "Real-time picture adjustment controls with live preview test card", keywords: "color brightness contrast saturation gamma hue picture" },
    SearchEntry { category: "Audio", sub_category: "Output Device", title: if cfg!(windows) { "Audio Endpoint & WASAPI Exclusive" } else { "Audio Endpoint & Linux Exclusive" }, description: if cfg!(windows) { "Select sound output card and bit-perfect WASAPI mode" } else { "Select sound output card and bit-perfect Linux Exclusive mode" }, keywords: "wasapi linux pipewire alsa exclusive dac soundcard headphones spdif device audio" },
    SearchEntry { category: "Audio", sub_category: "Channels & Surround Matrix", title: "Audio Channels (Stereo / 5.1 / 7.1)", description: "Downmix or passthrough surround speaker channels", keywords: "stereo surround 5.1 7.1 channels downmix passthrough" },
    SearchEntry { category: "Audio", sub_category: "18-Band Equalizer", title: "Graphic Equalizer Presets & Bands", description: "Fine-tune 18-frequency acoustic spectrum", keywords: "eq equalizer bands bass treble acoustic sound rock pop vocal" },
    SearchEntry { category: "Audio", sub_category: "Language & Track Priority", title: "Audio Language Priority & Track Matching", description: "Preferred spoken language tags, surround audio preference, and commentary filters", keywords: "audio language track priority alang english japanese hindi surround commentary" },
    SearchEntry { category: "Subtitles", sub_category: "Font & Typography", title: "Subtitle Font Family & Size", description: "Select font typeface, pt size, bold, italic, and letter spacing", keywords: "font family size pt typography bold italic tracking letter spacing" },
    SearchEntry { category: "Subtitles", sub_category: "Colors, Outlines & Shadow", title: "Subtitle Color, Outlines & Drop Shadow", description: "Text color, outline border, soft glow blur, and drop shadow", keywords: "color outline border blur glow shadow box background yellow white" },
    SearchEntry { category: "Subtitles", sub_category: "Position, Margins & Canvas", title: "Subtitle Position & Letterbox", description: "Vertical placement, horizontal alignment, and letterbox rendering", keywords: "position align top bottom margin letterbox canvas frame" },
    SearchEntry { category: "Subtitles", sub_category: "Engine, ASS & Dual Subtitles", title: "ASS Styling Override & Dual Subtitles", description: "Advanced SubStation Alpha styling override and secondary subtitles", keywords: "ass ssa override dual secondary subtitle styling" },
    SearchEntry { category: "Subtitles", sub_category: "Language Priority & Download", title: "Subtitle Track Priority", description: "Preferred subtitle languages and automated downloader", keywords: "language track priority opensubtitles download english" },
    SearchEntry { category: "Subtitles", sub_category: "Stremio Subtitle Hub", title: "Stremio Subtitle Hub & OpenSubtitles Hash", description: "Query Stremio subtitle addons with 64-bit OpenSubtitles hash and load directly", keywords: "stremio opensubtitles subsource subdl podnapisi hash subtitle addon" },
    SearchEntry { category: "Advanced", sub_category: "Profiles, Backup & Reset", title: "Demuxer Buffer & Custom mpv Options", description: "RAM cache, demuxer readahead, custom parameters, and JSON export", keywords: "buffer cache demuxer ram export import backup reset json" },
];

pub fn get_category_modified_count(category: &str, config: &AppConfig, def: &AppConfig) -> usize {
    match category {
        "General" => {
            let mut c = 0;
            if config.theme_mode != def.theme_mode { c += 1; }
            if config.auto_resume != def.auto_resume { c += 1; }
            if config.auto_load_next_episode != def.auto_load_next_episode { c += 1; }
            if config.always_on_top != def.always_on_top { c += 1; }
            if config.window_corner_style != def.window_corner_style { c += 1; }
            if (config.osd_font_size - def.osd_font_size).abs() > 0.5 { c += 1; }
            c
        }
        "Playback" => {
            let mut c = 0;
            if (config.seek_step_short - def.seek_step_short).abs() > 0.1 { c += 1; }
            if (config.playback_speed - def.playback_speed).abs() > 0.05 { c += 1; }
            c
        }
        "Video" => {
            let mut c = 0;
            if config.hardware_decoding != def.hardware_decoding { c += 1; }
            if config.video_deband != def.video_deband { c += 1; }
            if (config.video_brightness - def.video_brightness).abs() > 0.5 { c += 1; }
            if (config.video_contrast - def.video_contrast).abs() > 0.5 { c += 1; }
            if (config.video_saturation - def.video_saturation).abs() > 0.5 { c += 1; }
            c
        }
        "Audio" => {
            let mut c = 0;
            if config.audio_channels != def.audio_channels { c += 1; }
            if config.wasapi_exclusive != def.wasapi_exclusive { c += 1; }
            if config.eq_enabled != def.eq_enabled { c += 1; }
            if config.audio_languages != def.audio_languages { c += 1; }
            if config.prefer_surround_audio != def.prefer_surround_audio { c += 1; }
            if config.ignore_commentary_audio != def.ignore_commentary_audio { c += 1; }
            c
        }
        "Subtitles" => {
            let mut c = 0;
            if (config.subtitle_font_size - def.subtitle_font_size).abs() > 0.5 { c += 1; }
            if config.subtitle_color != def.subtitle_color { c += 1; }
            if config.subtitle_bold != def.subtitle_bold { c += 1; }
            if config.subtitle_ass_override != def.subtitle_ass_override { c += 1; }
            if (config.subtitle_vertical_pos - def.subtitle_vertical_pos).abs() > 0.5 { c += 1; }
            if config.subtitle_languages != def.subtitle_languages { c += 1; }
            if config.prefer_forced_subtitles != def.prefer_forced_subtitles { c += 1; }
            if config.ignore_sdh_subtitles != def.ignore_sdh_subtitles { c += 1; }
            c
        }
        "Advanced" => {
            let mut c = 0;
            if (config.cache_demuxer_sec - def.cache_demuxer_sec).abs() > 0.5 { c += 1; }
            if config.cache_demuxer_mb != def.cache_demuxer_mb { c += 1; }
            c
        }
        _ => 0,
    }
}

pub struct PreferencesDialog {
    pub active_category: String,
    pub active_sub_category: String,
    pub search_query: String,
    pub expanded_categories: HashSet<String>,
    pub new_preset_name: String,
    pub is_naming_preset: bool,
    pub save_feedback_time: f64,
    pub feedback_message: String,
    pub backup_config: Option<AppConfig>,
    pub eq_channel_tab: usize,
    pub open_floating_surround_eq: bool,
    pub assoc_status_msg: String,
    pub assoc_status_is_err: bool,
    pub open_shortcut_editor_requested: bool,
    pub shortcut_editor: crate::ui::shortcuts_dialog::ShortcutEditorState,
    pub trakt_device_code: std::sync::Arc<std::sync::Mutex<Option<crate::jasp::trakt::TraktDeviceCode>>>,
    pub trakt_status: std::sync::Arc<std::sync::Mutex<String>>,
    pub stremio_addon_input: String,
    pub stremio_results: std::sync::Arc<std::sync::Mutex<Vec<crate::jasp::stremio::StremioSubtitle>>>,
    pub stremio_status: std::sync::Arc<std::sync::Mutex<String>>,
    pub stremio_loading: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Default for PreferencesDialog {
    fn default() -> Self {
        let mut expanded = HashSet::new();
        expanded.insert("General".to_string());
        Self {
            active_category: "General".to_string(),
            active_sub_category: "Basic & Startup".to_string(),
            search_query: String::new(),
            expanded_categories: expanded,
            new_preset_name: String::new(),
            is_naming_preset: false,
            save_feedback_time: 0.0,
            feedback_message: String::new(),
            backup_config: None,
            eq_channel_tab: 0,
            open_floating_surround_eq: false,
            assoc_status_msg: String::new(),
            assoc_status_is_err: false,
            open_shortcut_editor_requested: false,
            shortcut_editor: Default::default(),
            trakt_device_code: std::sync::Arc::new(std::sync::Mutex::new(None)),
            trakt_status: std::sync::Arc::new(std::sync::Mutex::new(String::new())),
            stremio_addon_input: String::new(),
            stremio_results: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            stremio_status: std::sync::Arc::new(std::sync::Mutex::new(String::new())),
            stremio_loading: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }
}

impl PreferencesDialog {
    pub fn new() -> Self {
        Self::default()
    }

    fn apply_quick_profile(
        &mut self,
        profile_id: &str,
        config: &mut AppConfig,
        player: Option<&crate::engine::Player>,
        now_time: f64,
    ) {
        match profile_id {
            "gpu" => {
                let gpu_hw = if cfg!(windows) { "d3d11va-copy" } else { "nvdec" };
                config.hardware_decoding = gpu_hw.to_string();
                config.cache_demuxer_sec = 20.0;
                config.cache_demuxer_mb = 64;
                config.video_deband = true;
                config.video_sharpen = 0.4;
                config.video_sync_mode = "display-resample".to_string();
                config.framedrop_mode = "vo".to_string();
                if let Some(p) = player {
                    p.set_hwdec(gpu_hw);
                    p.set_property_string("deband", "yes");
                }
                self.feedback_message = "Dedicated GPU profile applied".to_string();
            }
            "battery" => {
                config.hardware_decoding = "auto-copy".to_string();
                config.cache_demuxer_sec = 8.0;
                config.cache_demuxer_mb = 24;
                config.video_deband = false;
                config.video_sharpen = 0.0;
                config.video_sync_mode = "audio".to_string();
                config.framedrop_mode = "decoder".to_string();
                if let Some(p) = player {
                    p.set_hwdec("auto-copy");
                    p.set_property_string("deband", "no");
                }
                self.feedback_message = "Battery Saver profile applied".to_string();
            }
            "hifi" => {
                config.audio_channels = "2.0".to_string();
                config.wasapi_exclusive = true;
                config.audio_normalize = false;
                config.eq_enabled = false;
                if let Some(p) = player {
                    p.set_wasapi_exclusive(true);
                    p.set_audio_channels("stereo");
                }
                self.feedback_message = "Audiophile Hi-Fi profile applied".to_string();
            }
            "anime" => {
                config.video_deband = true;
                config.video_sharpen = 0.5;
                config.subtitle_color = "#FFE600".to_string();
                config.subtitle_outline_width = 3.0;
                config.subtitle_bold = true;
                config.subtitle_ass_override = "scale".to_string();
                if let Some(p) = player {
                    p.set_property_string("deband", "yes");
                    p.apply_all_subtitle_settings(config);
                }
                self.feedback_message = "Anime & Clear Art profile applied".to_string();
            }
            _ => {
                *config = AppConfig::default();
                if let Some(p) = player {
                    p.apply_all_subtitle_settings(config);
                    p.set_hwdec(&config.hardware_decoding);
                }
                self.feedback_message = "Factory defaults restored".to_string();
            }
        }
        let _ = config.save();
        self.save_feedback_time = now_time;
    }

    pub fn render(&mut self, ctx: &egui::Context, is_open: &mut bool, config: &mut AppConfig, player: Option<&crate::engine::Player>) -> Option<Rect> {
        if !*is_open {
            self.backup_config = None;
            return None;
        }

        let just_opened = self.backup_config.is_none();
        if just_opened {
            self.backup_config = Some(config.clone());
        }

        self.expanded_categories.insert(self.active_category.clone());

        let mut should_close = false;
        let skin = VortexTheme::current_skin();
        let screen = ctx.content_rect();
        let win_w = (screen.width() - 48.0).clamp(680.0, 980.0);
        let win_h = (screen.height() - 48.0).clamp(480.0, 680.0);
        let default_pos = Pos2::new(
            (screen.center().x - win_w * 0.5).max(screen.left() + 8.0),
            (screen.center().y - win_h * 0.5).max(screen.top() + 8.0),
        );

        let mut win_builder = egui::Window::new("Preferences (F5)")
            .id(egui::Id::new("vortex_preferences_studio_window"))
            .open(is_open)
            .fixed_size([win_w, win_h])
            .resizable(false)
            .collapsible(false)
            .vscroll(false)
            .constrain(true)
            .order(egui::Order::Middle)
            .frame(
                egui::Frame::new()
                    .fill(skin.bg_canvas)
                    .stroke(Stroke::new(1.0, skin.border_light))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(14))
                    .shadow(egui::Shadow {
                        offset: [0, 10],
                        blur: 28,
                        spread: 2,
                        color: Color32::from_black_alpha(190),
                    }),
            );
        if just_opened {
            win_builder = win_builder.current_pos(default_pos);
        } else {
            win_builder = win_builder.default_pos(default_pos);
        }
        let win_resp = win_builder.show(ctx, |ui| {
                ui.set_min_size(Vec2::new((win_w - 28.0).max(652.0), (win_h - 28.0).max(452.0)));
                ui.set_max_size(Vec2::new((win_w - 28.0).max(652.0), (win_h - 28.0).max(452.0)));
                if self.shortcut_editor.capturing_action_id.is_none()
                    && ui.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    should_close = true;
                }

                // Harmonize internal widget styling with the active theme skin (zero animations)
                {
                    ui.style_mut().animation_time = 0.0;
                    let visuals = ui.visuals_mut();
                    visuals.slider_trailing_fill = true;
                    visuals.widgets.inactive.bg_fill = skin.bg_btn;
                    visuals.widgets.inactive.weak_bg_fill = skin.bg_btn;
                    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, skin.border_dark);
                    visuals.widgets.inactive.corner_radius = CornerRadius::same(5);
                    visuals.widgets.hovered.bg_fill = skin.bg_btn_hover;
                    visuals.widgets.hovered.weak_bg_fill = skin.bg_btn_hover;
                    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, skin.border_light);
                    visuals.widgets.hovered.corner_radius = CornerRadius::same(5);
                    visuals.widgets.active.bg_fill = skin.bg_btn_active;
                    visuals.widgets.active.corner_radius = CornerRadius::same(5);
                    visuals.selection.bg_fill = skin.accent_primary.gamma_multiply(0.35);
                    visuals.selection.stroke = Stroke::new(1.0, skin.accent_primary);
                    visuals.extreme_bg_color = skin.bg_canvas;
                }

                // ── Single Unified Header Bar (Title + Search Pill + Quick Profiles Menu) ──
                egui::Frame::new()
                    .fill(skin.bg_titlebar)
                    .stroke(Stroke::new(1.0, skin.border_dark))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);

                            ui.label(RichText::new("Settings").size(14.0).strong().color(skin.text_primary));
                            egui::ComboBox::from_id_salt("pref_header_theme_selector")
                                .selected_text(RichText::new(config.theme_mode.display_name()).size(10.5).color(skin.accent_bright))
                                .width(210.0)
                                .show_ui(ui, |ui| {
                                    for mode in ThemeMode::ALL {
                                        if ui.selectable_label(config.theme_mode == mode, mode.display_name()).clicked() {
                                            config.theme_mode = mode;
                                            VortexTheme::apply(ui.ctx(), mode);
                                        }
                                    }
                                });

                            // Search Input Pill
                            let search_w = (ui.available_width() - 120.0).clamp(160.0, 320.0);
                            ui.label(RichText::new("Find:").size(10.5).strong().color(skin.text_muted));
                            let edit_w = (search_w - 64.0).max(120.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .id(egui::Id::new("pref_search_box"))
                                    .hint_text("Search decoder, subtitles, audio, hotkeys...")
                                    .text_color(skin.text_primary)
                                    .desired_width(edit_w),
                            );
                            if !self.search_query.is_empty() && ui.small_button("✕").clicked() {
                                self.search_query.clear();
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.menu_button(
                                    RichText::new("Profiles  ▾").size(11.5).strong().color(skin.text_primary),
                                    |ui| {
                                        ui.set_min_width(210.0);
                                        let now = ui.ctx().input(|i| i.time);
                                        if ui.button("Dedicated GPU (D3D11VA + Deband)").clicked() {
                                            self.apply_quick_profile("gpu", config, player, now);
                                            ui.close();
                                        }
                                        if ui.button("Battery Saver (Low Power)").clicked() {
                                            self.apply_quick_profile("battery", config, player, now);
                                            ui.close();
                                        }
                                        let hifi_label = if cfg!(windows) { "Audiophile Hi-Fi (WASAPI Exclusive)" } else { "Audiophile Hi-Fi (Linux Exclusive)" };
                                        if ui.button(hifi_label).clicked() {
                                            self.apply_quick_profile("hifi", config, player, now);
                                            ui.close();
                                        }
                                        if ui.button("Anime & Clear Art (Gold Subs + Deband)").clicked() {
                                            self.apply_quick_profile("anime", config, player, now);
                                            ui.close();
                                        }
                                        ui.separator();
                                        if ui.button("↺ Restore Factory Defaults").clicked() {
                                            self.apply_quick_profile("reset", config, player, now);
                                            ui.close();
                                        }
                                    },
                                );
                            });
                        });
                    });
                ui.add_space(6.0);

                let available_h = (ui.available_height() - 52.0).max(280.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), available_h),
                    egui::Layout::left_to_right(egui::Align::TOP),
                    |ui| {
                        // ── Modern Left-Aligned Navigation Rail ──────────────
                        ui.allocate_ui_with_layout(
                            Vec2::new(224.0, available_h),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                            egui::Frame::new()
                                .fill(skin.bg_panel)
                                .stroke(Stroke::new(1.0, skin.border_dark))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(6, 8))
                                .show(ui, |ui| {
                                    ui.set_width(210.0);
                                    ui.set_min_height(available_h - 18.0);
                                    ui.set_max_height(available_h - 18.0);

                                    let tree_sections: &[(&str, &[&str])] = &[
                                        ("General", &["Basic & Startup", "System, Tray & Associations", "Keyboard Shortcuts", "Power & Performance", "Window & Screen", "Mouse & Gestures", "OSD Diagnostics"]),
                                        ("Playback", &["Time & Seeking", "Speed & Pitch", "Auto-Skip & Chapters", "Smart Skip, Trakt & JumpScares", "Loop & End Actions"]),
                                        ("Video", &["Hardware Video Decoder", "Renderer & Presentation", "Pixel Scalers & Anime4K", "HDR & Color Management", "Aspect Ratio & Framing", "Color Adjustments"]),
                                        ("Audio", &["Output Device", "Channels & Surround Matrix", "DSP & Volume Dynamics", "18-Band Equalizer", "Soxr Resampling & ReplayGain", "Language & Track Priority"]),
                                        ("Subtitles", &["Font & Typography", "Colors, Outlines & Shadow", "Position, Margins & Canvas", "Engine, ASS & Dual Subtitles", "Language Priority & Download", "Stremio Subtitle Hub"]),
                                        ("Advanced", &["Streaming & yt-dlp Auth", "Profiles, Backup & Reset"]),
                                    ];

                                    let def_cfg = AppConfig::default();

                                    egui::ScrollArea::vertical()
                                        .id_salt("pref_tree_scroll")
                                        .max_height(available_h - 18.0)
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                                            for (idx, (section, sub_items)) in tree_sections.iter().enumerate() {
                                                if idx > 0 {
                                                    ui.add_space(4.0);
                                                }
                                                let is_section_active = self.active_category == *section;
                                                let is_expanded = self.expanded_categories.contains(*section) || is_section_active;
                                                let mod_cnt = get_category_modified_count(section, config, &def_cfg);

                                                let (hdr_rect, hdr_resp) = ui.allocate_exact_size(
                                                    Vec2::new(208.0, 24.0),
                                                    Sense::click(),
                                                );
                                                if hdr_resp.hovered() {
                                                    ui.painter().rect_filled(hdr_rect, CornerRadius::same(5), skin.bg_btn);
                                                }
                                                let chev = if is_expanded { "▾" } else { "▸" };
                                                let hdr_col = if is_section_active {
                                                    skin.accent_primary
                                                } else {
                                                    skin.text_secondary
                                                };
                                                ui.painter().text(
                                                    Pos2::new(hdr_rect.left() + 8.0, hdr_rect.center().y),
                                                    Align2::LEFT_CENTER,
                                                    format!("{}  {}", chev, section.to_uppercase()),
                                                    FontId::proportional(10.5),
                                                    hdr_col,
                                                );
                                                if mod_cnt > 0 {
                                                    let badge_c = Pos2::new(hdr_rect.right() - 14.0, hdr_rect.center().y);
                                                    ui.painter().circle_filled(badge_c, 7.0, skin.accent_primary.gamma_multiply(0.22));
                                                    ui.painter().text(
                                                        badge_c,
                                                        Align2::CENTER_CENTER,
                                                        format!("{}", mod_cnt),
                                                        FontId::proportional(9.0),
                                                        skin.accent_bright,
                                                    );
                                                }
                                                if hdr_resp.clicked() {
                                                    if is_section_active {
                                                        self.expanded_categories.retain(|c| c == *section);
                                                    } else {
                                                        self.active_category = (*section).to_string();
                                                        if let Some(first_sub) = sub_items.first() {
                                                            self.active_sub_category = (*first_sub).to_string();
                                                        }
                                                        self.expanded_categories.insert((*section).to_string());
                                                    }
                                                }

                                                if is_expanded {
                                                    for sub in *sub_items {
                                                        let is_selected = is_section_active && self.active_sub_category == *sub;
                                                        let (item_r, item_resp) = ui.allocate_exact_size(
                                                            Vec2::new(208.0, 27.0),
                                                            Sense::click(),
                                                        );
                                                        let bg = if is_selected {
                                                            skin.accent_primary.gamma_multiply(0.14)
                                                        } else if item_resp.hovered() {
                                                            skin.bg_btn_hover
                                                        } else {
                                                            Color32::TRANSPARENT
                                                        };
                                                        ui.painter().rect_filled(item_r, CornerRadius::same(6), bg);
                                                        if is_selected {
                                                            ui.painter().rect_stroke(
                                                                item_r,
                                                                CornerRadius::same(6),
                                                                Stroke::new(1.0, skin.accent_primary.gamma_multiply(0.4)),
                                                                StrokeKind::Inside,
                                                            );
                                                            ui.painter().rect_filled(
                                                                Rect::from_min_size(
                                                                    item_r.left_top() + Vec2::new(3.0, 5.0),
                                                                    Vec2::new(3.0, item_r.height() - 10.0),
                                                                ),
                                                                CornerRadius::same(2),
                                                                skin.accent_primary,
                                                            );
                                                        }
                                                        let label_col = if is_selected {
                                                            skin.text_primary
                                                        } else if item_resp.hovered() {
                                                            skin.text_primary
                                                        } else {
                                                            skin.text_secondary
                                                        };
                                                        ui.painter().text(
                                                            Pos2::new(item_r.left() + 14.0, item_r.center().y),
                                                            Align2::LEFT_CENTER,
                                                            *sub,
                                                            FontId::proportional(11.5),
                                                            label_col,
                                                        );
                                                        if item_resp.clicked() {
                                                            self.active_category = (*section).to_string();
                                                            self.active_sub_category = (*sub).to_string();
                                                            self.search_query.clear();
                                                        }
                                                    }
                                                }
                                            }
                                        });
                                });
                        });

                        ui.add_space(10.0);

                        // ── Right Detailed Content Area ─────────────────────────
                        let right_w = (ui.available_width() - 2.0).max(320.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(right_w, available_h),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);

                            egui::ScrollArea::vertical()
                                .id_salt("pref_content_scroll")
                                .max_height(available_h)
                                .auto_shrink([false, false])
                                .min_scrolled_height(available_h)
                                .show(ui, |ui| {
                                    let query = self.search_query.trim().to_lowercase();
                                    if !query.is_empty() {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(format!("Search results for \"{}\"", self.search_query)).strong().color(skin.text_primary).size(14.5));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.button("Clear Search").clicked() {
                                                    self.search_query.clear();
                                                }
                                            });
                                        });
                                        row_divider(ui, &skin);

                                        let mut match_count = 0;
                                        for item in SEARCH_DATABASE {
                                            if item.title.to_lowercase().contains(&query)
                                                || item.description.to_lowercase().contains(&query)
                                                || item.category.to_lowercase().contains(&query)
                                                || item.sub_category.to_lowercase().contains(&query)
                                                || item.keywords.contains(&query)
                                            {
                                                match_count += 1;
                                                settings_card(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.vertical(|ui| {
                                                            ui.set_max_width((ui.available_width() - 135.0).max(160.0));
                                                            ui.label(RichText::new(format!("{}  /  {}", item.category, item.sub_category)).size(10.0).color(skin.accent_primary));
                                                            ui.label(RichText::new(item.title).size(13.0).strong().color(skin.text_primary));
                                                            ui.add(egui::Label::new(RichText::new(item.description).size(11.0).color(skin.text_muted)).wrap());
                                                        });
                                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                            let jump_btn = ui.add(
                                                                egui::Button::new(RichText::new("Open Page →").size(11.5).color(skin.accent_primary))
                                                                    .fill(skin.bg_btn)
                                                                    .stroke(Stroke::new(1.0, skin.border_light))
                                                                    .corner_radius(CornerRadius::same(5)),
                                                            );
                                                            if jump_btn.clicked() {
                                                                self.active_category = item.category.to_string();
                                                                self.active_sub_category = item.sub_category.to_string();
                                                                self.expanded_categories.insert(item.category.to_string());
                                                                self.search_query.clear();
                                                            }
                                                        });
                                                    });
                                                });
                                                ui.add_space(4.0);
                                            }
                                        }

                                        if match_count == 0 {
                                            settings_card(ui, |ui| {
                                                ui.label(RichText::new(format!("No settings matched \"{}\". Try 'decoder', 'subtitles', 'tray', 'hotkeys', or 'cache'.", query)).color(skin.text_secondary).size(11.5));
                                            });
                                        }
                                        ui.add_space(6.0);
                                    }

                                if query.is_empty() {
                                    match (self.active_category.as_str(), self.active_sub_category.as_str()) {
                                    // ──────────────────────────────────────────────
                                    // 1. GENERAL
                                    // ──────────────────────────────────────────────
                                    ("General", "Basic & Startup") => {
                                        section_header(ui, "General  ›  Basic & Startup", "Basic & Startup", "Configure visual theme palette, resume playback behavior, and startup window options.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Theme Palette & Skin", "Aesthetic color theme for all window frames and dialogs", |ui| {
                                                egui::ComboBox::from_id_salt("theme_selector")
                                                    .selected_text(config.theme_mode.display_name())
                                                    .show_ui(ui, |ui| {
                                                        for mode in ThemeMode::ALL {
                                                            if ui.selectable_label(config.theme_mode == mode, mode.display_name()).clicked() {
                                                                config.theme_mode = mode;
                                                                VortexTheme::apply(ui.ctx(), mode);
                                                            }
                                                        }
                                                    });
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Auto-Resume Playback", "Remember and automatically seek to the last played timestamp upon opening media", |ui| {
                                                fluent_switch(ui, &mut config.auto_resume);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Auto-Queue Neighboring Episodes", "Automatically scan the folder for next episodes and append them to playlist", |ui| {
                                                fluent_switch(ui, &mut config.auto_load_next_episode);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Show Recent Files on Idle", "Display interactive recent media history cards when idle with no file loaded", |ui| {
                                                fluent_switch(ui, &mut config.show_recent_on_idle);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Restore Previous Playlist on Direct Launch", "Restore previous playlist only when launching player directly without opening a media file (switched OFF by default)", |ui| {
                                                fluent_switch(ui, &mut config.restore_last_playlist);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Single-Instance Mode (Reuse Window)", "Forward Explorer/CLI files into the running window; turn OFF or use --new-instance to run multiple players", |ui| {
                                                fluent_switch(ui, &mut config.single_instance);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Windows System Tray Icon", "Keep a notification tray icon with quick playback & restore controls", |ui| {
                                                fluent_switch(ui, &mut config.system_tray_enabled);
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Mouse Double-Click Action", "Primary action performed when double clicking anywhere on the video area", |ui| {
                                                egui::ComboBox::from_id_salt("double_click_pref_basic")
                                                    .selected_text(match config.double_click_action {
                                                        DoubleClickAction::ToggleFullscreen => "Toggle Fullscreen",
                                                        DoubleClickAction::PlayPause => "Play / Pause",
                                                        DoubleClickAction::MaximizeRestore => "Maximize / Restore Window",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.double_click_action, DoubleClickAction::ToggleFullscreen, "Toggle Fullscreen");
                                                        ui.selectable_value(&mut config.double_click_action, DoubleClickAction::PlayPause, "Play / Pause");
                                                        ui.selectable_value(&mut config.double_click_action, DoubleClickAction::MaximizeRestore, "Maximize / Restore Window");
                                                    });
                                            });
                                        });
                                    }
                                    ("General", "System, Tray & Associations") => {
                                        section_header(ui, "General  ›  System, Tray & Associations", "System, Tray & File Associations", "Configure multi-instance window policy, Windows notification tray, file associations, and Discord status.");
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Window Instances & Explorer Launches").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            settings_row(ui, "Single-Instance Mode", "Open new files inside the active VortexPlayer window (disable to always open multiple windows like PotPlayer)", |ui| {
                                                fluent_switch(ui, &mut config.single_instance);
                                            });
                                            if config.single_instance {
                                                ui.separator();
                                                settings_row(ui, "Enqueue Opened Files Instead of Replacing", "Append newly opened files to the current playlist queue instead of interrupting active playback", |ui| {
                                                    fluent_switch(ui, &mut config.single_instance_enqueue);
                                                });
                                            }
                                            ui.separator();
                                            settings_row(ui, "New Independent Window", "Launch an additional VortexPlayer window alongside the current one (--new-instance)", |ui| {
                                                if ui.button("Open New Window").clicked() {
                                                    if let Ok(exe) = std::env::current_exe() {
                                                        let _ = std::process::Command::new(exe).arg("--new-instance").spawn();
                                                    }
                                                }
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Notification Tray & Shell Controls").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            settings_row(ui, "Enable System Tray Icon", "Show VortexPlayer icon in the Windows notification area with right-click playback menu", |ui| {
                                                fluent_switch(ui, &mut config.system_tray_enabled);
                                            });
                                            if config.system_tray_enabled {
                                                ui.separator();
                                                settings_row(ui, "Minimize to Tray on Window Close", "Hide player to tray when clicking the titlebar Close button (use Tray -> Quit or Menu -> Exit to close)", |ui| {
                                                    fluent_switch(ui, &mut config.minimize_to_tray_on_close);
                                                });
                                            }
                                            ui.separator();
                                            settings_row(ui, "Windows Media Controls (SMTC)", "Integrate now-playing overlay and hardware media keys", |ui| {
                                                fluent_switch(ui, &mut config.smtc_enabled);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Taskbar Thumbnail Toolbar & Progress", "Show Prev/Play/Next mini buttons and playback progress on the Windows taskbar", |ui| {
                                                fluent_switch(ui, &mut config.taskbar_controls_enabled);
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Windows File Associations (Per-User HKCU)").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.label(RichText::new("Register VortexPlayer in Windows 'Open with', Explorer context menu ('Enqueue in VortexPlayer'), and HKCU ProgIDs without admin rights.").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                            ui.add_space(4.0);
                                            ui.horizontal_wrapped(|ui| {
                                                use crate::platform::AssocCategory;
                                                if ui.button("Register Video Formats").clicked() {
                                                    match crate::platform::register_file_associations(AssocCategory::Video) {
                                                        Ok(n) => {
                                                            self.assoc_status_msg = format!("✓ Registered {} video extensions (.mkv, .mp4, .avi, .webm...)", n);
                                                            self.assoc_status_is_err = false;
                                                        }
                                                        Err(e) => {
                                                            self.assoc_status_msg = format!("✖ {}", e);
                                                            self.assoc_status_is_err = true;
                                                        }
                                                    }
                                                }
                                                if ui.button("Register Audio Formats").clicked() {
                                                    match crate::platform::register_file_associations(AssocCategory::Audio) {
                                                        Ok(n) => {
                                                            self.assoc_status_msg = format!("✓ Registered {} audio extensions (.flac, .mp3, .wav, .opus...)", n);
                                                            self.assoc_status_is_err = false;
                                                        }
                                                        Err(e) => {
                                                            self.assoc_status_msg = format!("✖ {}", e);
                                                            self.assoc_status_is_err = true;
                                                        }
                                                    }
                                                }
                                                if ui.button("Register Playlists").clicked() {
                                                    match crate::platform::register_file_associations(AssocCategory::Playlists) {
                                                        Ok(n) => {
                                                            self.assoc_status_msg = format!("✓ Registered {} playlist formats (.m3u, .m3u8, .dpl, .pls)", n);
                                                            self.assoc_status_is_err = false;
                                                        }
                                                        Err(e) => {
                                                            self.assoc_status_msg = format!("✖ {}", e);
                                                            self.assoc_status_is_err = true;
                                                        }
                                                    }
                                                }
                                                if ui.button("Register All Supported").clicked() {
                                                    match crate::platform::register_file_associations(AssocCategory::All) {
                                                        Ok(n) => {
                                                            self.assoc_status_msg = format!("✓ Registered {} file associations + Explorer Enqueue menu", n);
                                                            self.assoc_status_is_err = false;
                                                        }
                                                        Err(e) => {
                                                            self.assoc_status_msg = format!("✖ {}", e);
                                                            self.assoc_status_is_err = true;
                                                        }
                                                    }
                                                }
                                                if ui.button("Unregister All").clicked() {
                                                    match crate::platform::unregister_file_associations() {
                                                        Ok(()) => {
                                                            self.assoc_status_msg = "Removed VortexPlayer HKCU file associations.".to_string();
                                                            self.assoc_status_is_err = false;
                                                        }
                                                        Err(e) => {
                                                            self.assoc_status_msg = format!("✖ {}", e);
                                                            self.assoc_status_is_err = true;
                                                        }
                                                    }
                                                }
                                                if ui.button("Windows Default Apps...").clicked() {
                                                    crate::platform::open_windows_default_apps();
                                                }
                                            });
                                            if !self.assoc_status_msg.is_empty() {
                                                let col = if self.assoc_status_is_err {
                                                    Color32::from_rgb(245, 110, 110)
                                                } else {
                                                    Color32::from_rgb(90, 220, 140)
                                                };
                                                ui.label(RichText::new(&self.assoc_status_msg).size(11.0).color(col));
                                            }
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Discord Rich Presence").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            settings_row(ui, "Broadcast Playback Status to Discord", "Display active video/music title and playback progress on your Discord profile", |ui| {
                                                fluent_switch(ui, &mut config.discord_rpc_enabled);
                                            });
                                            if config.discord_rpc_enabled {
                                                ui.separator();
                                                settings_row(ui, "Privacy Display Mode", "Control how much media detail is shared with Discord", |ui| {
                                                    egui::ComboBox::from_id_salt("discord_privacy_pref")
                                                        .selected_text(match config.discord_privacy_mode.as_str() {
                                                            "TitleOnly" => "Title Only",
                                                            "Hidden" => "Generic Activity Only",
                                                            _ => "Full Details (Title + Progress)",
                                                        })
                                                        .show_ui(ui, |ui| {
                                                            ui.selectable_value(&mut config.discord_privacy_mode, "FullDetails".to_string(), "Full Details (Title + Progress)");
                                                            ui.selectable_value(&mut config.discord_privacy_mode, "TitleOnly".to_string(), "Title Only");
                                                            ui.selectable_value(&mut config.discord_privacy_mode, "Hidden".to_string(), "Generic Activity Only");
                                                        });
                                                });
                                            }
                                        });
                                    }
                                    ("General", "Keyboard Shortcuts") => {
                                        section_header(ui, "General  ›  Keyboard Shortcuts", "Keyboard Shortcuts & Custom Keybinder", "Search any player command, click any binding to assign a custom shortcut, or reset back to defaults.");
                                        settings_card(ui, |ui| {
                                            ui.set_min_height(380.0);
                                            crate::ui::shortcuts_dialog::render_shortcut_editor_contents(
                                                ui,
                                                &mut self.shortcut_editor,
                                                config,
                                            );
                                        });
                                    }
                                    ("General", "Power & Performance") => {
                                        section_header(ui, "General  ›  Power & Performance", "Power & Performance", "Control GPU frame pacing, foreground/background refresh rates, and power conservation.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Active Interaction FPS", "Target refresh rate during window dragging, hovering, and interactive UI controls", |ui| {
                                                egui::ComboBox::from_id_salt("fps_interaction_combo")
                                                    .selected_text(format!("{} FPS", config.fps_interaction))
                                                    .show_ui(ui, |ui| {
                                                        for &f in &[15, 30, 60, 120, 144] {
                                                            ui.selectable_value(&mut config.fps_interaction, f, format!("{} FPS", f));
                                                        }
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Active Playback FPS", "Foreground playback and timeline progress refresh rate", |ui| {
                                                egui::ComboBox::from_id_salt("fps_playback_combo")
                                                    .selected_text(format!("{} FPS", config.fps_playback))
                                                    .show_ui(ui, |ui| {
                                                        for &f in &[5, 10, 15, 24, 30, 60] {
                                                            ui.selectable_value(&mut config.fps_playback, f, format!("{} FPS", f));
                                                        }
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Background Playback FPS", "Refresh rate when media player is behind other active application windows", |ui| {
                                                egui::ComboBox::from_id_salt("fps_background_combo")
                                                    .selected_text(format!("{} FPS", config.fps_background))
                                                    .show_ui(ui, |ui| {
                                                        for &f in &[1, 5, 10, 15, 30] {
                                                            ui.selectable_value(&mut config.fps_background, f, format!("{} FPS", f));
                                                        }
                                                    });
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Zero-GPU Minimized Mode", "Put GPU pipeline to complete 0.0W sleep when minimized to taskbar while preserving audio", |ui| {
                                                fluent_switch(ui, &mut config.zero_gpu_minimized);
                                            });
                                        });
                                    }
                                    ("General", "Window & Screen") => {
                                        section_header(ui, "General  ›  Window & Screen", "Window & Screen", "Manage window dimensions, positioning memory, and always-on-top behavior.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Always on Top", "Keep the player window pinned above all other desktop applications", |ui| {
                                                fluent_switch(ui, &mut config.always_on_top);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Remember Window Size & Position", "Restore last closed window dimensions and desktop screen coordinates", |ui| {
                                                fluent_switch(ui, &mut config.remember_window_size);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Default Window Width", "Default width in pixels when opening without saved dimensions", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.window_width).range(640.0..=3840.0).suffix(" px"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Default Window Height", "Default height in pixels when opening without saved dimensions", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.window_height).range(400.0..=2160.0).suffix(" px"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Window Corner Appearance", "Window corner styling in desktop and Windows tile / snap mode", |ui| {
                                                egui::ComboBox::from_id_salt("corner_style_pref")
                                                    .selected_text(match config.window_corner_style.as_str() {
                                                        "square" | "rectangle" => "Always Square / Rectangle (No rounded corners)",
                                                        "rounded" => "Always Rounded",
                                                        _ => "Auto (Square when Tiled/Maximized, Rounded when Floating)",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        if ui.selectable_label(config.window_corner_style == "auto", "Auto (Square when Tiled/Maximized, Rounded when Floating)").clicked() {
                                                             config.window_corner_style = "auto".to_string();
                                                             crate::platform::set_window_corner_style("auto");
                                                        }
                                                        if ui.selectable_label(config.window_corner_style == "square", "Always Square / Rectangle (No rounded corners)").clicked() {
                                                             config.window_corner_style = "square".to_string();
                                                             crate::platform::set_window_corner_style("square");
                                                        }
                                                        if ui.selectable_label(config.window_corner_style == "rounded", "Always Rounded").clicked() {
                                                             config.window_corner_style = "rounded".to_string();
                                                             crate::platform::set_window_corner_style("rounded");
                                                        }
                                                    });
                                            });
                                        });
                                    }
                                    ("General", "Mouse & Gestures") => {
                                        section_header(ui, "General  ›  Mouse & Gestures", "Mouse & Gestures", "Map mouse buttons, wheel scrolling, and pointer gestures to player commands.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Left Double Click", "Action when double-clicking on video canvas", |ui| {
                                                egui::ComboBox::from_id_salt("double_click_pref")
                                                    .selected_text(match config.double_click_action {
                                                        DoubleClickAction::ToggleFullscreen => "Toggle Fullscreen",
                                                        DoubleClickAction::PlayPause => "Play / Pause",
                                                        DoubleClickAction::MaximizeRestore => "Maximize / Restore Window",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.double_click_action, DoubleClickAction::ToggleFullscreen, "Toggle Fullscreen");
                                                        ui.selectable_value(&mut config.double_click_action, DoubleClickAction::PlayPause, "Play / Pause");
                                                        ui.selectable_value(&mut config.double_click_action, DoubleClickAction::MaximizeRestore, "Maximize / Restore Window");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Middle Click (Wheel Button)", "Action when clicking the mouse wheel button", |ui| {
                                                egui::ComboBox::from_id_salt("middle_click_pref")
                                                    .selected_text(&config.mouse_middle_click_action)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.mouse_middle_click_action, "Mute".to_string(), "Toggle Mute");
                                                        ui.selectable_value(&mut config.mouse_middle_click_action, "PlayPause".to_string(), "Play / Pause");
                                                        ui.selectable_value(&mut config.mouse_middle_click_action, "100PercentSize".to_string(), "Resize to 100% Video Resolution");
                                                        ui.selectable_value(&mut config.mouse_middle_click_action, "Fullscreen".to_string(), "Toggle Fullscreen");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Mouse Wheel Action", "Action when scrolling the wheel over video viewport", |ui| {
                                                egui::ComboBox::from_id_salt("wheel_action_pref")
                                                    .selected_text(&config.mouse_wheel_action)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.mouse_wheel_action, "Volume".to_string(), "Adjust Volume (±2% / ±5%)");
                                                        ui.selectable_value(&mut config.mouse_wheel_action, "Seek".to_string(), "Seek Timeline (±5s)");
                                                        ui.selectable_value(&mut config.mouse_wheel_action, "Speed".to_string(), "Adjust Speed (±0.1x)");
                                                        ui.selectable_value(&mut config.mouse_wheel_action, "SubtitleDelay".to_string(), "Adjust Subtitle Delay (±0.05s)");
                                                    });
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Fixed Pointer Navigation").size(12.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.label(RichText::new("• Left Single Click: Play / Pause on video canvas").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                            ui.label(RichText::new("• Right Click: Open Context Menu with full cascade tree").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                            ui.label(RichText::new("• Top Bar Drag in Fullscreen: Switch to windowed mode and drag window").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                        });
                                    }
                                    ("General", "OSD Diagnostics") => {
                                        section_header(ui, "General  ›  OSD Diagnostics", "OSD Diagnostics", "Configure on-screen notifications, seekbar hover scrubbing, and diagnostic HUD.");
                                        render_osd_preview(ui, config);
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "OSD Notification Duration", "Duration in milliseconds that status alerts stay visible", |ui| {
                                                ui.add(egui::Slider::new(&mut config.osd_duration_ms, 500..=5000).suffix(" ms"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "OSD Font Size", "Typography scale for status notifications and timecode overlays", |ui| {
                                                ui.add(egui::Slider::new(&mut config.osd_font_size, 12.0..=36.0).suffix(" pt"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Seekbar Hover Thumbnail Scrubbing", "Show real-time preview card when hovering over the progress bar", |ui| {
                                                fluent_switch(ui, &mut config.show_seekbar_thumbnail);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Toast Notification Placement", "Screen position and layout for floating status cards", |ui| {
                                                egui::ComboBox::from_id_salt("pref_toast_position_combo")
                                                    .selected_text(config.toast_position.display_name())
                                                    .width(170.0)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(
                                                            &mut config.toast_position,
                                                            crate::config::ToastPosition::BottomRight,
                                                            "Bottom-Right (Auto-Avoid)",
                                                        );
                                                        ui.selectable_value(
                                                            &mut config.toast_position,
                                                            crate::config::ToastPosition::BottomLeft,
                                                            "Bottom-Left (Dock)",
                                                        );
                                                        ui.selectable_value(
                                                            &mut config.toast_position,
                                                            crate::config::ToastPosition::TopRight,
                                                            "Top-Right (Notification Hub)",
                                                        );
                                                    });
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Real-time Diagnostics Overlay (Tab Key)").size(11.5).strong().color(VortexTheme::current_skin().accent_primary));
                                            ui.label(RichText::new("Pressing Tab renders the Vortex technical telemetry overlay with real-time stats:\n• Video Codec, Hardware Decoder, Resolution, Framerate, Dropped Frames\n• Audio Codec, Channel Layout, Sample Rate, Bitrate, Buffer Latency").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                        });
                                    }

                                    // ──────────────────────────────────────────────
                                    // 2. PLAYBACK
                                    // ──────────────────────────────────────────────
                                    ("Playback", "Time & Seeking") => {
                                        section_header(ui, "Playback  ›  Time & Seeking", "Time & Seeking", "Customize keyboard arrow seek steps and adaptive timeline pacing.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Short Seek Step (← / →)", "Fine seek step duration in seconds", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.seek_step_short).range(1.0..=60.0).suffix(" s"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Medium Seek Step (Ctrl + ← / →)", "Standard scene navigation step in seconds", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.seek_step_medium).range(5.0..=120.0).suffix(" s"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Long Seek Step (Shift + ← / →)", "Large chapter jump interval in seconds", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.seek_step_long).range(10.0..=300.0).suffix(" s"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Huge Seek Step (Ctrl + Shift + ← / →)", "Massive timeline leap interval in seconds", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.seek_step_huge).range(30.0..=600.0).suffix(" s"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Adaptive Seek Scaling", "Scale seek interval dynamically based on total media duration", |ui| {
                                                fluent_switch(ui, &mut config.adaptive_seek);
                                            });
                                        });
                                    }
                                    ("Playback", "Speed & Pitch") => {
                                        section_header(ui, "Playback  ›  Speed & Pitch", "Speed & Pitch", "Adjust playback rate and configure pitch preservation DSP.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Current Playback Speed", "Realtime playback multiplier (0.1x to 4.0x)", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.playback_speed, 0.1..=4.0).suffix("x"));
                                                    if ui.button("1.0x Reset").clicked() {
                                                        config.playback_speed = 1.0;
                                                    }
                                                });
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Intelligent Pitch Preservation").size(12.0).strong().color(VortexTheme::current_skin().accent_primary));
                                            ui.label(RichText::new("VortexPlayer employs Scaletempo2 and Rubberband DSP to maintain crystal-clear vocal timbre and pitch fidelity at any accelerated or decelerated speed.").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                        });
                                    }
                                    ("Playback", "Auto-Skip & Chapters") => {
                                        section_header(ui, "Playback  ›  Auto-Skip & Chapters", "Auto-Skip & Chapters", "Automatically bypass opening themes, recaps, and closing credit sequences.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Enable Intro Auto-Skip", "Skip first N seconds of anime/series episodes automatically", |ui| {
                                                fluent_switch(ui, &mut config.skip_intro_enabled);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Opening / Intro Duration", "Number of seconds to skip at start of each track", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.skip_intro_sec).range(0.0..=300.0).suffix(" s"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Ending / Outro Duration", "Number of seconds to skip before file ends", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.skip_outro_sec).range(0.0..=300.0).suffix(" s"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Auto-Skip Chapters by Title", "Automatically skip chapters matching intro, OP, ED, recap, or credits keywords", |ui| {
                                                fluent_switch(ui, &mut config.skip_chapters_enabled);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Chapter Skip Keywords", "Semicolon-separated keywords (e.g. opening;begin;ending;intro;credits;op;ed;)", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.skip_chapter_titles).desired_width(280.0));
                                            });
                                        });
                                    }
                                    ("Playback", "Smart Skip, Trakt & JumpScares") => {
                                        section_header(ui, "Playback  ›  Smart Skip, Trakt & JumpScares", "5-Tier Smart Skip, JumpScare & Trakt.tv", "AnimeSkip, SkipDB, IntroHater, AniSkip, IntroDB submission, notscare.me warnings, and Trakt OAuth2 scrobbling.");
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("5-Tier Smart Skip (AnimeSkip → SkipDB → IntroHater → AniSkip → IntroDB)").size(12.5).strong().color(VortexTheme::current_skin().accent_primary));
                                            ui.add_space(4.0);
                                            settings_row(ui, "Enable 5-Tier Smart Skip", "Automatically query community skip databases when opening episodes", |ui| {
                                                fluent_switch(ui, &mut config.jasp_smart_skip_enabled);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Auto-Skip Detected Segments", "Jump over detected intros/outros automatically instead of showing the Skip button", |ui| {
                                                fluent_switch(ui, &mut config.jasp_smart_skip_auto);
                                            });
                                            ui.separator();
                                            settings_row(ui, "IntroHater Debrid API Key", "TorBox / Real-Debrid / AllDebrid / Premiumize API key for IntroHater", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.jasp_introhater_key).password(true).desired_width(240.0));
                                            });
                                            ui.separator();
                                            settings_row(ui, "IntroDB API Key (idb_...)", "Required for manual or automatic intro timestamp submissions to IntroDB", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.jasp_introdb_key).password(true).desired_width(240.0));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Auto-Submit Intros to IntroDB", "Contribute AnimeSkip / IntroHater intro timestamps to IntroDB automatically", |ui| {
                                                fluent_switch(ui, &mut config.jasp_introdb_auto_submit);
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("JumpScare Protection (notscare.me)").size(12.5).strong().color(Color32::from_rgb(255, 110, 90)));
                                            ui.add_space(4.0);
                                            settings_row(ui, "Enable Jump Scare Warnings", "Show a countdown alert 4s before a community-reported jump scare", |ui| {
                                                fluent_switch(ui, &mut config.jasp_jumpscare_enabled);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Auto-Skip Jump Scares", "Automatically jump 2.5s past upcoming jump scares", |ui| {
                                                fluent_switch(ui, &mut config.jasp_jumpscare_auto_skip);
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Trakt.tv Scrobbling & OAuth2").size(12.5).strong().color(Color32::from_rgb(237, 28, 36)));
                                            ui.add_space(4.0);
                                            settings_row(ui, "Enable Trakt Scrobbling", "Sync play/pause state and auto-scrobble at 80% completion", |ui| {
                                                fluent_switch(ui, &mut config.jasp_trakt_enabled);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Trakt Client ID", "From trakt.tv/oauth/applications", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.jasp_trakt_client_id).desired_width(240.0));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Trakt Client Secret", "From trakt.tv/oauth/applications", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.jasp_trakt_client_secret).password(true).desired_width(240.0));
                                            });
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                let connected = !config.jasp_trakt_access_token.trim().is_empty();
                                                if ui.button(if connected { "🔄 Re-Authorize Trakt" } else { "🔐 Connect Trakt (Device Code)" }).clicked() {
                                                    let cid = config.jasp_trakt_client_id.clone();
                                                    let dc_arc = std::sync::Arc::clone(&self.trakt_device_code);
                                                    let st_arc = std::sync::Arc::clone(&self.trakt_status);
                                                    std::thread::spawn(move || {
                                                        match crate::jasp::trakt::generate_device_code(&cid) {
                                                            Ok(dc) => {
                                                                if let Ok(mut s) = st_arc.lock() {
                                                                    *s = format!("Go to {} and enter code: {}", dc.verification_url, dc.user_code);
                                                                }
                                                                if let Ok(mut g) = dc_arc.lock() {
                                                                    *g = Some(dc);
                                                                }
                                                            }
                                                            Err(e) => {
                                                                if let Ok(mut s) = st_arc.lock() {
                                                                    *s = e;
                                                                }
                                                            }
                                                        }
                                                    });
                                                }
                                                let has_pending_dc = self.trakt_device_code.lock().map(|g| g.is_some()).unwrap_or(false);
                                                if has_pending_dc && ui.button("✓ Complete Authorization").clicked() {
                                                    let dc_opt = self.trakt_device_code.lock().ok().and_then(|g| g.clone());
                                                    if let Some(dc) = dc_opt {
                                                        let cid = config.jasp_trakt_client_id.clone();
                                                        let csec = config.jasp_trakt_client_secret.clone();
                                                        let st_arc = std::sync::Arc::clone(&self.trakt_status);
                                                        let dc_arc = std::sync::Arc::clone(&self.trakt_device_code);
                                                        let tok_slot = ui.ctx().data_mut(|d| {
                                                            d.get_temp_mut_or_default::<std::sync::Arc<std::sync::Mutex<Option<crate::jasp::trakt::TraktToken>>>>(egui::Id::new("trakt_token_slot")).clone()
                                                        });
                                                        if let Ok(mut s) = st_arc.lock() { *s = "Checking authorization...".to_string(); }
                                                        let ctx_c = ui.ctx().clone();
                                                        std::thread::spawn(move || {
                                                            match crate::jasp::trakt::poll_device_token(&dc.device_code, &cid, &csec) {
                                                                Ok(Some(tok)) => {
                                                                    if let Ok(mut slot) = tok_slot.lock() { *slot = Some(tok); }
                                                                    if let Ok(mut g) = dc_arc.lock() { *g = None; }
                                                                    if let Ok(mut s) = st_arc.lock() { *s = "Trakt connected!".to_string(); }
                                                                }
                                                                Ok(None) => {
                                                                    if let Ok(mut s) = st_arc.lock() { *s = "Still waiting for activation on trakt.tv/activate...".to_string(); }
                                                                }
                                                                Err(e) => {
                                                                    if let Ok(mut s) = st_arc.lock() { *s = e; }
                                                                }
                                                            }
                                                            ctx_c.request_repaint();
                                                        });
                                                    }
                                                }
                                                let completed_tok = ui.ctx()
                                                    .data(|d| d.get_temp::<std::sync::Arc<std::sync::Mutex<Option<crate::jasp::trakt::TraktToken>>>>(egui::Id::new("trakt_token_slot")))
                                                    .and_then(|slot| slot.lock().ok().and_then(|mut g| g.take()));
                                                if let Some(tok) = completed_tok {
                                                    config.jasp_trakt_access_token = tok.access_token;
                                                    config.jasp_trakt_refresh_token = tok.refresh_token;
                                                    let _ = config.save();
                                                }
                                                if connected && ui.button("Disconnect").clicked() {
                                                    config.jasp_trakt_access_token.clear();
                                                    config.jasp_trakt_refresh_token.clear();
                                                }
                                            });
                                            if let Ok(st) = self.trakt_status.lock() {
                                                if !st.is_empty() {
                                                    ui.add_space(4.0);
                                                    ui.label(RichText::new(st.as_str()).size(11.0).color(VortexTheme::current_skin().accent_primary));
                                                }
                                            }
                                        });
                                    }
                                    ("Playback", "Loop & End Actions") => {
                                        section_header(ui, "Playback  ›  Loop & End Actions", "Loop & End Actions", "Configure player and PC power actions when playlist playback completes.");
                                        settings_card(ui, |ui| {
                                            ui.radio_value(&mut config.playlist_end_action, PlaylistEndAction::ShowHomeScreen, "Show Idle Home Screen");
                                            ui.radio_value(&mut config.playlist_end_action, PlaylistEndAction::RepeatPlaylist, "Repeat Entire Playlist Continuously");
                                            ui.radio_value(&mut config.playlist_end_action, PlaylistEndAction::StopPlayback, "Stop and Retain Final Frame");
                                            ui.radio_value(&mut config.playlist_end_action, PlaylistEndAction::ClosePlayer, "Close VortexPlayer Immediately");
                                            ui.radio_value(&mut config.playlist_end_action, PlaylistEndAction::SleepPC, "Put Computer to Sleep / Standby Mode");
                                            ui.radio_value(&mut config.playlist_end_action, PlaylistEndAction::ShutdownPC, "Shutdown Computer (with 60-second cancel countdown)");
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Restore Previous Playlist on Direct Launch", "When opening the player directly (without clicking a media file), reload items from previous session", |ui| {
                                                fluent_switch(ui, &mut config.restore_last_playlist);
                                            });
                                        });
                                    }

                                    // ──────────────────────────────────────────────
                                    // 3. VIDEO
                                    // ──────────────────────────────────────────────
                                    ("Video", "Hardware Video Decoder") => {
                                        section_header(ui, "Video  ›  Hardware Video Decoder", "Hardware Video Decoder", "Configure low-overhead GPU hardware decoding interfaces.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Hardware Decoder API", "GPU hardware acceleration backend", |ui| {
                                                egui::ComboBox::from_id_salt("hwdec_pref")
                                                    .selected_text(&config.hardware_decoding)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.hardware_decoding, "auto-copy".to_string(), "Auto Copy (Safe GPU Decode • Recommended)");
                                                        #[cfg(windows)]
                                                        ui.selectable_value(&mut config.hardware_decoding, "d3d11va-copy".to_string(), "Direct3D 11 Copy (Optimal RAM & Speed)");
                                                        ui.selectable_value(&mut config.hardware_decoding, "nvdec".to_string(), "NVIDIA NVDEC Direct (CUDA • Best 4K HDR, Restart)");
                                                        ui.selectable_value(&mut config.hardware_decoding, "nvdec-copy".to_string(), "NVIDIA NVDEC Copy (CUDA)");
                                                        #[cfg(windows)]
                                                        ui.selectable_value(&mut config.hardware_decoding, "d3d11va".to_string(), "Direct3D 11 (Uses Safe Copy on OpenGL)");
                                                        #[cfg(not(windows))]
                                                        {
                                                            ui.selectable_value(&mut config.hardware_decoding, "vaapi".to_string(), "VA-API Direct (Intel / AMD)");
                                                            ui.selectable_value(&mut config.hardware_decoding, "vaapi-copy".to_string(), "VA-API Copy (Intel / AMD)");
                                                        }
                                                        ui.selectable_value(&mut config.hardware_decoding, "auto-safe".to_string(), "Auto Safe (Legacy)");
                                                        ui.selectable_value(&mut config.hardware_decoding, "no".to_string(), "Software Decoding (CPU)");
                                                    });
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Intelligent Decoder Failover").size(12.0).strong().color(VortexTheme::current_skin().accent_primary));
                                            let failover_msg = if cfg!(windows) {
                                                "'Auto Copy' automatically selects Direct3D 11 / NVDEC hardware pipelines. For 4K UHD HDR on NVIDIA, use 'NVIDIA NVDEC Direct (CUDA)' for zero-copy VRAM playback."
                                            } else {
                                                "'Auto Copy' automatically selects VA-API / NVDEC hardware pipelines. For 4K UHD HDR on NVIDIA, use 'NVIDIA NVDEC Direct (CUDA)' for zero-copy VRAM playback."
                                            };
                                            ui.label(RichText::new(failover_msg).size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                        });
                                    }
                                    ("Video", "Renderer & Presentation") => {
                                        let rend_desc = if cfg!(windows) {
                                            "Direct3D 11 presentation pipeline, sync pacing, and frame drops."
                                        } else {
                                            "OpenGL / EGL presentation pipeline, sync pacing, and frame drops."
                                        };
                                        section_header(ui, "Video  ›  Renderer & Presentation", "Renderer & Presentation", rend_desc);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "A/V Sync Mode", "Audio vs display presentation synchronization strategy", |ui| {
                                                egui::ComboBox::from_id_salt("video_sync_pref")
                                                    .selected_text(match config.video_sync_mode.as_str() {
                                                        "display-resample" => "Display Resample (Ultra-Smooth Jitter-Free)",
                                                        "display-vdrop" => "Display Video Drop",
                                                        _ => "Audio Master (Default)",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.video_sync_mode, "audio".to_string(), "Audio Master (Default)");
                                                        ui.selectable_value(&mut config.video_sync_mode, "display-resample".to_string(), "Display Resample (Ultra-Smooth Jitter-Free)");
                                                        ui.selectable_value(&mut config.video_sync_mode, "display-vdrop".to_string(), "Display Video Drop");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Frame Dropping Behavior", "Handling of late frames under heavy system workload", |ui| {
                                                egui::ComboBox::from_id_salt("framedrop_pref")
                                                    .selected_text(match config.framedrop_mode.as_str() {
                                                        "yes" => "Aggressive Decoder Drops (Fast)",
                                                        "no" => "Never Drop Frames (Lossless)",
                                                        _ => "Video Output Drops (vo - Recommended)",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.framedrop_mode, "vo".to_string(), "Video Output Drops (vo - Recommended)");
                                                        ui.selectable_value(&mut config.framedrop_mode, "yes".to_string(), "Aggressive Decoder Drops (Fast)");
                                                        ui.selectable_value(&mut config.framedrop_mode, "no".to_string(), "Never Drop Frames (Lossless)");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Dithering Precision", "Spatial/temporal dithering to eliminate banding on 8-bit / 10-bit displays", |ui| {
                                                egui::ComboBox::from_id_salt("dither_pref")
                                                    .selected_text(&config.dither_depth)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.dither_depth, "auto".to_string(), "Auto (Match Display)");
                                                        ui.selectable_value(&mut config.dither_depth, "8".to_string(), "8-Bit Dithering");
                                                        ui.selectable_value(&mut config.dither_depth, "10".to_string(), "10-Bit High Precision");
                                                        ui.selectable_value(&mut config.dither_depth, "no".to_string(), "Disabled (No Dither)");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Debanding Filter", "Eliminate color banding artifacts in dark scenes and compressed gradients", |ui| {
                                                fluent_switch(ui, &mut config.video_deband);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Auto-Crop Black Bars", "Automatically detect and crop black letterbox bars (cropdetect)", |ui| {
                                                fluent_switch(ui, &mut config.auto_crop_black_bars);
                                            });
                                        });
                                    }
                                    ("Video", "Pixel Scalers & Anime4K") => {
                                        section_header(ui, "Video  ›  Pixel Scalers & Anime4K", "Pixel Scalers & Anime4K", "Neural upscaling shaders and spatial resampling algorithms.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Upscaling Algorithm", "Mathematical filter used when upscaling lower resolution content", |ui| {
                                                egui::ComboBox::from_id_salt("scaler_pref")
                                                    .selected_text(config.shaders.scale.display_name())
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.shaders.scale, VideoScaler::Spline36, "Spline36 (Sharp)");
                                                        ui.selectable_value(&mut config.shaders.scale, VideoScaler::Lanczos, "Lanczos 3-tap");
                                                        ui.selectable_value(&mut config.shaders.scale, VideoScaler::Bilinear, "Bilinear (Fast)");
                                                        ui.selectable_value(&mut config.shaders.scale, VideoScaler::Mitchell, "Mitchell-Netravali");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Anime4K Neural Upscaling", "Deep learning shader passes for anime and line-art remastering", |ui| {
                                                egui::ComboBox::from_id_salt("anime4k_pref")
                                                    .selected_text(config.shaders.anime4k.display_name())
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.shaders.anime4k, Anime4kPreset::Off, "Off");
                                                        ui.selectable_value(&mut config.shaders.anime4k, Anime4kPreset::ModeA, "Anime4K Mode A (Fast)");
                                                        ui.selectable_value(&mut config.shaders.anime4k, Anime4kPreset::ModeB, "Anime4K Mode B (HQ)");
                                                        ui.selectable_value(&mut config.shaders.anime4k, Anime4kPreset::ModeC, "Anime4K Mode C (Ultra)");
                                                    });
                                            });
                                        });
                                    }
                                    ("Video", "HDR & Color Management") => {
                                        section_header(ui, "Video  ›  HDR & Color Management", "HDR & Color Management", "HDR10 tone mapping, BT.2020 color gamut, and 3D LUT grading.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Tone Mapping Algorithm", "HDR-to-SDR tone curve mapping strategy", |ui| {
                                                egui::ComboBox::from_id_salt("hdr_pref")
                                                    .selected_text(&config.hdr_tone_mapping)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.hdr_tone_mapping, "auto".to_string(), "Auto (BT.2390)");
                                                        ui.selectable_value(&mut config.hdr_tone_mapping, "mobius".to_string(), "Möbius");
                                                        ui.selectable_value(&mut config.hdr_tone_mapping, "reinhard".to_string(), "Reinhard");
                                                        ui.selectable_value(&mut config.hdr_tone_mapping, "hable".to_string(), "Hable (Uncharted 2)");
                                                        ui.selectable_value(&mut config.hdr_tone_mapping, "clip".to_string(), "Hard Clip");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Compute Scene Peak Luminance", "Dynamically calculate real-time scene luminance for optimal dynamic range", |ui| {
                                                fluent_switch(ui, &mut config.hdr_compute_peak);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Send BT.2020 Gamut Hint", "Deliver wide color gamut metadata directly to display driver", |ui| {
                                                fluent_switch(ui, &mut config.hdr_target_colorspace_hint);
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("3D LUT Color Grading & Display Calibration (.cube)").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.add_space(4.0);
                                            ui.horizontal(|ui| {
                                                let lut_display = config.lut_file.as_deref().unwrap_or("(None / Disabled)");
                                                ui.label(RichText::new(format!("File: {}", lut_display)).size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_secondary));
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    if config.lut_file.is_some() && ui.button("Clear").clicked() {
                                                        config.lut_file = None;
                                                    }
                                                    if ui.button("Browse LUT...").clicked() {
                                                        if let Some(path) = rfd::FileDialog::new()
                                                            .add_filter("3D LUT (*.cube)", &["cube"])
                                                            .pick_file()
                                                        {
                                                            config.lut_file = Some(path.to_string_lossy().to_string());
                                                        }
                                                    }
                                                });
                                            });
                                        });
                                    }
                                    ("Video", "Aspect Ratio & Framing") => {
                                        section_header(ui, "Video  ›  Aspect Ratio & Framing", "Aspect Ratio & Framing", "Aspect ratio constraints, letterbox bar placement, and auto-crop.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Default Aspect Ratio", "Target aspect ratio framing for loaded video streams", |ui| {
                                                egui::ComboBox::from_id_salt("ar_pref")
                                                    .selected_text(&config.aspect_ratio)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.aspect_ratio, "auto".to_string(), "Auto (Keep Aspect Ratio)");
                                                        ui.selectable_value(&mut config.aspect_ratio, "16:9".to_string(), "16:9 Wide");
                                                        ui.selectable_value(&mut config.aspect_ratio, "4:3".to_string(), "4:3 Standard");
                                                        ui.selectable_value(&mut config.aspect_ratio, "1.85:1".to_string(), "1.85:1 Cinema");
                                                        ui.selectable_value(&mut config.aspect_ratio, "2.35:1".to_string(), "2.35:1 Anamorphic");
                                                        ui.selectable_value(&mut config.aspect_ratio, "fill".to_string(), "Fit to Window (Fill)");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Black Bar Placement", "Vertical framing position of the active video canvas", |ui| {
                                                let current_label = match config.video_align_y.as_str() {
                                                    "top" => "Bottom (Video pinned to Top)",
                                                    "bottom" => "Top (Video pinned to Bottom)",
                                                    _ => "Both Half and Half (Centered - Default)",
                                                };
                                                egui::ComboBox::from_id_salt("video_align_y_pref")
                                                    .selected_text(current_label)
                                                    .show_ui(ui, |ui| {
                                                        if ui.selectable_label(config.video_align_y == "center", "Both Half and Half (Centered - Default)").clicked() {
                                                            config.video_align_y = "center".to_string();
                                                            if let Some(p) = player {
                                                                p.set_video_align_y(&config.video_align_y);
                                                            }
                                                        }
                                                        if ui.selectable_label(config.video_align_y == "top", "Bottom (Video pinned to Top)").clicked() {
                                                            config.video_align_y = "top".to_string();
                                                            if let Some(p) = player {
                                                                p.set_video_align_y(&config.video_align_y);
                                                            }
                                                        }
                                                        if ui.selectable_label(config.video_align_y == "bottom", "Top (Video pinned to Bottom)").clicked() {
                                                            config.video_align_y = "bottom".to_string();
                                                            if let Some(p) = player {
                                                                p.set_video_align_y(&config.video_align_y);
                                                            }
                                                        }
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Auto-Crop Black Bars", "Automatically detect and crop letterbox padding (cropdetect)", |ui| {
                                                fluent_switch(ui, &mut config.auto_crop_black_bars);
                                            });
                                        });
                                    }
                                    ("Video", "Color Adjustments") => {
                                        section_header(ui, "Video  ›  Color Adjustments", "Color Adjustments", "Precision video brightness, contrast, saturation, and unsharp masking.");
                                        render_color_tuning_preview(ui, config);
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Brightness", "Luminance offset (-100% to +100%)", |ui| {
                                                ui.horizontal(|ui| {
                                                    let sl = ui.add(egui::Slider::new(&mut config.video_brightness, 0.0..=200.0).suffix("%"));
                                                    if sl.changed() {
                                                        if let Some(p) = player {
                                                            p.set_video_brightness(config.video_brightness - 100.0);
                                                        }
                                                        let _ = config.save();
                                                    }
                                                    if ui.small_button("↺").clicked() {
                                                        config.video_brightness = 100.0;
                                                        if let Some(p) = player {
                                                            p.set_video_brightness(0.0);
                                                        }
                                                        let _ = config.save();
                                                    }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Contrast", "Dynamic range contrast multiplier (0% to 200%)", |ui| {
                                                ui.horizontal(|ui| {
                                                    let sl = ui.add(egui::Slider::new(&mut config.video_contrast, 0.0..=200.0).suffix("%"));
                                                    if sl.changed() {
                                                        if let Some(p) = player {
                                                            p.set_video_contrast(config.video_contrast - 100.0);
                                                        }
                                                        let _ = config.save();
                                                    }
                                                    if ui.small_button("↺").clicked() {
                                                        config.video_contrast = 100.0;
                                                        if let Some(p) = player {
                                                            p.set_video_contrast(0.0);
                                                        }
                                                        let _ = config.save();
                                                    }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Saturation", "Chroma color saturation (0% to 200%)", |ui| {
                                                ui.horizontal(|ui| {
                                                    let sl = ui.add(egui::Slider::new(&mut config.video_saturation, 0.0..=200.0).suffix("%"));
                                                    if sl.changed() {
                                                        if let Some(p) = player {
                                                            p.set_video_saturation(config.video_saturation - 100.0);
                                                        }
                                                        let _ = config.save();
                                                    }
                                                    if ui.small_button("↺").clicked() {
                                                        config.video_saturation = 100.0;
                                                        if let Some(p) = player {
                                                            p.set_video_saturation(0.0);
                                                        }
                                                        let _ = config.save();
                                                    }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Sharpen (Unsharp Mask)", "Edge sharpening strength (0.0 to 5.0)", |ui| {
                                                let sl = ui.add(egui::Slider::new(&mut config.video_sharpen, 0.0..=5.0));
                                                if sl.changed() {
                                                    if let Some(p) = player {
                                                        if config.video_sharpen > 0.01 {
                                                            p.set_named_video_filter("sharpen", &format!("unsharp=5:5:{:.2}:5:5:0.0", config.video_sharpen));
                                                        } else {
                                                            p.set_named_video_filter("sharpen", "");
                                                        }
                                                    }
                                                    let _ = config.save();
                                                }
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                if ui.button(RichText::new("↺ Reset All Color Levels to 100%").color(VortexTheme::current_skin().accent_primary)).clicked() {
                                                    config.video_brightness = 100.0;
                                                    config.video_contrast = 100.0;
                                                    config.video_saturation = 100.0;
                                                    config.video_hue = 0.0;
                                                    config.video_gamma = 100.0;
                                                    config.video_sharpen = 0.0;
                                                    if let Some(p) = player {
                                                        p.reset_video_colors();
                                                        p.set_named_video_filter("sharpen", "");
                                                    }
                                                    let _ = config.save();
                                                }
                                            });
                                        });
                                    }

                                    // ──────────────────────────────────────────────
                                    // 4. AUDIO
                                    // ──────────────────────────────────────────────
                                    ("Audio", "Output Device & WASAPI") | ("Audio", "Output Device") => {
                                        let sec_title = if cfg!(windows) { "Output Device & WASAPI" } else { "Output Device & Exclusive Audio" };
                                        let sec_desc = if cfg!(windows) {
                                            "Configure hardware audio endpoints, WASAPI bitstream, and output formats."
                                        } else {
                                            "Configure hardware audio endpoints, Linux Exclusive direct output, and output formats."
                                        };
                                        section_header(ui, "Audio  ›  Output Device", sec_title, sec_desc);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Audio Output Device", "Physical audio output endpoint or DAC", |ui| {
                                                let prev_dev = config.audio_device.clone();
                                                let current_desc = if config.audio_device == "auto" || config.audio_device.is_empty() {
                                                    "Auto (System Default)".to_string()
                                                } else if let Some(p) = player {
                                                    let stats = p.stats();
                                                    stats.audio_device_list.iter()
                                                        .find(|d| d.name == config.audio_device)
                                                        .map(|d| if d.description.is_empty() { d.name.clone() } else { d.description.clone() })
                                                        .unwrap_or_else(|| config.audio_device.clone())
                                                } else {
                                                    config.audio_device.clone()
                                                };

                                                egui::ComboBox::from_id_salt("pref_audio_device")
                                                    .selected_text(current_desc)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.audio_device, "auto".to_string(), "Auto (System Default)");
                                                        if let Some(p) = player {
                                                            let stats = p.stats();
                                                            for dev in &stats.audio_device_list {
                                                                let label = if dev.description.is_empty() {
                                                                    dev.name.clone()
                                                                } else {
                                                                    dev.description.clone()
                                                                };
                                                                ui.selectable_value(&mut config.audio_device, dev.name.clone(), label);
                                                            }
                                                        }
                                                    });

                                                if prev_dev != config.audio_device {
                                                    if let Some(p) = player {
                                                        p.set_audio_device(&config.audio_device);
                                                    }
                                                }
                                            });
                                            ui.separator();
                                            let excl_title = if cfg!(windows) { "WASAPI Exclusive Mode" } else { "Linux Exclusive Mode" };
                                            let excl_desc = if cfg!(windows) {
                                                "Bypass Windows Audio Engine for bit-perfect bitstream"
                                            } else {
                                                "Bypass PipeWire/Pulse mixer for bit-perfect direct ALSA/hardware output"
                                            };
                                            settings_row(ui, excl_title, excl_desc, |ui| {
                                                fluent_switch(ui, &mut config.wasapi_exclusive);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Sample Rate (Resample)", "Audio sampling frequency conversion", |ui| {
                                                let prev_sr = config.resample_rate;
                                                let sr_label = match config.resample_rate {
                                                    0 => "Auto (Same as Input)",
                                                    44100 => "44.1 kHz (CD Quality)",
                                                    48000 => "48.0 kHz (Standard DVD)",
                                                    88200 => "88.2 kHz (2x CD Oversample)",
                                                    96000 => "96.0 kHz (Studio Quality)",
                                                    176400 => "176.4 kHz (4x CD Master)",
                                                    192000 => "192.0 kHz (Ultra Hi-Res Master)",
                                                    384000 => "384.0 kHz (Direct Stream Master)",
                                                    _ => "Custom Rate",
                                                };
                                                egui::ComboBox::from_id_salt("resample_rate_pref")
                                                    .selected_text(sr_label)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.resample_rate, 0, "Auto (Same as Input)");
                                                        ui.selectable_value(&mut config.resample_rate, 44100, "44.1 kHz (CD Quality)");
                                                        ui.selectable_value(&mut config.resample_rate, 48000, "48.0 kHz (Standard DVD)");
                                                        ui.selectable_value(&mut config.resample_rate, 88200, "88.2 kHz (2x CD Oversample)");
                                                        ui.selectable_value(&mut config.resample_rate, 96000, "96.0 kHz (Studio Quality)");
                                                        ui.selectable_value(&mut config.resample_rate, 176400, "176.4 kHz (4x CD Master)");
                                                        ui.selectable_value(&mut config.resample_rate, 192000, "192.0 kHz (Ultra Hi-Res Master)");
                                                        ui.selectable_value(&mut config.resample_rate, 384000, "384.0 kHz (Direct Stream Master)");
                                                    });
                                                if prev_sr != config.resample_rate {
                                                    if let Some(p) = player {
                                                        p.set_audio_samplerate(config.resample_rate);
                                                    }
                                                }
                                            });
                                            ui.separator();
                                            settings_row(ui, "Audio Bit Depth", "PCM sample representation width", |ui| {
                                                let prev_bd = config.audio_bit_depth.clone();
                                                let bd_label = match config.audio_bit_depth.as_str() {
                                                    "16" => "16-bit Integer (s16)",
                                                    "24" => "24-bit Integer (s24)",
                                                    "32" => "32-bit Integer (s32)",
                                                    "float" => "32-bit Floating Point (float)",
                                                    _ => "Auto (Bit-Perfect / 32-bit Float)",
                                                };
                                                egui::ComboBox::from_id_salt("audio_bit_depth_pref")
                                                    .selected_text(bd_label)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.audio_bit_depth, "auto".to_string(), "Auto (Bit-Perfect / 32-bit Float)");
                                                        ui.selectable_value(&mut config.audio_bit_depth, "16".to_string(), "16-bit Integer (s16)");
                                                        ui.selectable_value(&mut config.audio_bit_depth, "24".to_string(), "24-bit Integer (s24)");
                                                        ui.selectable_value(&mut config.audio_bit_depth, "32".to_string(), "32-bit Integer (s32)");
                                                        ui.selectable_value(&mut config.audio_bit_depth, "float".to_string(), "32-bit Floating Point (float)");
                                                    });
                                                if prev_bd != config.audio_bit_depth {
                                                    if let Some(p) = player {
                                                        p.set_audio_format(&config.audio_bit_depth);
                                                    }
                                                }
                                            });
                                            ui.separator();
                                            settings_row(ui, "Resampler Filter Engine", "Polyphase filter tap quality", |ui| {
                                                let prev_q = config.resampler_quality.clone();
                                                let q_label = match config.resampler_quality.as_str() {
                                                    "ultra" => "Ultra High (64-tap Polyphase Sinc)",
                                                    "fast" => "Fast / Low Latency (16-tap Sinc)",
                                                    _ => "High Quality (32-tap Polyphase SoX)",
                                                };
                                                egui::ComboBox::from_id_salt("resampler_quality_pref")
                                                    .selected_text(q_label)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.resampler_quality, "ultra".to_string(), "Ultra High (64-tap Polyphase Sinc)");
                                                        ui.selectable_value(&mut config.resampler_quality, "high".to_string(), "High Quality (32-tap Polyphase SoX)");
                                                        ui.selectable_value(&mut config.resampler_quality, "fast".to_string(), "Fast / Low Latency (16-tap Sinc)");
                                                    });
                                                if prev_q != config.resampler_quality {
                                                    if let Some(p) = player {
                                                        p.set_resampler_quality(&config.resampler_quality);
                                                    }
                                                }
                                            });
                                            ui.separator();
                                            settings_row(ui, "Maximum Volume Boost Limit", "Allow volume slider to exceed 100%", |ui| {
                                                ui.add(egui::Slider::new(&mut config.volume_boost_limit, 100.0..=200.0).suffix(" %"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Audio Delay Offset", "Lip-sync timing compensation in seconds", |ui| {
                                                ui.add(egui::DragValue::new(&mut config.audio_delay).range(-5.0..=5.0).speed(0.05).suffix(" s"));
                                            });
                                        });
                                    }
                                    ("Audio", "Channels & Surround Matrix") => {
                                        section_header(ui, "Audio  ›  Channels & Surround Matrix", "Speaker Channels & Surround Matrix", "Configure multi-channel downmixing, surround matrix, and spatial audio.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Speaker Configuration", "Output channel topology and downmixing", |ui| {
                                                let prev_ch = config.audio_channels.clone();
                                                let ch_label = match config.audio_channels.as_str() {
                                                    "auto" | "" => "Same as input (Auto 5.1/7.1)",
                                                    "5.1" => "5.1 Surround (6 Channels)",
                                                    "7.1" => "7.1 Surround (8 Channels)",
                                                    "stereo" | "2.0" => "2.0 Stereo (Downmix)",
                                                    "2.1" => "2.1 Stereo + LFE",
                                                    "3.0" => "3.0 Surround (Front L, R, C)",
                                                    "4.0" => "4.0 Quadraphonic",
                                                    "5.0" => "5.0 Surround",
                                                    "6.1" => "6.1 Surround",
                                                    "surround" => "Dolby Pro Logic II",
                                                    "bs2b" => "Virtual Headphone (BS2B)",
                                                    "sofalizer" => "Virtual 3D Surround (HRTF)",
                                                    _ => &config.audio_channels,
                                                };
                                                egui::ComboBox::from_id_salt("audio_ch_pref")
                                                    .selected_text(ch_label)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.audio_channels, "auto".to_string(), "Same as input (Auto 5.1/7.1)");
                                                        ui.selectable_value(&mut config.audio_channels, "5.1".to_string(), "5.1 Surround (6 Channels)");
                                                        ui.selectable_value(&mut config.audio_channels, "7.1".to_string(), "7.1 Surround (8 Channels)");
                                                        ui.selectable_value(&mut config.audio_channels, "stereo".to_string(), "2.0 Stereo (Downmix)");
                                                        ui.selectable_value(&mut config.audio_channels, "2.1".to_string(), "2.1 Stereo + LFE");
                                                        ui.selectable_value(&mut config.audio_channels, "3.0".to_string(), "3.0 Surround (Front L, R, C)");
                                                        ui.selectable_value(&mut config.audio_channels, "4.0".to_string(), "4.0 Quadraphonic");
                                                        ui.selectable_value(&mut config.audio_channels, "5.0".to_string(), "5.0 Surround");
                                                        ui.selectable_value(&mut config.audio_channels, "6.1".to_string(), "6.1 Surround");
                                                        ui.selectable_value(&mut config.audio_channels, "surround".to_string(), "Dolby Pro Logic II");
                                                        ui.selectable_value(&mut config.audio_channels, "bs2b".to_string(), "Virtual Headphone (BS2B)");
                                                        ui.selectable_value(&mut config.audio_channels, "sofalizer".to_string(), "Virtual 3D Surround (HRTF)");
                                                    });
                                                if prev_ch != config.audio_channels {
                                                    if let Some(p) = player {
                                                        let ch_str = match config.audio_channels.as_str() {
                                                            "auto" | "auto-safe" | "" => "auto",
                                                            "2.0" => "stereo",
                                                            "1.0" => "mono",
                                                            other => other,
                                                        };
                                                        p.set_audio_channels(ch_str);
                                                    }
                                                }
                                            });
                                        });
                                    }
                                    ("Audio", "DSP & Volume Dynamics") => {
                                        section_header(ui, "Audio  ›  DSP & Volume Dynamics", "Audio Dynamics & DSP Filters", "Real-time acoustic filters, dialogue clarity enhancement, and stereo widening.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Dynamic Volume Normalizer", "Smooth out loud explosions and boost quiet whispering (dynaudnorm)", |ui| {
                                                fluent_switch(ui, &mut config.audio_normalize);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Karaoke Vocal Remover", "Real-time stereo phase cancellation to eliminate center vocals", |ui| {
                                                fluent_switch(ui, &mut config.vocal_remover);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Dialogue Clarity Enhancer", "Boost speech frequencies for clearer dialogue in movies", |ui| {
                                                fluent_switch(ui, &mut config.voice_enhance);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Stereo Spatial Widener", "Acoustic stage width multiplier (0.0 to 2.0)", |ui| {
                                                ui.add(egui::Slider::new(&mut config.stereo_widen, 0.0..=2.0));
                                            });
                                        });
                                    }
                                    ("Audio", "18-Band Equalizer") | ("Audio", "18-Band & 7.1 Equalizer") | ("Audio", "Equalizer & 7.1 Channels") | ("Audio", "7.1 Surround Channel EQ") => {
                                        let current_time = ui.input(|i| i.time);
                                        let is_recently_saved = current_time - self.save_feedback_time < 2.0;

                                        section_header(ui, "Audio  ›  18-Band & 7.1 Equalizer", "Acoustic Equalizer & 7.1 Surround Matrix", "Tune Master 18-Band spectrum or calibrate every 7.1 surround speaker channel independently.");

                                        // Channel Mode Selector Segmented Pill Bar
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                            let eq_skin = VortexTheme::current_skin();
                                            let tabs = [
                                                (0, "Master (18-Band)", eq_skin.accent_primary),
                                                (1, "7.1 Matrix", Color32::from_rgb(245, 190, 65)),
                                                (2, "FL (Front Left)", Color32::from_rgb(0, 210, 240)),
                                                (3, "FR (Front Right)", Color32::from_rgb(55, 145, 255)),
                                                (4, "FC (Center / Speech)", Color32::from_rgb(245, 185, 40)),
                                                (5, "LFE (Subwoofer)", Color32::from_rgb(215, 80, 245)),
                                                (6, "SL (Surround Left)", Color32::from_rgb(45, 210, 120)),
                                                (7, "SR (Surround Right)", Color32::from_rgb(145, 225, 55)),
                                                (8, "BL (Rear Left)", Color32::from_rgb(0, 195, 180)),
                                                (9, "BR (Rear Right)", Color32::from_rgb(245, 120, 50)),
                                            ];

                                            for (idx, label, col) in tabs {
                                                let is_sel = self.eq_channel_tab == idx;
                                                let mut pill_job = egui::text::LayoutJob::default();
                                                if is_sel {
                                                    pill_job.append(
                                                        label,
                                                        0.0,
                                                        egui::TextFormat {
                                                            font_id: FontId::proportional(11.0),
                                                            color: contrast_text_on(col),
                                                            ..Default::default()
                                                        },
                                                    );
                                                } else {
                                                    pill_job.append(
                                                        "● ",
                                                        0.0,
                                                        egui::TextFormat {
                                                            font_id: FontId::proportional(9.0),
                                                            color: col,
                                                            ..Default::default()
                                                        },
                                                    );
                                                    pill_job.append(
                                                        label,
                                                        0.0,
                                                        egui::TextFormat {
                                                            font_id: FontId::proportional(11.0),
                                                            color: eq_skin.text_primary,
                                                            ..Default::default()
                                                        },
                                                    );
                                                }
                                                let btn = ui.add(
                                                    egui::Button::new(pill_job)
                                                        .fill(if is_sel { col } else { eq_skin.bg_canvas })
                                                        .stroke(Stroke::new(1.0, if is_sel { col } else { eq_skin.border_dark }))
                                                        .corner_radius(CornerRadius::same(6)),
                                                );
                                                if btn.clicked() {
                                                    self.eq_channel_tab = idx;
                                                }
                                            }

                                            if ui.button(RichText::new("Floating 7.1 Studio ↗").color(eq_skin.accent_primary)).on_hover_text("Open 7.1 Surround EQ in an interactive floating overlay window").clicked() {
                                                self.open_floating_surround_eq = true;
                                            }
                                        });

                                        ui.add_space(6.0);

                                        if self.eq_channel_tab == 0 {
                                            // ── Master 18-Band Equalizer ─────────────────────────
                                            settings_card(ui, |ui| {
                                                ui.horizontal_wrapped(|ui| {
                                                    let is_eq = config.eq_enabled;
                                                    let mut eq_en = config.eq_enabled;
                                                    if ui.checkbox(&mut eq_en, RichText::new("Enable Equalizer").strong().color(if is_eq { VortexTheme::current_skin().accent_primary } else { Color32::WHITE })).changed() {
                                                        config.eq_enabled = eq_en;
                                                        if let Some(p) = player {
                                                            p.set_equalizer(eq_en, &config.eq_bands);
                                                        }
                                                        let _ = config.save();
                                                    }

                                                    ui.add_space(8.0);

                                                    if ui.button("Reset (0 dB)").on_hover_text("Reset all 18 bands to 0 dB flat").clicked() {
                                                        config.eq_bands = vec![0.0; 18];
                                                        config.eq_preset = "Flat".to_string();
                                                        if let Some(p) = player {
                                                            p.set_equalizer(config.eq_enabled, &config.eq_bands);
                                                        }
                                                        let _ = config.save();
                                                    }

                                                    let eq_toolbar_skin = VortexTheme::current_skin();
                                                    let save_txt = if is_recently_saved { "✓ Saved!" } else { "Save Config" };
                                                    let save_col = if is_recently_saved { Color32::from_rgb(75, 200, 130) } else { eq_toolbar_skin.text_primary };
                                                    if ui.button(RichText::new(save_txt).color(save_col)).on_hover_text("Save current equalizer bands and preset to disk").clicked() {
                                                        let _ = config.save();
                                                        self.save_feedback_time = current_time;
                                                    }

                                                    if ui.button("+ Save Custom Preset...").on_hover_text("Save current band values as a new named custom preset").clicked() {
                                                        self.is_naming_preset = !self.is_naming_preset;
                                                        if self.is_naming_preset {
                                                            self.new_preset_name = format!("Custom {}", config.custom_eq_presets.len() + 1);
                                                        }
                                                    }
                                                });

                                                ui.add_space(4.0);

                                                // Clean separate line for Active Preset selector to prevent text overlap
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new("Active Preset:").color(crate::ui::theme::VortexTheme::current_skin().text_secondary));
                                                    egui::ComboBox::from_id_salt("pref_eq_preset_sel")
                                                        .selected_text(RichText::new(&config.eq_preset).color(VortexTheme::current_skin().accent_primary).strong())
                                                        .show_ui(ui, |ui| {
                                                            ui.label(RichText::new("── Built-in Presets ──").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                            for preset in VORTEX_EQ_PRESETS {
                                                                if ui.selectable_label(config.eq_preset == preset.name, preset.name).clicked() {
                                                                    config.eq_preset = preset.name.to_string();
                                                                    config.eq_bands = preset.bands.to_vec();
                                                                    if let Some(p) = player {
                                                                        p.set_equalizer(config.eq_enabled, &config.eq_bands);
                                                                    }
                                                                    let _ = config.save();
                                                                }
                                                            }

                                                            if !config.custom_eq_presets.is_empty() {
                                                                ui.separator();
                                                                ui.label(RichText::new("── Custom Presets ──").size(10.5).color(VortexTheme::current_skin().accent_primary));
                                                                let mut to_delete: Option<String> = None;
                                                                let custom_names: Vec<String> = config.custom_eq_presets.keys().cloned().collect();
                                                                for c_name in custom_names {
                                                                    ui.horizontal(|ui| {
                                                                        let is_sel = config.eq_preset == c_name;
                                                                        if ui.selectable_label(is_sel, format!("★ {}", c_name)).clicked() {
                                                                            if let Some(b) = config.custom_eq_presets.get(&c_name) {
                                                                                config.eq_bands = b.clone();
                                                                                config.eq_preset = c_name.clone();
                                                                                if let Some(p) = player {
                                                                                    p.set_equalizer(config.eq_enabled, &config.eq_bands);
                                                                                }
                                                                                let _ = config.save();
                                                                            }
                                                                        }
                                                                        if ui.small_button("✕").on_hover_text("Delete custom preset").clicked() {
                                                                            to_delete = Some(c_name.clone());
                                                                        }
                                                                    });
                                                                }
                                                                if let Some(del_name) = to_delete {
                                                                    config.custom_eq_presets.remove(&del_name);
                                                                    if config.eq_preset == del_name {
                                                                        config.eq_preset = "Custom".to_string();
                                                                    }
                                                                    let _ = config.save();
                                                                }
                                                            }
                                                        });
                                                });

                                                if self.is_naming_preset {
                                                    ui.add_space(4.0);
                                                    let name_skin = VortexTheme::current_skin();
                                                    egui::Frame::new()
                                                        .fill(name_skin.bg_canvas)
                                                        .stroke(Stroke::new(1.0, name_skin.border_light))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .inner_margin(Margin::symmetric(10, 6))
                                                        .show(ui, |ui| {
                                                            ui.horizontal(|ui| {
                                                                ui.label(RichText::new("New Custom Preset Name:").size(11.5).color(name_skin.accent_primary).strong());
                                                                let text_resp = ui.add(
                                                                    egui::TextEdit::singleline(&mut self.new_preset_name)
                                                                        .desired_width(200.0)
                                                                        .hint_text("e.g. Bass Extra, Vocals, Gaming...")
                                                                );
                                                                let enter_pressed = text_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                                                if enter_pressed || ui.button("Save Preset").clicked() {
                                                                    let name = self.new_preset_name.trim().to_string();
                                                                    if !name.is_empty() {
                                                                        config.custom_eq_presets.insert(name.clone(), config.eq_bands.clone());
                                                                        config.eq_preset = name;
                                                                        let _ = config.save();
                                                                        self.is_naming_preset = false;
                                                                        self.save_feedback_time = current_time;
                                                                        if let Some(p) = player {
                                                                            p.set_equalizer(config.eq_enabled, &config.eq_bands);
                                                                        }
                                                                    }
                                                                }
                                                                if ui.button("Cancel").clicked() {
                                                                    self.is_naming_preset = false;
                                                                }
                                                            });
                                                        });
                                                }

                                                ui.add_space(6.0);

                                                let freqs = ["20", "31", "50", "80", "125", "200", "315", "500", "800", "1.2k", "2k", "3.1k", "5k", "8k", "12k", "16k", "18k", "20k"];
                                                if config.eq_bands.len() != 18 {
                                                    config.eq_bands = vec![0.0; 18];
                                                }

                                                let eq_panel_skin = crate::ui::theme::VortexTheme::current_skin();
                                                egui::Frame::new()
                                                    .fill(eq_panel_skin.bg_canvas)
                                                    .stroke(Stroke::new(1.0, eq_panel_skin.border_dark))
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(10, 8))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                                            for i in 0..18 {
                                                                ui.vertical(|ui| {
                                                                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                                                                    let mut gain = config.eq_bands[i];

                                                                    let gain_col = if gain > 0.1 {
                                                                        Color32::from_rgb(245, 185, 50)
                                                                    } else if gain < -0.1 {
                                                                        eq_panel_skin.accent_primary
                                                                    } else {
                                                                        eq_panel_skin.text_muted
                                                                    };
                                                                    ui.label(RichText::new(format!("{:+.0}", gain)).size(9.5).monospace().color(gain_col));

                                                                    let slider = ui.add(
                                                                        egui::Slider::new(&mut gain, -12.0..=12.0)
                                                                            .vertical()
                                                                            .show_value(false),
                                                                    );
                                                                    if slider.changed() {
                                                                        config.eq_bands[i] = gain;
                                                                        config.eq_preset = "Custom".to_string();
                                                                        if let Some(p) = player {
                                                                            p.set_equalizer(config.eq_enabled, &config.eq_bands);
                                                                        }
                                                                        let _ = config.save();
                                                                    }

                                                                    ui.label(RichText::new(freqs[i]).size(9.5).monospace().color(eq_panel_skin.text_muted));
                                                                });
                                                            }
                                                        });
                                                    });
                                            });

                                            ui.add_space(8.0);
                                            settings_card(ui, |ui| {
                                                let lib_skin = VortexTheme::current_skin();
                                                ui.label(RichText::new("Saved Custom Presets Library").size(13.0).strong().color(lib_skin.accent_primary));
                                                if config.custom_eq_presets.is_empty() {
                                                    ui.label(RichText::new("No custom EQ presets created yet. Adjust the sliders above and click '+ Save Custom Preset...' to save your personalized sound curve.").size(10.5).color(lib_skin.text_muted));
                                                } else {
                                                    egui::ScrollArea::vertical()
                                                        .max_height(140.0)
                                                        .show(ui, |ui| {
                                                            let mut to_del: Option<String> = None;
                                                            let mut to_overwrite: Option<String> = None;
                                                            let mut to_load: Option<String> = None;
                                                            let custom_names: Vec<String> = config.custom_eq_presets.keys().cloned().collect();

                                                            for name in custom_names {
                                                                let is_active = config.eq_preset == name;
                                                                let row_bg = if is_active {
                                                                    lib_skin.bg_btn_active
                                                                } else {
                                                                    lib_skin.bg_panel
                                                                };

                                                                egui::Frame::new()
                                                                    .fill(row_bg)
                                                                    .stroke(Stroke::new(1.0, if is_active { lib_skin.accent_primary } else { lib_skin.border_dark }))
                                                                    .corner_radius(CornerRadius::same(4))
                                                                    .inner_margin(Margin::symmetric(10, 6))
                                                                    .show(ui, |ui| {
                                                                        ui.horizontal(|ui| {
                                                                            let star_col = if is_active { lib_skin.accent_primary } else { lib_skin.text_secondary };
                                                                            ui.label(RichText::new(format!("★ {}", name)).strong().color(star_col));

                                                                            if is_active {
                                                                                ui.label(RichText::new("[Active]").size(9.5).color(lib_skin.accent_primary));
                                                                            }

                                                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                                if ui.button(RichText::new("Delete").color(Color32::from_rgb(235, 95, 95))).clicked() {
                                                                                    to_del = Some(name.clone());
                                                                                }
                                                                                if ui.button("Overwrite").on_hover_text("Update this preset with current 18-band slider values").clicked() {
                                                                                    to_overwrite = Some(name.clone());
                                                                                }
                                                                                if !is_active && ui.button("Load").clicked() {
                                                                                    to_load = Some(name.clone());
                                                                                }
                                                                            });
                                                                        });
                                                                    });
                                                                ui.add_space(2.0);
                                                            }

                                                            if let Some(del_key) = to_del {
                                                                config.custom_eq_presets.remove(&del_key);
                                                                if config.eq_preset == del_key {
                                                                    config.eq_preset = "Custom".to_string();
                                                                }
                                                                let _ = config.save();
                                                            }
                                                            if let Some(ow_key) = to_overwrite {
                                                                config.custom_eq_presets.insert(ow_key.clone(), config.eq_bands.clone());
                                                                config.eq_preset = ow_key;
                                                                let _ = config.save();
                                                                self.save_feedback_time = current_time;
                                                            }
                                                            if let Some(load_key) = to_load {
                                                                if let Some(bands) = config.custom_eq_presets.get(&load_key) {
                                                                    config.eq_bands = bands.clone();
                                                                    config.eq_preset = load_key;
                                                                    if let Some(p) = player {
                                                                        p.set_equalizer(config.eq_enabled, &config.eq_bands);
                                                                    }
                                                                    let _ = config.save();
                                                                }
                                                            }
                                                        });
                                                }
                                            });
                                        } else if self.eq_channel_tab == 1 {
                                            // ── 7.1 Surround Overview & Trims ─────────────────────
                                            settings_card(ui, |ui| {
                                                ui.horizontal_wrapped(|ui| {
                                                    let is_en = config.surround_eq.enabled;
                                                    let mut en = is_en;
                                                    let s_skin = VortexTheme::current_skin();
                                                    let label = RichText::new("Enable 7.1 Surround EQ")
                                                        .font(FontId::proportional(12.5))
                                                        .strong()
                                                        .color(if is_en { s_skin.accent_primary } else { s_skin.text_primary });
                                                    if ui.checkbox(&mut en, label).changed() {
                                                        config.surround_eq.enabled = en;
                                                        if let Some(p) = player {
                                                            p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                        }
                                                        let _ = config.save();
                                                    }

                                                    ui.add_space(10.0);
                                                    if ui.checkbox(&mut config.surround_eq.link_stereo_pairs, "Link Pairs (FL/FR, SL/SR, BL/BR)").changed() {
                                                        let _ = config.save();
                                                    }

                                                    ui.add_space(8.0);
                                                    if ui.button("Flat / Reset All").on_hover_text("Reset all 8 surround channels to 0 dB flat").clicked() {
                                                        config.surround_eq.reset_all();
                                                        if let Some(p) = player {
                                                            p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                        }
                                                        let _ = config.save();
                                                    }
                                                });

                                                ui.add_space(4.0);

                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new("7.1 Acoustic Preset:").color(crate::ui::theme::VortexTheme::current_skin().text_secondary));
                                                    let presets = [
                                                        "Cinema Dialogue Focus",
                                                        "Subwoofer Bass Slam",
                                                        "Action Movie Immersion",
                                                        "Night Mode (Quiet Bass / Clear Speech)",
                                                    ];
                                                    egui::ComboBox::from_id_salt("pref_surround_presets_combo")
                                                        .selected_text(RichText::new(&config.surround_eq.profile_name).color(VortexTheme::current_skin().accent_primary).strong())
                                                        .show_ui(ui, |ui| {
                                                            for &pr in &presets {
                                                                if ui.selectable_label(config.surround_eq.profile_name == pr, pr).clicked() {
                                                                    config.surround_eq.apply_preset(pr);
                                                                    if let Some(p) = player {
                                                                        p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                                    }
                                                                    let _ = config.save();
                                                                }
                                                            }
                                                        });
                                                });

                                                ui.add_space(8.0);
                                                ui.separator();
                                                ui.add_space(8.0);

                                                // 8-Channel Quick Trim & Direct Band Access Grid
                                                egui::Grid::new("pref_7_1_channels_grid")
                                                    .striped(true)
                                                    .spacing(Vec2::new(14.0, 8.0))
                                                    .show(ui, |ui| {
                                                        for &ch in &ChannelId::ALL {
                                                            let ch_idx = ch as usize;
                                                            let col = crate::ui::surround_eq_dialog::SurroundEqDialog::channel_color(ch);

                                                            ui.label(RichText::new(ch.display_name()).font(FontId::proportional(11.5)).strong().color(col));

                                                            let mut ch_en = config.surround_eq.channels[ch_idx].enabled;
                                                            if ui.checkbox(&mut ch_en, "Active").changed() {
                                                                config.surround_eq.channels[ch_idx].enabled = ch_en;
                                                                if let Some(p) = player {
                                                                    p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                                }
                                                                let _ = config.save();
                                                            }

                                                            let mut trim = config.surround_eq.channels[ch_idx].gain_offset_db;
                                                            if ui.add(egui::Slider::new(&mut trim, -12.0..=12.0).step_by(0.1).suffix(" dB")).changed() {
                                                                config.surround_eq.channels[ch_idx].gain_offset_db = trim;
                                                                if config.surround_eq.link_stereo_pairs {
                                                                    if let Some(p_idx) = ch.stereo_pair_index() {
                                                                        config.surround_eq.channels[p_idx].gain_offset_db = trim;
                                                                    }
                                                                }
                                                                if let Some(p) = player {
                                                                    p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                                }
                                                                let _ = config.save();
                                                            }

                                                            if ui.small_button("Tune 10 Bands →").clicked() {
                                                                self.eq_channel_tab = ch_idx + 2;
                                                            }

                                                            ui.end_row();
                                                        }
                                                    });
                                            });
                                        } else {
                                            // ── Specific Channel 10-Band Equalizer (FL, FR, Center, Subwoofer, Surrounds, Rears) ──
                                            let ch_idx = self.eq_channel_tab - 2;
                                            if ch_idx < ChannelId::ALL.len() {
                                                let ch = ChannelId::ALL[ch_idx];
                                                let ch_col = crate::ui::surround_eq_dialog::SurroundEqDialog::channel_color(ch);

                                                settings_card(ui, |ui| {
                                                    ui.horizontal_wrapped(|ui| {
                                                        ui.label(
                                                            RichText::new(format!("● {}", ch.display_name()))
                                                                .font(FontId::proportional(13.5))
                                                                .strong()
                                                                .color(ch_col),
                                                        );

                                                        ui.add_space(10.0);
                                                        let mut ch_en = config.surround_eq.channels[ch_idx].enabled;
                                                        if ui.checkbox(&mut ch_en, "Active Channel").changed() {
                                                            config.surround_eq.channels[ch_idx].enabled = ch_en;
                                                            if let Some(p) = player {
                                                                p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                            }
                                                            let _ = config.save();
                                                        }

                                                        ui.add_space(8.0);
                                                        let mut trim = config.surround_eq.channels[ch_idx].gain_offset_db;
                                                        ui.label("Trim:");
                                                        if ui.add(egui::Slider::new(&mut trim, -12.0..=12.0).step_by(0.1).suffix(" dB")).changed() {
                                                            config.surround_eq.channels[ch_idx].gain_offset_db = trim;
                                                            if config.surround_eq.link_stereo_pairs {
                                                                if let Some(p_idx) = ch.stereo_pair_index() {
                                                                    config.surround_eq.channels[p_idx].gain_offset_db = trim;
                                                                }
                                                            }
                                                            if let Some(p) = player {
                                                                p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                            }
                                                            let _ = config.save();
                                                        }

                                                        ui.add_space(8.0);
                                                        if ui.button("Flat (0 dB)").on_hover_text("Reset this channel's 10 bands to 0 dB flat").clicked() {
                                                            config.surround_eq.channels[ch_idx].bands = [0.0; 10];
                                                            if config.surround_eq.link_stereo_pairs {
                                                                if let Some(p_idx) = ch.stereo_pair_index() {
                                                                    config.surround_eq.channels[p_idx].bands = [0.0; 10];
                                                                }
                                                            }
                                                            if let Some(p) = player {
                                                                p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                            }
                                                            let _ = config.save();
                                                        }

                                                        if let Some(p_idx) = ch.stereo_pair_index() {
                                                            let pair_name = ChannelId::ALL[p_idx].short_name();
                                                            ui.label(RichText::new(format!("(Linked with {})", pair_name)).size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                        }
                                                    });

                                                    ui.add_space(8.0);

                                                    // 10 Frequency Band Sliders for this specific channel
                                                    let pair_idx = if config.surround_eq.link_stereo_pairs {
                                                        ch.stereo_pair_index()
                                                    } else {
                                                        None
                                                    };

                                                    let ch_skin = crate::ui::theme::VortexTheme::current_skin();
                                                    egui::Frame::new()
                                                        .fill(ch_skin.bg_canvas)
                                                        .stroke(Stroke::new(1.0, ch_skin.border_dark))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .inner_margin(Margin::symmetric(14, 10))
                                                        .show(ui, |ui| {
                                                            ui.horizontal(|ui| {
                                                                ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);
                                                                for b_idx in 0..10 {
                                                                    ui.vertical(|ui| {
                                                                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 3.0);
                                                                        let mut val = config.surround_eq.channels[ch_idx].bands[b_idx];

                                                                        let val_col = if val > 0.1 {
                                                                            ch_col
                                                                        } else if val < -0.1 {
                                                                            ch_skin.accent_primary
                                                                        } else {
                                                                            ch_skin.text_muted
                                                                        };
                                                                        ui.label(RichText::new(format!("{:+.1}", val)).size(9.5).monospace().color(val_col));

                                                                        let slider = ui.add(
                                                                            egui::Slider::new(&mut val, -12.0..=12.0)
                                                                                .vertical()
                                                                                .step_by(0.1)
                                                                                .show_value(false),
                                                                        );
                                                                        if slider.changed() {
                                                                            config.surround_eq.channels[ch_idx].bands[b_idx] = val;
                                                                            if let Some(p_idx) = pair_idx {
                                                                                config.surround_eq.channels[p_idx].bands[b_idx] = val;
                                                                            }
                                                                            if let Some(p) = player {
                                                                                p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                                                                            }
                                                                            let _ = config.save();
                                                                        }

                                                                        ui.label(RichText::new(SURROUND_EQ_LABELS[b_idx]).size(9.5).monospace().color(ch_skin.text_muted));
                                                                    });
                                                                }
                                                            });
                                                        });
                                                });
                                            }
                                        }
                                    }
                                    ("Audio", "Soxr Resampling & ReplayGain") => {
                                        section_header(ui, "Audio  ›  Soxr Resampling & ReplayGain", "Soxr Resampling & ReplayGain", "Audiophile rate conversion and automatic track/album volume leveling.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Sample Rate", "Target output resampling frequency", |ui| {
                                                egui::ComboBox::from_id_salt("soxr_resample_pref")
                                                    .selected_text(match config.resample_rate {
                                                        0 => "Disabled (Native Source)",
                                                        48000 => "48 kHz (Standard Studio)",
                                                        96000 => "96 kHz (Hi-Res Audiophile)",
                                                        192000 => "192 kHz (Ultra High Precision)",
                                                        _ => "Custom",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.resample_rate, 0, "Disabled (Native Source)");
                                                        ui.selectable_value(&mut config.resample_rate, 48000, "48 kHz (Standard Studio)");
                                                        ui.selectable_value(&mut config.resample_rate, 96000, "96 kHz (Hi-Res Audiophile)");
                                                        ui.selectable_value(&mut config.resample_rate, 192000, "192 kHz (Ultra High Precision)");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "ReplayGain Mode", "Automated loudness compensation standard", |ui| {
                                                egui::ComboBox::from_id_salt("replaygain_pref")
                                                    .selected_text(match config.replaygain_mode.as_str() {
                                                        "track" => "Track Gain",
                                                        "album" => "Album Gain",
                                                        _ => "Disabled",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.replaygain_mode, "no".to_string(), "Disabled");
                                                        ui.selectable_value(&mut config.replaygain_mode, "track".to_string(), "Track Gain (Per Song)");
                                                        ui.selectable_value(&mut config.replaygain_mode, "album".to_string(), "Album Gain (Per Release)");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "ReplayGain Preamp Boost / Attenuation", "Extra headroom or loudness boost applied on top of ReplayGain metadata", |ui| {
                                                ui.add(egui::Slider::new(&mut config.replaygain_preamp, -15.0..=15.0).step_by(0.5).suffix(" dB"));
                                            });
                                        });
                                    }
                                    ("Audio", "Language & Track Priority") => {
                                        section_header(ui, "Audio  ›  Language & Track Priority", "Audio Language & Track Priority", "Configure preferred spoken languages, surround track prioritization, and commentary filtering.");
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Language Priority Sequence").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.label(RichText::new("VortexPlayer automatically picks the highest priority matching audio stream. Enter ISO-639 codes separated by commas (e.g. 'en,eng,ja,jpn').").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                            ui.add_space(4.0);

                                            let prev_alang = config.audio_languages.clone();
                                            settings_row(ui, "Preferred Audio Languages (alang)", "Ordered list of preferred audio streams", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.audio_languages).hint_text("en,eng,ja,jpn,hi,hin").desired_width(220.0));
                                            });
                                            if config.audio_languages != prev_alang {
                                                if let Some(p) = player {
                                                    p.set_property_string("alang", &config.audio_languages);
                                                }
                                            }

                                            ui.separator();
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(RichText::new("Quick Presets:").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_secondary).strong());
                                                let presets = [
                                                    ("Default (EN / JA / HI)", "en,eng,ja,jpn,hi,hin"),
                                                    ("English Only", "en,eng,mul"),
                                                    ("Japanese / Anime", "ja,jpn,en,eng"),
                                                    ("Hindi / Bollywood", "hi,hin,en,eng"),
                                                    ("Spanish", "es,spa,en,eng"),
                                                    ("French", "fr,fra,fre,en,eng"),
                                                    ("German", "de,deu,ger,en,eng"),
                                                    ("Korean", "ko,kor,en,eng"),
                                                    ("Original / Auto", "auto"),
                                                ];
                                                for (name, val) in presets {
                                                    let is_sel = config.audio_languages == val;
                                                    if ui.selectable_label(is_sel, name).clicked() {
                                                        config.audio_languages = val.to_string();
                                                        if let Some(p) = player {
                                                            p.set_property_string("alang", &config.audio_languages);
                                                        }
                                                    }
                                                }
                                            });

                                            ui.add_space(2.0);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(RichText::new("Add Tag:").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                let tags = [
                                                    ("English (+en)", "en,eng"),
                                                    ("Japanese (+ja)", "ja,jpn"),
                                                    ("Hindi (+hi)", "hi,hin"),
                                                    ("Spanish (+es)", "es,spa"),
                                                    ("French (+fr)", "fr,fra"),
                                                    ("German (+de)", "de,deu"),
                                                    ("Korean (+ko)", "ko,kor"),
                                                    ("Chinese (+zh)", "zh,chi,zho"),
                                                    ("Russian (+ru)", "ru,rus"),
                                                    ("Italian (+it)", "it,ita"),
                                                    ("Portuguese (+pt)", "pt,por"),
                                                ];
                                                for (label, code) in tags {
                                                    if ui.small_button(label).clicked() {
                                                        append_lang_tags(&mut config.audio_languages, code);
                                                        if let Some(p) = player {
                                                            p.set_property_string("alang", &config.audio_languages);
                                                        }
                                                    }
                                                }
                                                if ui.small_button("✕ Clear").clicked() {
                                                    config.audio_languages.clear();
                                                    if let Some(p) = player {
                                                        p.set_property_string("alang", "");
                                                    }
                                                }
                                            });
                                        });

                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Smart Track Prioritization & Filters").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.add_space(4.0);

                                            settings_row(ui, "Prefer Surround Sound Streams", "Prioritize multi-channel 7.1 / 5.1 / Atmos audio streams over stereo tracks within the preferred language", |ui| {
                                                fluent_switch(ui, &mut config.prefer_surround_audio);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Filter Commentary & Audio Descriptions", "Skip director commentary, visual descriptions, and secondary narrative tracks during automatic track selection", |ui| {
                                                fluent_switch(ui, &mut config.ignore_commentary_audio);
                                            });
                                        });
                                    }

                                    // ──────────────────────────────────────────────
                                    // 5. SUBTITLES (VORTEX-GRADE CUSTOMIZATION)
                                    // ──────────────────────────────────────────────
                                    ("Subtitles", "Font & Typography") | ("Subtitles", "Typography & Positioning") => {
                                        section_header(ui, "Subtitles  ›  Font & Typography", "Font & Typography", "Custom typeface, font scaling, bold/italic weights, and letter spacing.");
                                        render_subtitle_preview(ui, config);
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Font Family", "Primary subtitle typeface name", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.subtitle_sub_font).hint_text("e.g. Segoe UI, Arial, Trebuchet MS"));
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new("Quick Fonts:").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                for font in &["Segoe UI", "Arial", "Trebuchet MS", "Verdana", "Inter", "Roboto", "Consolas", "Georgia"] {
                                                    let is_sel = config.subtitle_sub_font == *font;
                                                    if ui.selectable_label(is_sel, *font).clicked() {
                                                        config.subtitle_sub_font = font.to_string();
                                                    }
                                                }
                                            });
                                            ui.separator();
                                            settings_row(ui, "Font Size", "Baseline typography point size (pt)", |ui| {
                                                ui.horizontal(|ui| {
                                                    if ui.small_button("−").clicked() {
                                                        config.subtitle_font_size = (config.subtitle_font_size - 1.0).max(12.0);
                                                    }
                                                    ui.add(egui::Slider::new(&mut config.subtitle_font_size, 12.0..=72.0).suffix(" pt"));
                                                    if ui.small_button("+").clicked() {
                                                        config.subtitle_font_size = (config.subtitle_font_size + 1.0).min(72.0);
                                                    }
                                                    if ui.small_button("↺ 28").clicked() {
                                                        config.subtitle_font_size = 28.0;
                                                    }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Bold Font Weight", "Render subtitles with bold stroke thickness", |ui| {
                                                fluent_switch(ui, &mut config.subtitle_bold);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Italic Font Style", "Render subtitles in italicized typeface", |ui| {
                                                fluent_switch(ui, &mut config.subtitle_italic);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Letter / Character Spacing", "Fine tracking distance between letters", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.subtitle_letter_spacing, -4.0..=10.0).suffix(" px"));
                                                    if ui.small_button("↺ 0").clicked() {
                                                        config.subtitle_letter_spacing = 0.0;
                                                    }
                                                });
                                            });
                                        });
                                    }
                                    ("Subtitles", "Colors, Outlines & Shadow") => {
                                        section_header(ui, "Subtitles  ›  Colors, Outlines & Shadow", "Colors, Outlines & Drop Shadow", "High-contrast font colors, stroke borders, soft blur glow, and shadow depth.");
                                        render_subtitle_preview(ui, config);
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            // Text Color
                                            settings_row(ui, "Subtitle Text Color", "Primary fill color for unstyled subtitles", |ui| {
                                                ui.horizontal(|ui| {
                                                    let mut col = parse_hex_color(&config.subtitle_color);
                                                    if ui.color_edit_button_srgba(&mut col).changed() {
                                                        config.subtitle_color = color_to_hex(col);
                                                    }
                                                    ui.add(egui::TextEdit::singleline(&mut config.subtitle_color).desired_width(75.0));
                                                });
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new("Preset Colors:").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                let swatches = [
                                                    ("White", "#FFFFFF"),
                                                    ("Vortex Gold", "#FFE600"),
                                                    ("Bright Yellow", "#FFFF00"),
                                                    ("Soft Amber", "#FFCC00"),
                                                    ("Cyan", "#00FFFF"),
                                                    ("Mint", "#A8FFB2"),
                                                ];
                                                for (name, hex) in swatches {
                                                    if ui.selectable_label(config.subtitle_color.eq_ignore_ascii_case(hex), name).clicked() {
                                                        config.subtitle_color = hex.to_string();
                                                    }
                                                }
                                            });
                                            ui.separator();

                                            // Outline / Stroke
                                            settings_row(ui, "Outline / Stroke Color", "Border color enclosing subtitle typography", |ui| {
                                                ui.horizontal(|ui| {
                                                    let mut col = parse_hex_color(&config.subtitle_outline_color);
                                                    if ui.color_edit_button_srgba(&mut col).changed() {
                                                        config.subtitle_outline_color = color_to_hex(col);
                                                    }
                                                    ui.add(egui::TextEdit::singleline(&mut config.subtitle_outline_color).desired_width(75.0));
                                                });
                                            });
                                            settings_row(ui, "Outline Thickness", "Stroke border width around letters", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.subtitle_outline_width, 0.0..=8.0).suffix(" px"));
                                                    if ui.small_button("Thin").clicked() { config.subtitle_outline_width = 1.5; }
                                                    if ui.small_button("Medium").clicked() { config.subtitle_outline_width = 2.5; }
                                                    if ui.small_button("Thick").clicked() { config.subtitle_outline_width = 4.0; }
                                                    if ui.small_button("Off").clicked() { config.subtitle_outline_width = 0.0; }
                                                });
                                            });
                                            settings_row(ui, "Outline Soft Blur Radius", "Sub-pixel gaussian blur for soft cinematic glow", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.subtitle_border_blur, 0.0..=10.0).suffix(" px"));
                                                    if ui.small_button("↺ 0").clicked() { config.subtitle_border_blur = 0.0; }
                                                });
                                            });
                                            ui.separator();

                                            // Drop Shadow
                                            settings_row(ui, "Drop Shadow Color", "Tint and transparency of subtitle shadow", |ui| {
                                                ui.horizontal(|ui| {
                                                    let mut col = parse_hex_color(&config.subtitle_shadow_color);
                                                    if ui.color_edit_button_srgba(&mut col).changed() {
                                                        config.subtitle_shadow_color = color_to_hex(col);
                                                    }
                                                    ui.add(egui::TextEdit::singleline(&mut config.subtitle_shadow_color).desired_width(85.0));
                                                });
                                            });
                                            settings_row(ui, "Drop Shadow Distance", "3D projection offset behind characters", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.subtitle_shadow_offset, 0.0..=10.0).suffix(" px"));
                                                    if ui.small_button("Subtle").clicked() { config.subtitle_shadow_offset = 1.5; }
                                                    if ui.small_button("Default").clicked() { config.subtitle_shadow_offset = 2.0; }
                                                    if ui.small_button("Deep").clicked() { config.subtitle_shadow_offset = 4.0; }
                                                    if ui.small_button("None").clicked() { config.subtitle_shadow_offset = 0.0; }
                                                });
                                            });
                                            ui.separator();

                                            // Background Bounding Box
                                            settings_row(ui, "Background Bounding Box", "Display opaque or semi-transparent strip behind subtitles (Vortex style)", |ui| {
                                                fluent_switch(ui, &mut config.subtitle_background_box);
                                            });
                                            if config.subtitle_background_box {
                                                settings_row(ui, "Background Box Color & Opacity", "Tint and alpha level for bounding background strip", |ui| {
                                                    ui.horizontal(|ui| {
                                                        let mut col = parse_hex_color(&config.subtitle_background_color);
                                                        if ui.color_edit_button_srgba(&mut col).changed() {
                                                            config.subtitle_background_color = color_to_hex(col);
                                                        }
                                                        ui.add(egui::TextEdit::singleline(&mut config.subtitle_background_color).desired_width(85.0));
                                                    });
                                                });
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new("Quick Opacity:").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                    if ui.button("40% Tint").clicked() { config.subtitle_background_color = "#66000000".to_string(); }
                                                    if ui.button("60% Standard").clicked() { config.subtitle_background_color = "#99000000".to_string(); }
                                                    if ui.button("80% Heavy").clicked() { config.subtitle_background_color = "#CC000000".to_string(); }
                                                    if ui.button("100% Solid").clicked() { config.subtitle_background_color = "#FF000000".to_string(); }
                                                });
                                            }
                                        });
                                    }
                                    ("Subtitles", "Position, Margins & Canvas") => {
                                        section_header(ui, "Subtitles  ›  Position, Margins & Canvas", "Position, Alignment & Canvas", "Screen vertical position, horizontal/vertical alignment, edge margins, and letterbox bounds.");
                                        render_subtitle_preview(ui, config);
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Vertical Position", "Vertical distance from top of screen (% from 0 to 115)", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.subtitle_vertical_pos, 0.0..=115.0).suffix(" %"));
                                                    if ui.small_button("Bottom Edge (102%)").clicked() { config.subtitle_vertical_pos = 102.0; }
                                                    if ui.small_button("Standard (92%)").clicked() { config.subtitle_vertical_pos = 92.0; }
                                                    if ui.small_button("Center (50%)").clicked() { config.subtitle_vertical_pos = 50.0; }
                                                    if ui.small_button("Top (10%)").clicked() { config.subtitle_vertical_pos = 10.0; }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Horizontal Alignment", "Screen horizontal text anchoring", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.selectable_value(&mut config.subtitle_align_x, "left".to_string(), "Left");
                                                    ui.selectable_value(&mut config.subtitle_align_x, "center".to_string(), "Center (Default)");
                                                    ui.selectable_value(&mut config.subtitle_align_x, "right".to_string(), "Right");
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Vertical Alignment", "Screen vertical text baseline reference", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.selectable_value(&mut config.subtitle_align_y, "bottom".to_string(), "Bottom (Default)");
                                                    ui.selectable_value(&mut config.subtitle_align_y, "center".to_string(), "Center");
                                                    ui.selectable_value(&mut config.subtitle_align_y, "top".to_string(), "Top");
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Horizontal Edge Margins", "Left and right safe margin border padding", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.subtitle_margin_x, 0..=200).suffix(" px"));
                                                    if ui.small_button("↺ 25").clicked() { config.subtitle_margin_x = 25; }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Vertical Edge Margins", "Top and bottom safe margin border padding", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::Slider::new(&mut config.subtitle_margin_y, 0..=150).suffix(" px"));
                                                    if ui.small_button("↺ 22").clicked() { config.subtitle_margin_y = 22; }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Display Canvas Placement", "Letterbox black bars vs inside video bounds", |ui| {
                                                ui.vertical(|ui| {
                                                    ui.radio_value(&mut config.subtitle_render_to_video, false, "Render in Black Bar Letterbox (Recommended)");
                                                    ui.radio_value(&mut config.subtitle_render_to_video, true, "Force Render Inside Video Frame Pixels");
                                                });
                                            });
                                        });
                                    }
                                    ("Subtitles", "Engine, ASS & Dual Subtitles") | ("Subtitles", "Engine & Dual Subtitles") => {
                                        section_header(ui, "Subtitles  ›  Engine, ASS & Dual Subtitles", "Renderer Engine, ASS Styling & Dual Subtitles", "ASS/SSA override control, multi-track dual subtitles, and format rendering engine.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "ASS/SSA Styling Override Mode", "Control whether to preserve or override styled anime/fan subtitles", |ui| {
                                                egui::ComboBox::from_id_salt("ass_override_mode")
                                                    .selected_text(match config.subtitle_ass_override.as_str() {
                                                        "no" => "Strict / Original (Preserve All ASS Effects)",
                                                        "scale" => "Smart Scale (Scale to Resolution - Recommended)",
                                                        "yes" => "Allow Font & Sizing Overrides",
                                                        "force" => "Force All VortexPlayer Styles (Font, Color, Outline)",
                                                        "strip" => "Strip ASS Tags (Render as Plain Subtitles)",
                                                        _ => "Smart Scale",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.subtitle_ass_override, "scale".to_string(), "Smart Scale (Scale to Resolution - Recommended)");
                                                        ui.selectable_value(&mut config.subtitle_ass_override, "no".to_string(), "Strict / Original (Preserve All ASS Effects)");
                                                        ui.selectable_value(&mut config.subtitle_ass_override, "yes".to_string(), "Allow Font & Sizing Overrides");
                                                        ui.selectable_value(&mut config.subtitle_ass_override, "force".to_string(), "Force All VortexPlayer Styles (Font, Color, Outline)");
                                                        ui.selectable_value(&mut config.subtitle_ass_override, "strip".to_string(), "Strip ASS Tags (Render as Plain Subtitles)");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Secondary / Dual Subtitle Position", "Vertical position of secondary language track for side-by-side learning", |ui| {
                                                ui.horizontal(|ui| {
                                                    let mut sec_pos = config.subtitle_secondary_pos as f32;
                                                    let slider = ui.add(egui::Slider::new(&mut sec_pos, 0.0..=100.0).suffix(" %"));
                                                    if slider.changed() {
                                                        config.subtitle_secondary_pos = sec_pos as f64;
                                                    }
                                                    if ui.small_button("Top (10%)").clicked() { config.subtitle_secondary_pos = 10.0; }
                                                    if ui.small_button("Upper-Third (25%)").clicked() { config.subtitle_secondary_pos = 25.0; }
                                                    if ui.small_button("Bottom (90%)").clicked() { config.subtitle_secondary_pos = 90.0; }
                                                });
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Multi-Track Subtitle Engine & Dual Playback").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.label(RichText::new("• Primary Subtitle: Rendered cleanly along the bottom of the video viewport\n• 2nd Dual Subtitle: Rendered along the top of the viewport for simultaneous language acquisition\n• Format Support: ASS, SSA, SRT, VTT, SUB, SAMI with full embedded font attachment rendering").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                        });
                                    }
                                    ("Subtitles", "Language Priority & Download") => {
                                        section_header(ui, "Subtitles  ›  Language Priority & Download", "Subtitle Language Priority & Downloader", "Configure preferred subtitle languages, forced track matching, and OpenSubtitles integration.");
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Language Priority Sequence").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.label(RichText::new("VortexPlayer automatically scans embedded and external subtitles in priority order. Enter comma-separated language tags (or 'no' to disable by default).").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                            ui.add_space(4.0);

                                            let prev_slang = config.subtitle_languages.clone();
                                            settings_row(ui, "Preferred Subtitle Languages (slang)", "Ordered list of subtitle languages", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.subtitle_languages).hint_text("en,eng,hi,hin,ja,jpn").desired_width(220.0));
                                            });
                                            if config.subtitle_languages != prev_slang {
                                                if let Some(p) = player {
                                                    p.set_property_string("slang", &config.subtitle_languages);
                                                }
                                            }

                                            ui.separator();
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(RichText::new("Quick Presets:").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_secondary).strong());
                                                let presets = [
                                                    ("Default (EN / HI / JA)", "en,eng,hi,hin,ja,jpn"),
                                                    ("English Only", "en,eng,enUS"),
                                                    ("Hindi / Indian", "hi,hin,en,eng"),
                                                    ("Japanese / Anime", "ja,jpn,en,eng"),
                                                    ("Spanish", "es,spa,en,eng"),
                                                    ("French", "fr,fra,fre,en,eng"),
                                                    ("German", "de,deu,ger,en,eng"),
                                                    ("Korean", "ko,kor,en,eng"),
                                                    ("None (Off by Default)", "no"),
                                                ];
                                                for (name, val) in presets {
                                                    let is_sel = config.subtitle_languages == val;
                                                    if ui.selectable_label(is_sel, name).clicked() {
                                                        config.subtitle_languages = val.to_string();
                                                        if let Some(p) = player {
                                                            p.set_property_string("slang", &config.subtitle_languages);
                                                        }
                                                    }
                                                }
                                            });

                                            ui.add_space(2.0);
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(RichText::new("Add Tag:").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                                let tags = [
                                                    ("English (+en)", "en,eng"),
                                                    ("Hindi (+hi)", "hi,hin"),
                                                    ("Japanese (+ja)", "ja,jpn"),
                                                    ("Spanish (+es)", "es,spa"),
                                                    ("French (+fr)", "fr,fra"),
                                                    ("German (+de)", "de,deu"),
                                                    ("Korean (+ko)", "ko,kor"),
                                                    ("Chinese (+zh)", "zh,chi,zho"),
                                                    ("Russian (+ru)", "ru,rus"),
                                                    ("Italian (+it)", "it,ita"),
                                                    ("Portuguese (+pt)", "pt,por"),
                                                ];
                                                for (label, code) in tags {
                                                    if ui.small_button(label).clicked() {
                                                        append_lang_tags(&mut config.subtitle_languages, code);
                                                        if let Some(p) = player {
                                                            p.set_property_string("slang", &config.subtitle_languages);
                                                        }
                                                    }
                                                }
                                                if ui.small_button("✕ Clear").clicked() {
                                                    config.subtitle_languages.clear();
                                                    if let Some(p) = player {
                                                        p.set_property_string("slang", "");
                                                    }
                                                }
                                            });
                                        });

                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Subtitle Selection & Auto-Matching Rules").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.add_space(4.0);

                                            settings_row(ui, "Prefer Forced & Signs / Songs Subtitles", "Prioritize forced subtitle tracks for foreign dialogue and translations when audio is in original language", |ui| {
                                                fluent_switch(ui, &mut config.prefer_forced_subtitles);
                                            });
                                            ui.separator();
                                            settings_row(ui, "Ignore SDH / Closed Captions", "Avoid subtitles for the deaf and hard of hearing (containing audio descriptors like '[footsteps]') if regular dialog subtitles exist", |ui| {
                                                fluent_switch(ui, &mut config.ignore_sdh_subtitles);
                                            });
                                            ui.separator();
                                            settings_row(ui, "External Subtitle Auto-Match Mode", "Algorithm used to detect and match external .srt / .ass files in the media folder", |ui| {
                                                egui::ComboBox::from_id_salt("sub_auto_mode_pref")
                                                    .selected_text(match config.sub_auto_mode.as_str() {
                                                        "fuzzy" => "Fuzzy (Recommended - Matches similar filenames)",
                                                        "exact" => "Exact (Requires identical base filename)",
                                                        "all" => "All (Loads all subtitles found in directory)",
                                                        _ => "Fuzzy",
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(&mut config.sub_auto_mode, "fuzzy".to_string(), "Fuzzy (Recommended - Matches similar filenames)");
                                                        ui.selectable_value(&mut config.sub_auto_mode, "exact".to_string(), "Exact (Requires identical base filename)");
                                                        ui.selectable_value(&mut config.sub_auto_mode, "all".to_string(), "All (Loads all subtitles found in directory)");
                                                    });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Automatic Online Subtitle Downloads", "Not yet auto-triggered on playback start (use Shift+W Lookup / OPENSUBTITLES_API_KEY)", |ui| {
                                                fluent_switch(ui, &mut config.auto_download_subtitles);
                                            });
                                        });

                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            let os_skin = crate::ui::theme::VortexTheme::current_skin();
                                            ui.horizontal(|ui| {
                                                egui::Frame::new()
                                                    .fill(os_skin.accent_primary.gamma_multiply(0.14))
                                                    .stroke(Stroke::new(1.0, os_skin.accent_primary.gamma_multiply(0.45)))
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(8, 5))
                                                    .show(ui, |ui| {
                                                        ui.label(RichText::new("OS").size(12.0).strong().color(os_skin.accent_primary));
                                                    });
                                                ui.add_space(4.0);
                                                ui.vertical(|ui| {
                                                    ui.label(RichText::new("OpenSubtitles Integration").size(13.0).strong().color(os_skin.text_primary));
                                                    ui.label(RichText::new("VortexPlayer includes an integrated OpenSubtitles studio. Press Ctrl + L at any time during playback to search, preview, and download synchronized subtitles in any language.").size(11.5).color(os_skin.text_muted));
                                                });
                                            });
                                        });
                                    }
                                    ("Subtitles", "Stremio Subtitle Hub") => {
                                        section_header(ui, "Subtitles  ›  Stremio Subtitle Hub", "Stremio Subtitle Hub & OpenSubtitles Hash", "Search OpenSubtitles v3, SubSource, SubDL, Podnapisi, YIFY, and custom Stremio subtitle addons using exact 64-bit file hashes.");
                                        settings_card(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let file_path = player.map(|p| p.stats().file_path).unwrap_or_default();
                                                let is_loading = self.stremio_loading.load(std::sync::atomic::Ordering::Relaxed);
                                                let btn_lbl = if is_loading { "⏳ Searching..." } else { "🔍 Fetch Subtitles for Current Video" };
                                                if ui.add_enabled(!is_loading && !file_path.is_empty(), egui::Button::new(btn_lbl)).clicked() {
                                                    self.stremio_loading.store(true, std::sync::atomic::Ordering::SeqCst);
                                                    let addons = config.jasp_stremio_addons.clone();
                                                    let res_arc = std::sync::Arc::clone(&self.stremio_results);
                                                    let st_arc = std::sync::Arc::clone(&self.stremio_status);
                                                    let ld_arc = std::sync::Arc::clone(&self.stremio_loading);
                                                    if let Ok(mut s) = st_arc.lock() {
                                                        *s = "Computing 64-bit OpenSubtitles hash & querying Stremio addons...".to_string();
                                                    }
                                                    std::thread::spawn(move || {
                                                        let parsed = crate::jasp::filename::parse_media_filename(&file_path);
                                                        let imdb = crate::jasp::filename::resolve_imdb_id(&parsed.title, parsed.year, parsed.is_series);
                                                        let hash_res = crate::jasp::stremio::compute_opensubtitles_hash(std::path::Path::new(&file_path)).ok();
                                                        let (h_opt, sz_opt) = match hash_res {
                                                            Some((h, sz)) => (Some(h), Some(sz)),
                                                            None => (None, None),
                                                        };
                                                        let subs = if let Some(ref id) = imdb {
                                                            crate::jasp::stremio::query_stremio_subtitles(&addons, id, parsed.season, parsed.episode, h_opt.as_deref(), sz_opt)
                                                        } else {
                                                            Vec::new()
                                                        };
                                                        if let Ok(mut s) = st_arc.lock() {
                                                            *s = if imdb.is_none() {
                                                                format!("Could not resolve IMDB ID for '{}'", parsed.title)
                                                            } else {
                                                                format!("Found {} subtitles across Stremio addons", subs.len())
                                                            };
                                                        }
                                                        if let Ok(mut r) = res_arc.lock() {
                                                            *r = subs;
                                                        }
                                                        ld_arc.store(false, std::sync::atomic::Ordering::SeqCst);
                                                    });
                                                }
                                            });
                                            if let Ok(st) = self.stremio_status.lock() {
                                                if !st.is_empty() {
                                                    ui.add_space(4.0);
                                                    ui.label(RichText::new(st.as_str()).size(11.0).color(VortexTheme::current_skin().accent_primary));
                                                }
                                            }
                                            ui.separator();
                                            ui.horizontal(|ui| {
                                                ui.label("Add Custom Stremio Addon URL:");
                                                ui.add(egui::TextEdit::singleline(&mut self.stremio_addon_input).desired_width(240.0));
                                                if ui.button("+ Add").clicked() {
                                                    let url = self.stremio_addon_input.trim().to_string();
                                                    if !url.is_empty() && !config.jasp_stremio_addons.contains(&url) {
                                                        config.jasp_stremio_addons.push(url);
                                                        self.stremio_addon_input.clear();
                                                    }
                                                }
                                            });
                                            if !config.jasp_stremio_addons.is_empty() {
                                                ui.add_space(4.0);
                                                let mut remove_idx: Option<usize> = None;
                                                for (i, u) in config.jasp_stremio_addons.iter().enumerate() {
                                                    ui.horizontal(|ui| {
                                                        ui.label(RichText::new(u).size(10.5));
                                                        if ui.small_button("✕").clicked() {
                                                            remove_idx = Some(i);
                                                        }
                                                    });
                                                }
                                                if let Some(i) = remove_idx {
                                                    config.jasp_stremio_addons.remove(i);
                                                }
                                            }
                                        });
                                        // Poll any completed background Stremio subtitle download
                                        let finished_sub: Option<(String, Result<std::path::PathBuf, String>)> = ui
                                            .ctx()
                                            .data(|d| d.get_temp::<std::sync::Arc<std::sync::Mutex<Option<(String, Result<std::path::PathBuf, String>)>>>>(egui::Id::new("stremio_dl_slot")))
                                            .and_then(|slot| slot.lock().ok().and_then(|mut g| g.take()));
                                        if let Some((lang, res)) = finished_sub {
                                            match res {
                                                Ok(sub_path) => {
                                                    if let Some(p) = player {
                                                        p.load_external_subtitle(&sub_path.to_string_lossy());
                                                    }
                                                    self.feedback_message = format!("Loaded {} subtitle", lang);
                                                }
                                                Err(e) => {
                                                    self.feedback_message = format!("Subtitle download failed: {}", e);
                                                }
                                            }
                                        }
                                        let subs_snapshot: Vec<crate::jasp::stremio::StremioSubtitle> = self
                                            .stremio_results
                                            .lock()
                                            .map(|g| g.iter().take(40).cloned().collect())
                                            .unwrap_or_default();
                                        if !subs_snapshot.is_empty() {
                                            ui.add_space(8.0);
                                            settings_card(ui, |ui| {
                                                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                                                    for sub in &subs_snapshot {
                                                        ui.horizontal(|ui| {
                                                            ui.label(RichText::new(format!("[{}]", sub.lang.to_uppercase())).strong().size(11.0).color(VortexTheme::current_skin().accent_primary));
                                                            ui.label(RichText::new(&sub.addon_name).size(11.0));
                                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                if ui.small_button("Load").clicked() {
                                                                    let slot = ui.ctx().data_mut(|d| {
                                                                        d.get_temp_mut_or_default::<std::sync::Arc<std::sync::Mutex<Option<(String, Result<std::path::PathBuf, String>)>>>>(egui::Id::new("stremio_dl_slot")).clone()
                                                                    });
                                                                    let url = sub.url.clone();
                                                                    let lang = sub.lang.clone();
                                                                    let ctx_c = ui.ctx().clone();
                                                                    self.feedback_message = format!("Downloading {} subtitle...", lang);
                                                                    std::thread::spawn(move || {
                                                                        let res = crate::jasp::stremio::download_subtitle_to_temp(&url, &lang);
                                                                        if let Ok(mut g) = slot.lock() {
                                                                            *g = Some((lang, res));
                                                                        }
                                                                        ctx_c.request_repaint();
                                                                    });
                                                                }
                                                            });
                                                        });
                                                    }
                                                });
                                            });
                                        }
                                    }

                                    // ──────────────────────────────────────────────
                                    // 6. ADVANCED
                                    // ──────────────────────────────────────────────
                                    ("Advanced", "Streaming & yt-dlp Auth") => {
                                        section_header(ui, "Advanced  ›  Streaming & yt-dlp Auth", "Streaming & yt-dlp Auth", "Configure yt-dlp quality selectors, cookies authentication, SponsorBlock chapter marking, and proxy settings.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Default yt-dlp Format Selector", "Video/audio quality selector passed to yt-dlp for web streams", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut config.ytdl_format).desired_width(230.0));
                                                    egui::ComboBox::from_id_salt("ytdl_fmt_preset")
                                                        .selected_text("Presets")
                                                        .show_ui(ui, |ui| {
                                                            for &(label, fmt) in &[
                                                                ("Best Available", "bestvideo+bestaudio/best"),
                                                                ("Max 2160p (4K)", "bestvideo[height<=2160]+bestaudio/best[height<=2160]"),
                                                                ("Max 1440p", "bestvideo[height<=1440]+bestaudio/best[height<=1440]"),
                                                                ("Max 1080p", "bestvideo[height<=1080]+bestaudio/best[height<=1080]"),
                                                                ("Max 720p", "bestvideo[height<=720]+bestaudio/best[height<=720]"),
                                                                ("Audio Only", "bestaudio/best"),
                                                            ] {
                                                                if ui.selectable_label(config.ytdl_format == fmt, label).clicked() {
                                                                    config.ytdl_format = fmt.to_string();
                                                                }
                                                            }
                                                        });
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "yt-dlp Cookies File (cookies.txt)", "Netscape cookies file for age-restricted, region-locked, or member web streams", |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.add(egui::TextEdit::singleline(&mut config.ytdl_cookies_file).hint_text("Optional path to cookies.txt").desired_width(220.0));
                                                    if ui.button("Browse...").clicked() {
                                                        if let Some(p) = rfd::FileDialog::new().add_filter("Cookies", &["txt"]).pick_file() {
                                                            config.ytdl_cookies_file = p.to_string_lossy().to_string();
                                                        }
                                                    }
                                                    if !config.ytdl_cookies_file.is_empty() && ui.small_button("✕").clicked() {
                                                        config.ytdl_cookies_file.clear();
                                                    }
                                                });
                                            });
                                            ui.separator();
                                            settings_row(ui, "Enable SponsorBlock Markers (yt-dlp)", "Fetch SponsorBlock segment chapters on YouTube videos (pairs with Auto-Skip)", |ui| {
                                                fluent_switch(ui, &mut config.ytdl_sponsorblock_enabled);
                                            });
                                            ui.separator();
                                            settings_row(ui, "HTTP / SOCKS5 Proxy URL", "Optional proxy URL forwarded to mpv & yt-dlp streams", |ui| {
                                                ui.add(egui::TextEdit::singleline(&mut config.http_proxy).hint_text("http://127.0.0.1:7890").desired_width(240.0));
                                            });
                                        });
                                    }
                                    ("Advanced", "Profiles, Backup & Reset") => {
                                        section_header(ui, "Advanced  ›  Profiles, Backup & Reset", "Profiles, Backup & Reset", "Tune engine buffers, inject custom mpv properties, and manage configuration files.");
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Demuxer Readahead Cache", "Forward read buffer duration for instant seek response", |ui| {
                                                ui.add(egui::Slider::new(&mut config.cache_demuxer_sec, 5.0..=180.0).suffix(" sec"));
                                            });
                                            ui.separator();
                                            settings_row(ui, "Max Demuxer Memory Cache", "Maximum RAM allocated for stream buffering", |ui| {
                                                ui.add(egui::Slider::new(&mut config.cache_demuxer_mb, 32..=2048).suffix(" MB"));
                                            });
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            ui.label(RichText::new("Custom mpv.conf Parameters & Engine Direct Overrides").size(13.0).strong().color(crate::ui::theme::VortexTheme::current_skin().text_primary));
                                            ui.label(RichText::new("Inject arbitrary key=value parameters directly into the underlying media engine pipeline:").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                            ui.add(
                                                egui::TextEdit::multiline(&mut config.custom_mpv_options)
                                                    .hint_text("e.g.\ndemuxer-max-bytes=500MiB\ninterpolation=yes\ntscale=oversample\nhwdec-codecs=all")
                                                    .desired_width(ui.available_width())
                                                    .desired_rows(5)
                                                    .font(egui::TextStyle::Monospace),
                                            );
                                        });
                                        ui.add_space(8.0);
                                        settings_card(ui, |ui| {
                                            settings_row(ui, "Configuration File", "Active config path in user AppData", |ui| {
                                                ui.label(RichText::new("%APPDATA%/vortex-player/config.json").size(11.5).monospace().color(crate::ui::theme::VortexTheme::current_skin().text_secondary));
                                            });
                                            ui.separator();
                                            ui.horizontal(|ui| {
                                                if ui.button("Export Settings...").clicked() {
                                                    if let Some(dest) = rfd::FileDialog::new()
                                                        .add_filter("Configuration (*.json)", &["json"])
                                                        .set_file_name("vortex-config-backup.json")
                                                        .save_file()
                                                    {
                                                        if let Ok(json_str) = serde_json::to_string_pretty(config) {
                                                            match std::fs::write(&dest, json_str) {
                                                                Ok(()) => {
                                                                    self.feedback_message = format!("Exported settings to {}", dest.file_name().and_then(|n| n.to_str()).unwrap_or("file"));
                                                                }
                                                                Err(e) => {
                                                                    self.feedback_message = format!("Export failed: {}", e);
                                                                }
                                                            }
                                                            self.save_feedback_time = ui.ctx().input(|i| i.time);
                                                        }
                                                    }
                                                }
                                                if ui.button("Import Settings...").clicked() {
                                                    if let Some(src) = rfd::FileDialog::new()
                                                        .add_filter("Configuration (*.json)", &["json"])
                                                        .pick_file()
                                                    {
                                                        match std::fs::read_to_string(&src) {
                                                            Ok(json_str) => match serde_json::from_str::<AppConfig>(&json_str) {
                                                                Ok(imported) => {
                                                                    *config = imported;
                                                                    VortexTheme::apply(ui.ctx(), config.theme_mode);
                                                                    self.feedback_message = format!("Imported settings from {}", src.file_name().and_then(|n| n.to_str()).unwrap_or("file"));
                                                                }
                                                                Err(e) => {
                                                                    self.feedback_message = format!("Invalid settings file: {}", e);
                                                                }
                                                            },
                                                            Err(e) => {
                                                                self.feedback_message = format!("Import failed: {}", e);
                                                            }
                                                        }
                                                        self.save_feedback_time = ui.ctx().input(|i| i.time);
                                                    }
                                                }
                                                if ui.button(RichText::new("Reset All Defaults").color(Color32::from_rgb(235, 95, 95))).clicked() {
                                                    *config = AppConfig::default();
                                                    VortexTheme::apply(ui.ctx(), config.theme_mode);
                                                }
                                            });
                                        });
                                    }

                                        _ => {
                                            ui.label("Select a category from the navigation tree.");
                                        }
                                    }
                                } else {
                                    ui.add_space(8.0);
                                    ui.label(RichText::new("Tip: Click 'Open Page →' on any search result above to navigate directly to its controls.").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                }
                            });
                    });
                });

                ui.add_space(6.0);
                egui::Frame::new()
                    .fill(skin.bg_titlebar)
                    .stroke(Stroke::new(1.0, skin.border_dark))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);

                            // Left live status / feedback toast
                            ui.label(RichText::new("●").color(Color32::from_rgb(80, 220, 120)).size(9.5));
                            let now = ui.ctx().input(|i| i.time);
                            let show_feedback = !self.feedback_message.is_empty() && (now - self.save_feedback_time < 4.0);
                            if show_feedback {
                                ui.label(RichText::new(&self.feedback_message).size(11.5).strong().color(skin.accent_primary));
                            } else {
                                ui.label(RichText::new(format!("{}  •  Auto-saved on Apply", config.hardware_decoding)).size(11.0).color(skin.text_muted));
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let apply_to_player = |cfg: &AppConfig| {
                                    crate::platform::set_window_corner_style(&cfg.window_corner_style);
                                    if let Some(p) = player {
                                        let ch_str = match cfg.audio_channels.as_str() {
                                            "auto" | "auto-safe" | "" => "auto",
                                            "2.0" => "stereo",
                                            "1.0" => "mono",
                                            other => other,
                                        };
                                        p.set_audio_device(&cfg.audio_device);
                                        p.set_audio_format(&cfg.audio_bit_depth);
                                        p.set_resampler_quality(&cfg.resampler_quality);
                                        p.set_audio_channels(ch_str);
                                        p.set_audio_delay(cfg.audio_delay);
                                        p.set_wasapi_exclusive(cfg.wasapi_exclusive);
                                        p.set_equalizer(cfg.eq_enabled, &cfg.eq_bands);
                                        p.set_hwdec(&cfg.hardware_decoding);
                                        p.set_aspect_ratio(&cfg.aspect_ratio);
                                        p.set_video_align_y(&cfg.video_align_y);
                                        p.set_video_brightness(cfg.video_brightness - 100.0);
                                        p.set_video_contrast(cfg.video_contrast - 100.0);
                                        p.set_video_saturation(cfg.video_saturation - 100.0);
                                        p.set_video_hue(cfg.video_hue);
                                        p.set_video_gamma(cfg.video_gamma - 100.0);
                                        p.set_named_audio_filter("surround_eq", &cfg.surround_eq.build_audio_filter_string());
                                        p.apply_all_subtitle_settings(cfg);
                                        p.set_property_string("video-sync", &cfg.video_sync_mode);
                                        p.set_property_string("framedrop", &cfg.framedrop_mode);
                                        p.set_hdr_tone_mapping(&cfg.hdr_tone_mapping);
                                        p.set_hdr_compute_peak(cfg.hdr_compute_peak);
                                        p.set_hdr_colorspace_hint(cfg.hdr_target_colorspace_hint);
                                        p.set_dither_depth(&cfg.dither_depth);
                                        p.set_gamut_mapping(&cfg.gamut_mapping_mode);
                                        p.apply_shaders(&cfg.shaders);
                                        let mut fx = crate::engine::VideoEffectsConfig::default();
                                        fx.deband = cfg.video_deband;
                                        fx.flip_horizontal = cfg.video_flip_horizontal;
                                        fx.flip_vertical = cfg.video_flip_vertical;
                                        fx.lut_file = cfg.lut_file.clone();
                                        fx.sharpen = cfg.video_sharpen;
                                        fx.auto_crop_black_bars = cfg.auto_crop_black_bars;
                                        if cfg.video_deinterlace {
                                            fx.deinterlace = crate::engine::DeinterlaceMode::Yadif;
                                        }
                                        p.set_property_string("deband", if cfg.video_deband { "yes" } else { "no" });
                                        p.set_video_filter(&fx.build_video_filter_string());
                                        p.set_speed(cfg.playback_speed);
                                        p.set_volume(cfg.volume);
                                        p.set_property_string("alang", &cfg.audio_languages);
                                        p.set_property_string("slang", &cfg.subtitle_languages);
                                        p.set_property_string("sub-auto", &cfg.sub_auto_mode);
                                        p.set_replaygain(&cfg.replaygain_mode, cfg.replaygain_preamp);
                                        p.apply_ytdl_options(cfg);
                                        p.set_audio_normalize(cfg.audio_normalize);
                                        let mut dsp = crate::engine::AudioDspConfig::default();
                                        dsp.enabled = cfg.eq_enabled;
                                        dsp.bands = cfg.eq_bands.clone();
                                        dsp.normalize = cfg.audio_normalize;
                                        dsp.vocal_remover = cfg.vocal_remover;
                                        dsp.voice_enhance = cfg.voice_enhance;
                                        dsp.stereo_widen = cfg.stereo_widen;
                                        dsp.audio_delay = cfg.audio_delay;
                                        p.apply_audio_dsp(&dsp);
                                        if cfg.stereo_widen.is_finite() && cfg.stereo_widen > 0.01 {
                                            p.set_named_audio_filter(
                                                "stereo_widen",
                                                &format!("extrastereo=m={:.2}", (1.0 + cfg.stereo_widen).clamp(1.0, 3.0)),
                                            );
                                        } else {
                                            p.set_named_audio_filter("stereo_widen", "");
                                        }
                                        if cfg.resample_rate > 0 {
                                            p.set_property_string("audio-samplerate", &format!("{}", cfg.resample_rate));
                                        } else {
                                            p.set_property_string("audio-samplerate", "0");
                                        }
                                        p.set_property_double("demuxer-readahead-secs", cfg.cache_demuxer_sec);
                                        let cache_bytes = (cfg.cache_demuxer_mb as u64) * 1024 * 1024;
                                        p.set_property_string("demuxer-max-bytes", &format!("{}", cache_bytes));
                                        for line in cfg.custom_mpv_options.lines() {
                                            let trimmed = line.trim();
                                            if trimmed.is_empty() || trimmed.starts_with('#') { continue; }
                                            if let Some((k, v)) = trimmed.split_once('=') {
                                                p.set_property_string(k.trim(), v.trim());
                                            }
                                        }
                                    }
                                };

                                let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if enter_pressed && !ui.memory(|m| m.focused().is_some()) {
                                    apply_to_player(config);
                                    let _ = config.save();
                                    self.backup_config = None;
                                    should_close = true;
                                }

                                let apply_close_btn = ui.add(
                                    egui::Button::new(RichText::new("Apply & Close").strong().color(contrast_text_on(skin.accent_primary)))
                                        .fill(skin.accent_primary)
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(6))
                                        .min_size(Vec2::new(118.0, 28.0)),
                                );
                                if apply_close_btn.clicked() {
                                    apply_to_player(config);
                                    let _ = config.save();
                                    self.backup_config = None;
                                    should_close = true;
                                }

                                let apply_btn = ui.add(
                                    egui::Button::new(RichText::new("Apply").color(skin.text_primary))
                                        .fill(skin.bg_btn)
                                        .stroke(Stroke::new(1.0, skin.border_light))
                                        .corner_radius(CornerRadius::same(6))
                                        .min_size(Vec2::new(72.0, 28.0)),
                                );
                                if apply_btn.clicked() {
                                    apply_to_player(config);
                                    let _ = config.save();
                                    self.backup_config = Some(config.clone());
                                    self.feedback_message = "✓ Settings applied & saved".to_string();
                                    self.save_feedback_time = ui.ctx().input(|i| i.time);
                                }

                                let cancel_btn = ui.add(
                                    egui::Button::new(RichText::new("Cancel").color(skin.text_secondary))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::new(1.0, skin.border_dark))
                                        .corner_radius(CornerRadius::same(6))
                                        .min_size(Vec2::new(70.0, 28.0)),
                                );
                                if cancel_btn.clicked() {
                                    if let Some(backup) = self.backup_config.take() {
                                        *config = backup;
                                        apply_to_player(config);
                                        crate::ui::theme::VortexTheme::apply(ui.ctx(), config.theme_mode);
                                        let _ = config.save();
                                    }
                                    should_close = true;
                                }
                            });
                        });
                    });
            });

        if should_close {
            if let Some(backup) = self.backup_config.take() {
                *config = backup;
                crate::ui::theme::VortexTheme::apply(ctx, config.theme_mode);
                if let Some(p) = player {
                    p.set_audio_device(&config.audio_device);
                    p.set_audio_format(&config.audio_bit_depth);
                    p.set_resampler_quality(&config.resampler_quality);
                    p.set_audio_samplerate(config.resample_rate);
                    p.set_video_brightness(config.video_brightness - 100.0);
                    p.set_video_contrast(config.video_contrast - 100.0);
                    p.set_video_saturation(config.video_saturation - 100.0);
                    p.set_video_hue(config.video_hue);
                    p.set_video_gamma(config.video_gamma - 100.0);
                    if config.video_sharpen > 0.01 {
                        p.set_named_video_filter("sharpen", &format!("unsharp=5:5:{:.2}:5:5:0.0", config.video_sharpen));
                    } else {
                        p.set_named_video_filter("sharpen", "");
                    }
                    p.set_named_audio_filter("surround_eq", &config.surround_eq.build_audio_filter_string());
                }
            }
            *is_open = false;
        }

        win_resp.map(|r| r.response.rect)
    }
}
