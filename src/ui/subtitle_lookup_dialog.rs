#![allow(dead_code)]

use crate::subtitles::online::{SubtitleDownloader, SubtitleQuery, SubtitleSearchResult};
use crate::ui::theme::VortexTheme;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Stroke, Vec2};
use std::process::Command;
use std::sync::{Arc, Mutex};

const TRANSLATE_TARGETS: &[(&str, &str)] = &[
    ("en", "EN • English"),
    ("hi", "HI • Hindi"),
    ("ja", "JA • Japanese"),
    ("ko", "KO • Korean"),
    ("zh-CN", "ZH • Chinese"),
    ("es", "ES • Spanish"),
    ("fr", "FR • French"),
    ("de", "DE • German"),
    ("pt", "PT • Portuguese"),
    ("ru", "RU • Russian"),
    ("ar", "AR • Arabic"),
];

#[derive(Debug, Clone, Default)]
pub struct InlineTranslationState {
    pub active_key: Option<(String, String)>,
    pub is_loading: bool,
    pub translated_text: Option<String>,
    pub detected_source_lang: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubtitleWordToken {
    pub display: String,
    pub clean: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct AssOverrideMeta {
    pos: Option<(f32, f32)>,
    an: Option<u8>,
}

/// Compute the rendered picture rectangle inside `video_rect` given source video
/// dimensions and user aspect-ratio override (`"auto"`, `"fill"`, `"crop_fill"`, `"16:9"`, etc.).
pub fn compute_picture_rect(
    video_rect: Rect,
    video_w: u32,
    video_h: u32,
    aspect_ratio: &str,
) -> Rect {
    let vr_w = video_rect.width().max(1.0);
    let vr_h = video_rect.height().max(1.0);
    if aspect_ratio == "fill" || aspect_ratio == "crop_fill" {
        return video_rect;
    }

    let target_ar = parse_aspect_ratio_str(aspect_ratio).unwrap_or_else(|| {
        if video_w > 0 && video_h > 0 {
            (video_w as f32) / (video_h as f32)
        } else {
            vr_w / vr_h
        }
    });

    if !target_ar.is_finite() || target_ar <= 0.05 {
        return video_rect;
    }

    let box_ar = vr_w / vr_h;
    let (pic_w, pic_h) = if box_ar > target_ar {
        (vr_h * target_ar, vr_h)
    } else {
        (vr_w, vr_w / target_ar)
    };

    Rect::from_center_size(video_rect.center(), Vec2::new(pic_w.max(1.0), pic_h.max(1.0)))
}

fn parse_aspect_ratio_str(ratio: &str) -> Option<f32> {
    let trimmed = ratio.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("auto")
        || trimmed.eq_ignore_ascii_case("no")
        || trimmed.starts_with('-')
    {
        return None;
    }
    if let Some((w, h)) = trimmed.split_once(':') {
        let wv = w.trim().parse::<f32>().ok()?;
        let hv = h.trim().parse::<f32>().ok()?;
        if wv > 0.0 && hv > 0.0 {
            return Some(wv / hv);
        }
        return None;
    }
    trimmed.parse::<f32>().ok().filter(|v| *v > 0.05)
}

/// Clean subtitle text for display and word lookup: removes ASS/SRT formatting
/// tags and skips ASS vector drawing commands (`\p1`..`\p9`).
pub fn clean_subtitle_lines(raw_text: &str, raw_ass: &str) -> Vec<String> {
    let source = if !raw_text.trim().is_empty() {
        raw_text
    } else {
        raw_ass
    };
    let mut cleaned_lines = Vec::new();
    let normalized = source.replace(r"\N", "\n").replace(r"\n", "\n");

    for line in normalized.lines() {
        let stripped = strip_ass_tags_and_drawings(line);
        let trimmed = stripped.trim();
        if !trimmed.is_empty() {
            cleaned_lines.push(trimmed.to_string());
        }
    }
    cleaned_lines
}

fn strip_ass_tags_and_drawings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_brace = false;
    let mut is_drawing = false;
    let mut tag_buf = String::new();

    for ch in line.chars() {
        match ch {
            '{' => {
                in_brace = true;
                tag_buf.clear();
            }
            '}' if in_brace => {
                in_brace = false;
                if let Some(p_idx) = tag_buf.find(r"\p") {
                    let rest = &tag_buf[p_idx + 2..];
                    if let Some(first_digit) = rest.chars().next() {
                        if first_digit.is_ascii_digit() {
                            is_drawing = first_digit != '0';
                        }
                    }
                }
            }
            _ if in_brace => {
                tag_buf.push(ch);
            }
            _ if !is_drawing => {
                out.push(ch);
            }
            _ => {}
        }
    }

    SubtitleDownloader::strip_subtitle_tags(&out)
}

/// Tokenize a subtitle sentence into individual clickable word chips, splitting
/// on whitespace and CJK/full-width phrase punctuation while trimming outer punctuation.
pub fn tokenize_subtitle_words(sentence: &str) -> Vec<SubtitleWordToken> {
    let mut tokens = Vec::new();
    let is_cjk_punct = |c: char| matches!(c, '、' | '。' | '！' | '？' | '「' | '」' | '『' | '』' | '・' | '，' | '；' | '：');

    for ws_chunk in sentence.split_whitespace() {
        for sub_chunk in ws_chunk.split(is_cjk_punct) {
            if sub_chunk.is_empty() {
                continue;
            }
            let clean = sub_chunk.trim_matches(|c: char| {
                !c.is_alphanumeric() && c != '\'' && c != '’' && c != '-'
            });
            let clean = clean.trim_matches('-');
            if clean.is_empty() {
                continue;
            }
            tokens.push(SubtitleWordToken {
                display: sub_chunk.to_string(),
                clean: clean.to_string(),
            });
        }
    }
    tokens
}

fn parse_ass_overrides(raw_ass: &str) -> AssOverrideMeta {
    let mut pos: Option<(f32, f32)> = None;
    let mut an: Option<u8> = None;

    let mut search = raw_ass;
    while let Some(open) = search.find('{') {
        let after_open = &search[open + 1..];
        let Some(close) = after_open.find('}') else {
            break;
        };
        let block = &after_open[..close];

        if pos.is_none() {
            if let Some(p_val) = extract_paren_numbers(block, r"\pos(").or_else(|| extract_paren_numbers(block, r"\move(")) {
                if p_val.len() >= 2 {
                    pos = Some((p_val[0], p_val[1]));
                }
            }
        }
        if an.is_none() {
            if let Some(an_idx) = block.find(r"\an") {
                if let Some(d) = block[an_idx + 3..].chars().next().and_then(|c| c.to_digit(10)) {
                    if (1..=9).contains(&d) {
                        an = Some(d as u8);
                    }
                }
            } else if let Some(a_idx) = block.find(r"\a") {
                let digits: String = block[a_idx + 2..].chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(ssa_a) = digits.parse::<u8>() {
                    an = match ssa_a {
                        1..=3 => Some(ssa_a),
                        5..=7 => Some(ssa_a + 2),
                        9..=11 => Some(ssa_a - 5),
                        _ => None,
                    };
                }
            }
        }

        search = &after_open[close + 1..];
    }

    AssOverrideMeta { pos, an }
}

fn extract_paren_numbers(block: &str, prefix: &str) -> Option<Vec<f32>> {
    let idx = block.find(prefix)?;
    let rest = &block[idx + prefix.len()..];
    let end = rest.find(')')?;
    let nums: Vec<f32> = rest[..end]
        .split(',')
        .filter_map(|s| s.trim().parse::<f32>().ok())
        .collect();
    if nums.is_empty() {
        None
    } else {
        Some(nums)
    }
}

/// Parameters describing active playback geometry and subtitle layout settings
/// used to estimate the exact on-screen subtitle hit box in egui logical points.
pub struct SubtitleLocateParams<'a> {
    pub video_rect: Rect,
    pub video_width: u32,
    pub video_height: u32,
    pub aspect_ratio: &'a str,
    pub sub_text: &'a str,
    pub sub_ass: &'a str,
    pub sub_play_res: (f32, f32),
    pub config: &'a crate::config::AppConfig,
}

/// Locate both the active picture rect (`pic_rect`) and estimated screen bounding
/// rectangle (`sub_zone`) of the currently visible subtitle line.
pub fn locate_subtitle_rect(
    ctx: Option<&egui::Context>,
    params: &SubtitleLocateParams<'_>,
) -> (Rect, Option<Rect>) {
    let pic_rect = compute_picture_rect(
        params.video_rect,
        params.video_width,
        params.video_height,
        params.aspect_ratio,
    );
    let lines = clean_subtitle_lines(params.sub_text, params.sub_ass);
    if lines.is_empty() {
        return (pic_rect, None);
    }

    let sub_bounds = if params.config.subtitle_render_to_video {
        pic_rect
    } else {
        params.video_rect
    };
    if sub_bounds.width() < 20.0 || sub_bounds.height() < 20.0 {
        return (pic_rect, None);
    }

    let cfg = params.config;
    let ass_override_mode = cfg.subtitle_ass_override.trim();
    let allow_ass_pos = !params.sub_ass.is_empty()
        && !ass_override_mode.eq_ignore_ascii_case("force")
        && !ass_override_mode.eq_ignore_ascii_case("strip");

    let ass_meta = if allow_ass_pos {
        parse_ass_overrides(params.sub_ass)
    } else {
        AssOverrideMeta { pos: None, an: None }
    };

    // Estimate rendered subtitle font size in logical points
    let raw_font = if !params.sub_ass.is_empty()
        && !ass_override_mode.eq_ignore_ascii_case("force")
        && !ass_override_mode.eq_ignore_ascii_case("strip")
    {
        // ASS tracks commonly size dialogue around ~5% of canvas height when overrides keep ASS size
        (sub_bounds.height() * 0.046).clamp(18.0, 56.0)
    } else {
        (cfg.subtitle_font_size * (sub_bounds.height() / 720.0)).clamp(15.0, 60.0)
    };

    let effective_margin_y = if cfg.subtitle_margin_y < 50 || cfg.subtitle_margin_y >= 150 {
        65.0
    } else {
        cfg.subtitle_margin_y as f32
    };
    let margin_x_px = (cfg.subtitle_margin_x.max(0) as f32) * (sub_bounds.height() / 720.0);
    let margin_y_px = effective_margin_y * (sub_bounds.height() / 720.0);
    let max_text_w = (sub_bounds.width() - margin_x_px * 2.0).max(140.0);

    let (text_w, text_h) = measure_subtitle_block(ctx, &lines, raw_font, max_text_w);

    let (align_x, align_y) = match ass_meta.an {
        Some(1) => ("left", "bottom"),
        Some(2) => ("center", "bottom"),
        Some(3) => ("right", "bottom"),
        Some(4) => ("left", "center"),
        Some(5) => ("center", "center"),
        Some(6) => ("right", "center"),
        Some(7) => ("left", "top"),
        Some(8) => ("center", "top"),
        Some(9) => ("right", "top"),
        _ => (cfg.subtitle_align_x.as_str(), cfg.subtitle_align_y.as_str()),
    };

    let raw_rect = if let Some((ass_x, ass_y)) = ass_meta.pos {
        let (pr_x, pr_y) = if params.sub_play_res.0 > 1.0 && params.sub_play_res.1 > 1.0 {
            params.sub_play_res
        } else {
            (384.0, 288.0)
        };
        let sx = sub_bounds.min.x + (ass_x / pr_x) * sub_bounds.width();
        let sy = sub_bounds.min.y + (ass_y / pr_y) * sub_bounds.height();
        let x0 = match align_x {
            "left" => sx,
            "right" => sx - text_w,
            _ => sx - text_w * 0.5,
        };
        let y0 = match align_y {
            "top" => sy,
            "center" => sy - text_h * 0.5,
            _ => sy - text_h,
        };
        Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(text_w, text_h))
    } else {
        let effective_pos = if cfg.subtitle_vertical_pos <= 0.0 || cfg.subtitle_vertical_pos > 100.0 {
            100.0
        } else {
            cfg.subtitle_vertical_pos
        };
        let x0 = match align_x {
            "left" => sub_bounds.min.x + margin_x_px,
            "right" => sub_bounds.max.x - margin_x_px - text_w,
            _ => sub_bounds.center().x - text_w * 0.5,
        };
        let y0 = match align_y {
            "top" => sub_bounds.min.y + margin_y_px,
            "center" => sub_bounds.center().y - text_h * 0.5,
            _ => {
                let usable_span = (sub_bounds.height() - margin_y_px * 2.0 - text_h).max(0.0);
                sub_bounds.min.y + margin_y_px + usable_span * (effective_pos / 100.0)
            }
        };
        Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(text_w, text_h))
    };

    // Add comfortable interactive hit padding around the rendered text
    let pad_x = (raw_font * 0.65).clamp(16.0, 34.0);
    let pad_y = (raw_font * 0.45).clamp(12.0, 24.0);
    let mut hit_rect = raw_rect.expand2(Vec2::new(pad_x, pad_y));
    if hit_rect.width() < 120.0 {
        let extra = (120.0 - hit_rect.width()) * 0.5;
        hit_rect = hit_rect.expand2(Vec2::new(extra, 0.0));
    }
    if hit_rect.height() < 42.0 {
        let extra = (42.0 - hit_rect.height()) * 0.5;
        hit_rect = hit_rect.expand2(Vec2::new(0.0, extra));
    }

    let clamped = Rect::from_min_max(
        Pos2::new(
            hit_rect.min.x.clamp(sub_bounds.min.x, (sub_bounds.max.x - 40.0).max(sub_bounds.min.x)),
            hit_rect.min.y.clamp(sub_bounds.min.y, (sub_bounds.max.y - 24.0).max(sub_bounds.min.y)),
        ),
        Pos2::new(
            hit_rect.max.x.clamp((sub_bounds.min.x + 40.0).min(sub_bounds.max.x), sub_bounds.max.x),
            hit_rect.max.y.clamp((sub_bounds.min.y + 24.0).min(sub_bounds.max.y), sub_bounds.max.y),
        ),
    );
    (pic_rect, Some(clamped))
}

fn measure_subtitle_block(
    ctx: Option<&egui::Context>,
    lines: &[String],
    font_px: f32,
    max_width: f32,
) -> (f32, f32) {
    if let Some(egui_ctx) = ctx {
        let joined = lines.join("\n");
        let size = egui_ctx.fonts_mut(|f| {
            let mut job = egui::text::LayoutJob::simple(
                joined,
                FontId::proportional(font_px),
                Color32::WHITE,
                max_width,
            );
            job.halign = egui::Align::Center;
            f.layout_job(job).size()
        });
        return (size.x.clamp(48.0, max_width), size.y.max(font_px * 1.2));
    }

    // Deterministic fallback estimation used in unit tests without an egui Context
    let mut max_w: f32 = 0.0;
    let mut wrapped_lines: usize = 0;
    let avg_char_w = font_px * 0.56;
    for line in lines {
        let est_w = (line.chars().count() as f32) * avg_char_w;
        if est_w > max_width {
            wrapped_lines += ((est_w / max_width).ceil() as usize).max(1);
            max_w = max_w.max(max_width);
        } else {
            wrapped_lines += 1;
            max_w = max_w.max(est_w);
        }
    }
    let total_h = (wrapped_lines.max(1) as f32) * (font_px * 1.25);
    (max_w.max(48.0), total_h)
}

/// URL encoding helper for web search queries
pub fn url_encode(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            b' ' => {
                encoded.push('+');
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleLookupTab {
    OnlineSearch,
    WordLookup,
}

pub struct SubtitleLookupDialog {
    pub is_open: bool,
    pub hud_open: bool,
    pub is_pinned: bool,
    pub active_tab: SubtitleLookupTab,
    pub search_query: String,
    pub language_filter: String,
    pub search_results: Vec<SubtitleSearchResult>,
    pub is_searching: bool,
    pub status_message: String,
    pub pending_download: Option<SubtitleSearchResult>,
    pub current_text: String,
    pub hud_text: String,
    pub hud_sub_zone: Option<Rect>,
    pub hud_pic_rect: Option<Rect>,
    pub selected_word: Option<String>,
    pub target_language: String,
    pub translation_target_code: String,
    pub last_hud_rect: Option<Rect>,
    pub was_playing_before_hud: bool,
    pub should_resume: bool,
    pub inline_translation_state: Arc<Mutex<InlineTranslationState>>,
}

impl Default for SubtitleLookupDialog {
    fn default() -> Self {
        Self {
            is_open: false,
            hud_open: false,
            is_pinned: false,
            active_tab: SubtitleLookupTab::OnlineSearch,
            search_query: String::new(),
            language_filter: "en".to_string(),
            search_results: Vec::new(),
            is_searching: false,
            status_message: String::new(),
            pending_download: None,
            current_text: String::new(),
            hud_text: String::new(),
            hud_sub_zone: None,
            hud_pic_rect: None,
            selected_word: None,
            target_language: "English".to_string(),
            translation_target_code: "en".to_string(),
            last_hud_rect: None,
            was_playing_before_hud: false,
            should_resume: false,
            inline_translation_state: Arc::new(Mutex::new(InlineTranslationState::default())),
        }
    }
}

impl SubtitleLookupDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    /// Set initial query from playing video filename or title
    pub fn set_default_query_if_empty(&mut self, title: &str) {
        if self.search_query.is_empty() {
            let clean = title.replace(".mkv", "").replace(".mp4", "").replace(".avi", "").replace(".webm", "");
            self.search_query = clean.trim().to_string();
        }
    }

    /// Pronounce text aloud via Windows Speech API / macOS 'say' / Linux 'espeak'
    pub fn speak_text(text: &str) {
        let clean = text.trim();
        if clean.is_empty() {
            return;
        }
        #[cfg(windows)]
        {
            let _ = crate::platform::silent_command("powershell")
                .args(&[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "param($text) Add-Type -AssemblyName System.Speech; $synth = New-Object System.Speech.Synthesis.SpeechSynthesizer; $synth.Speak($text)",
                    clean,
                ])
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("say").arg(clean).spawn();
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let _ = Command::new("espeak").arg(clean).spawn();
        }
    }

    /// Silently launch URL in default browser
    pub fn open_url(url: &str) {
        #[cfg(windows)]
        {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            let wide: Vec<u16> = OsStr::new(url).encode_wide().chain(std::iter::once(0)).collect();
            let op_wide: [u16; 5] = [b'o' as u16, b'p' as u16, b'e' as u16, b'n' as u16, 0];
            let res = unsafe {
                windows_sys::Win32::UI::Shell::ShellExecuteW(
                    0 as _,
                    op_wide.as_ptr(),
                    wide.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    1, // SW_SHOWNORMAL
                )
            };
            if (res as isize) <= 32 {
                let _ = crate::platform::silent_command("cmd")
                    .args(&["/c", "start", "", url])
                    .spawn();
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("open").arg(url).spawn();
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let _ = Command::new("xdg-open").arg(url).spawn();
        }
    }

    /// Open Google search directly for any word or sentence (supports all languages)
    pub fn open_google_search(query: &str) {
        let clean = url_encode(query.trim());
        if !clean.is_empty() {
            Self::open_url(&format!("https://www.google.com/search?q={}", clean));
        }
    }

    /// Open Google Translate with auto source language detection (supports all languages)
    pub fn open_google_translate(query: &str) {
        let clean = url_encode(query.trim());
        if !clean.is_empty() {
            Self::open_url(&format!("https://translate.google.com/?sl=auto&tl=en&text={}&op=translate", clean));
        }
    }

    /// Open web search (Google, Google Translate, DuckDuckGo, Bing, Cambridge Dictionary)
    pub fn open_web_search(query: &str, engine: &str) {
        let clean = url_encode(query.trim());
        if clean.is_empty() {
            return;
        }
        let url = match engine {
            "Google Translate" => format!("https://translate.google.com/?sl=auto&tl=en&text={}&op=translate", clean),
            "DuckDuckGo" => format!("https://duckduckgo.com/?q={}", clean),
            "Bing" => format!("https://www.bing.com/search?q={}", clean),
            "Cambridge" => format!("https://dictionary.cambridge.org/search/direct/?datasetsearch=english&q={}", clean),
            _ => format!("https://www.google.com/search?q={}", clean),
        };
        Self::open_url(&url);
    }

    /// Execute subtitle query across OpenSubtitles
    pub fn perform_search(&mut self) {
        let query_text = self.search_query.trim();
        if query_text.is_empty() {
            self.status_message = "Please enter a title or filename to search subtitles".to_string();
            return;
        }

        self.is_searching = true;
        self.status_message = format!("Searching OpenSubtitles for \"{}\"...", query_text);

        let query = SubtitleQuery {
            movie_hash: None,
            file_size: None,
            query_text: Some(query_text.to_string()),
            target_lang: self.language_filter.clone(),
        };

        self.search_results = SubtitleDownloader::search_subtitles(&query);
        self.is_searching = false;
        self.status_message = format!("Found {} subtitle matches for \"{}\"", self.search_results.len(), query_text);
    }

    /// Take pending downloaded subtitle to apply to active player
    pub fn take_pending_download(&mut self) -> Option<SubtitleSearchResult> {
        self.pending_download.take()
    }

    /// Full dialog renderer with interactive search box and results
    pub fn render(&mut self, ctx: &egui::Context, _search_engine: &str) -> Option<Rect> {
        if !self.is_open {
            return None;
        }

        let skin = VortexTheme::current_skin();
        let mut open_flag = self.is_open;
        let mut close_requested = false;
        let mut trigger_search = false;

        let window_rect = crate::ui::native_window::show_native_window(
            ctx,
            "vortex_subtitle_lookup_window",
            "",
            Vec2::new(640.0, 480.0),
            true,
            &mut open_flag,
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);

                // ── Custom Unified Header ─────────────────────────────────────
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                    ui.label(RichText::new("🌐 Online Subtitles").size(13.5).strong().color(skin.accent_primary));
                    ui.label(RichText::new("• Search & Lookup Studio").size(11.5).color(skin.text_muted));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // 1. Close Button (Rightmost)
                        let close_btn = ui.add(
                            egui::Button::new(RichText::new("✕").size(12.0).color(skin.text_secondary))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                        ).on_hover_text("Close Subtitle Search (Esc)");
                        if close_btn.clicked() {
                            close_requested = true;
                        }

                        ui.add_space(4.0);

                        // 2. Pin Button (Immediately adjacent to Close!)
                        let pin_icon = if self.is_pinned { "📌 Unpin" } else { "📍 Pin" };
                        let pin_btn = ui.add(
                            egui::Button::new(
                                RichText::new(pin_icon)
                                    .size(11.0)
                                    .color(if self.is_pinned { skin.accent_bright } else { Color32::from_rgb(175, 180, 195) })
                            )
                            .fill(if self.is_pinned { Color32::from_rgb(32, 40, 56) } else { Color32::from_rgb(22, 24, 30) })
                            .stroke(Stroke::new(1.0, if self.is_pinned { Color32::from_rgb(50, 70, 110) } else { Color32::from_rgb(40, 44, 56) }))
                            .corner_radius(CornerRadius::same(4))
                        ).on_hover_text(if self.is_pinned { "Unpin window" } else { "Pin window on top of playback" });
                        if pin_btn.clicked() {
                            self.is_pinned = !self.is_pinned;
                        }

                        ui.add_space(8.0);

                        // Tab Switchers
                        let is_word_tab = self.active_tab == SubtitleLookupTab::WordLookup;
                        if ui.add(
                            egui::Button::new(
                                RichText::new("📖 Word Lookup & TTS")
                                    .size(11.0)
                                    .color(if is_word_tab { skin.accent_bright } else { skin.text_secondary })
                            )
                            .fill(if is_word_tab { Color32::from_rgb(28, 36, 52) } else { Color32::from_rgb(18, 20, 26) })
                            .stroke(Stroke::new(1.0, if is_word_tab { skin.accent_primary } else { Color32::from_rgb(38, 42, 54) }))
                            .corner_radius(CornerRadius::same(4))
                        ).clicked() {
                            self.active_tab = SubtitleLookupTab::WordLookup;
                        }

                        let is_search_tab = self.active_tab == SubtitleLookupTab::OnlineSearch;
                        if ui.add(
                            egui::Button::new(
                                RichText::new("🔍 Online Search")
                                    .size(11.0)
                                    .color(if is_search_tab { skin.accent_bright } else { skin.text_secondary })
                            )
                            .fill(if is_search_tab { Color32::from_rgb(28, 36, 52) } else { Color32::from_rgb(18, 20, 26) })
                            .stroke(Stroke::new(1.0, if is_search_tab { skin.accent_primary } else { Color32::from_rgb(38, 42, 54) }))
                            .corner_radius(CornerRadius::same(4))
                        ).clicked() {
                            self.active_tab = SubtitleLookupTab::OnlineSearch;
                        }
                    });
                });

                ui.separator();

                match self.active_tab {
                    SubtitleLookupTab::OnlineSearch => {
                        // ── Subtitle Search Box ───────────────────────────────
                        let has_query = !self.search_query.is_empty();
                        let search_frame = egui::Frame::new()
                            .fill(Color32::from_rgb(14, 16, 22))
                            .stroke(Stroke::new(1.0, if has_query { skin.accent_primary } else { Color32::from_rgb(35, 40, 52) }))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(8, 5));

                        search_frame.show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                ui.label(RichText::new("🔍").size(12.5).color(skin.accent_primary));

                                let avail_w = ui.available_width() - 240.0;
                                let text_edit = egui::TextEdit::singleline(&mut self.search_query)
                                    .hint_text("Enter movie/show title or release (e.g. Inception 2010)...")
                                    .font(FontId::proportional(12.0))
                                    .text_color(Color32::WHITE)
                                    .desired_width(avail_w.max(120.0))
                                    .frame(egui::Frame::NONE);
                                let edit_resp = ui.add(text_edit);
                                if edit_resp.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    trigger_search = true;
                                }

                                if has_query {
                                    let clear_btn = egui::Button::new(RichText::new("✕").size(10.0).color(skin.text_muted))
                                        .fill(Color32::from_rgb(26, 30, 40))
                                        .stroke(Stroke::new(1.0, Color32::from_rgb(45, 50, 65)))
                                        .corner_radius(CornerRadius::same(3));
                                    if ui.add_sized(Vec2::new(18.0, 18.0), clear_btn).on_hover_text("Clear query").clicked() {
                                        self.search_query.clear();
                                    }
                                }

                                // Language filter dropdown
                                egui::ComboBox::from_id_salt("online_sub_lang_combo")
                                    .width(80.0)
                                    .selected_text(match self.language_filter.as_str() {
                                        "all" => "🌐 All",
                                        "en" => "🇬🇧 English",
                                        "es" => "🇪🇸 Spanish",
                                        "fr" => "🇫🇷 French",
                                        "de" => "🇩🇪 German",
                                        "ja" => "🇯🇵 Japanese",
                                        "zh" => "🇨🇳 Chinese",
                                        "ko" => "🇰🇷 Korean",
                                        "it" => "🇮🇹 Italian",
                                        _ => "English",
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut self.language_filter, "all".to_string(), "🌐 All Languages");
                                        ui.selectable_value(&mut self.language_filter, "en".to_string(), "🇬🇧 English (en)");
                                        ui.selectable_value(&mut self.language_filter, "es".to_string(), "🇪🇸 Spanish (es)");
                                        ui.selectable_value(&mut self.language_filter, "fr".to_string(), "🇫🇷 French (fr)");
                                        ui.selectable_value(&mut self.language_filter, "de".to_string(), "🇩🇪 German (de)");
                                        ui.selectable_value(&mut self.language_filter, "ja".to_string(), "🇯🇵 Japanese (ja)");
                                        ui.selectable_value(&mut self.language_filter, "zh".to_string(), "🇨🇳 Chinese (zh)");
                                        ui.selectable_value(&mut self.language_filter, "ko".to_string(), "🇰🇷 Korean (ko)");
                                        ui.selectable_value(&mut self.language_filter, "it".to_string(), "🇮🇹 Italian (it)");
                                    });

                                // Search button
                                let search_btn = egui::Button::new(
                                    RichText::new("🔍 Search")
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::WHITE)
                                )
                                .fill(Color32::from_rgb(32, 55, 90))
                                .stroke(Stroke::new(1.0, skin.accent_primary))
                                .corner_radius(CornerRadius::same(4));
                                if ui.add_sized(Vec2::new(76.0, 24.0), search_btn).clicked() {
                                    trigger_search = true;
                                }
                            });
                        });

                        if !self.status_message.is_empty() {
                            ui.label(RichText::new(&self.status_message).size(11.0).color(skin.text_muted));
                        }

                        ui.add_space(2.0);

                        // ── Results List ──────────────────────────────────────
                        egui::ScrollArea::vertical()
                            .id_salt("online_sub_results_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);

                                if self.search_results.is_empty() {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(40.0);
                                        ui.label(RichText::new("🔍 Search OpenSubtitles Database").size(13.5).strong().color(skin.text_primary));
                                        ui.label(RichText::new("Enter title or keywords above and click 'Search' to download synchronized subtitles.").size(11.5).color(skin.text_muted));
                                    });
                                } else {
                                    for res in &self.search_results {
                                        let card_frame = egui::Frame::new()
                                            .fill(Color32::from_rgb(16, 19, 26))
                                            .stroke(Stroke::new(1.0, Color32::from_rgb(30, 36, 48)))
                                            .corner_radius(CornerRadius::same(5))
                                            .inner_margin(Margin::symmetric(10, 8));

                                        card_frame.show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                                        // Format pill
                                                        let fmt_upper = res.format.to_uppercase();
                                                        let pill_frame = egui::Frame::new()
                                                            .fill(Color32::from_rgb(24, 34, 52))
                                                            .stroke(Stroke::new(1.0, Color32::from_rgb(45, 75, 120)))
                                                            .corner_radius(CornerRadius::same(3))
                                                            .inner_margin(Margin::symmetric(5, 1));
                                                        pill_frame.show(ui, |ui| {
                                                            ui.label(RichText::new(fmt_upper).size(10.0).strong().color(Color32::from_rgb(120, 180, 255)));
                                                        });

                                                        // Language tag
                                                        ui.label(RichText::new(format!("[{}]", res.language.to_uppercase())).size(10.5).color(skin.accent_primary).strong());

                                                        // Rating badge
                                                        ui.label(RichText::new(format!("{:.1} ★", res.rating)).size(10.5).color(Color32::from_rgb(255, 205, 70)));
                                                    });

                                                    ui.add_space(2.0);
                                                    ui.label(RichText::new(&res.release_name).size(12.0).strong().color(Color32::WHITE));
                                                });

                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    let dl_btn = egui::Button::new(
                                                        RichText::new("⬇ Download & Apply")
                                                            .size(11.0)
                                                            .strong()
                                                            .color(Color32::WHITE)
                                                    )
                                                    .fill(Color32::from_rgb(28, 60, 42))
                                                    .stroke(Stroke::new(1.0, Color32::from_rgb(45, 130, 80)))
                                                    .corner_radius(CornerRadius::same(4));

                                                    if ui.add(dl_btn).on_hover_text("Download subtitle and immediately load into video").clicked() {
                                                        self.pending_download = Some(res.clone());
                                                    }
                                                });
                                            });
                                        });
                                    }
                                }
                            });
                    }
                    SubtitleLookupTab::WordLookup => {
                        // ── Subtitle Dialogue & Word Lookup ───────────────────
                        ui.label(RichText::new("Active Subtitle Dialogue:").size(12.0).strong().color(skin.text_primary));
                        let raw_clean = SubtitleDownloader::strip_subtitle_tags(&self.current_text)
                            .replace(r"\N", " ")
                            .replace(r"\n", " ")
                            .replace('\n', " ")
                            .trim()
                            .to_string();

                        let sub_display = if raw_clean.is_empty() {
                            "(No active subtitle dialogue currently visible on video)".to_string()
                        } else {
                            raw_clean.clone()
                        };

                        let text_box_frame = egui::Frame::new()
                            .fill(Color32::from_rgb(14, 16, 22))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(35, 40, 52)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(Margin::symmetric(10, 8));

                        text_box_frame.show(ui, |ui| {
                            ui.label(RichText::new(&sub_display).size(13.5).color(if raw_clean.is_empty() { skin.text_muted } else { Color32::WHITE }));
                        });

                        ui.add_space(4.0);

                        // Actions row
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

                            if ui.add(
                                egui::Button::new(RichText::new("🔍 Search Google").size(11.0).color(Color32::from_rgb(120, 200, 255)))
                                    .fill(Color32::from_rgb(20, 36, 58))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(45, 80, 130)))
                                    .corner_radius(CornerRadius::same(4))
                            ).clicked() && !raw_clean.is_empty() {
                                Self::open_google_search(&raw_clean);
                            }

                            if ui.add(
                                egui::Button::new(RichText::new("🌐 Google Translate").size(11.0).color(Color32::from_rgb(120, 230, 180)))
                                    .fill(Color32::from_rgb(18, 42, 34))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(38, 95, 70)))
                                    .corner_radius(CornerRadius::same(4))
                            ).clicked() && !raw_clean.is_empty() {
                                Self::open_google_translate(&raw_clean);
                            }

                            if ui.add(
                                egui::Button::new(RichText::new("🔊 Listen (TTS)").size(11.0).color(Color32::from_rgb(240, 225, 120)))
                                    .fill(Color32::from_rgb(38, 34, 20))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(80, 75, 45)))
                                    .corner_radius(CornerRadius::same(4))
                            ).clicked() && !raw_clean.is_empty() {
                                Self::speak_text(&raw_clean);
                            }

                            if ui.add(
                                egui::Button::new(RichText::new("📋 Copy Text").size(11.0).color(skin.text_primary))
                                    .fill(Color32::from_rgb(24, 26, 34))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(45, 50, 65)))
                                    .corner_radius(CornerRadius::same(4))
                            ).clicked() && !raw_clean.is_empty() {
                                ui.ctx().copy_text(raw_clean.clone());
                            }
                        });

                        ui.add_space(8.0);

                        // Word chips
                        if !raw_clean.is_empty() {
                            ui.label(RichText::new("Click any word below to search or translate:").size(11.0).color(skin.text_muted));
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                for word in raw_clean.split_whitespace() {
                                    let clean_word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
                                    if clean_word.is_empty() {
                                        continue;
                                    }
                                    let word_btn = egui::Button::new(
                                        RichText::new(word).size(12.5).strong().color(Color32::WHITE)
                                    )
                                    .fill(Color32::from_rgb(22, 32, 48))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(45, 75, 115)))
                                    .corner_radius(CornerRadius::same(4));

                                    let resp = ui.add(word_btn)
                                        .on_hover_text(format!("🔍 Left-click: Google Search \"{}\"\n🌐 Middle-click: Google Translate\n📋 Right-click: Copy", clean_word));

                                    if resp.clicked() {
                                        Self::open_google_search(clean_word);
                                    }
                                    if resp.middle_clicked() {
                                        Self::open_google_translate(clean_word);
                                    }
                                    if resp.secondary_clicked() {
                                        ui.ctx().copy_text(clean_word.to_string());
                                    }
                                }
                            });
                        }
                    }
                }
            },
        );

        if trigger_search {
            self.perform_search();
        }

        if close_requested {
            self.is_open = false;
        } else {
            self.is_open = open_flag;
        }

        window_rect
    }

    /// Open Google Translate with a specific target language code (`"en"`, `"hi"`, `"ja"`, etc.)
    pub fn open_google_translate_with_lang(query: &str, target_lang: &str) {
        let encoded = url_encode(query);
        let tl = url_encode(target_lang);
        let url = format!("https://translate.google.com/?sl=auto&tl={}&text={}&op=translate", tl, encoded);
        Self::open_url(&url);
    }

    /// Open the lightweight click-on-subtitle lookup HUD anchored to `sub_zone`
    pub fn open_hud_for_sub(
        &mut self,
        ctx: &egui::Context,
        text: &str,
        pic_rect: Rect,
        sub_zone: Rect,
        was_playing: bool,
    ) {
        let clean_lines = clean_subtitle_lines(text, "");
        let sentence = clean_lines.join(" ");
        if sentence.is_empty() {
            return;
        }
        self.hud_open = true;
        self.hud_text = text.to_string();
        self.current_text = text.to_string();
        self.hud_pic_rect = Some(pic_rect);
        self.hud_sub_zone = Some(sub_zone);
        self.selected_word = None;
        if was_playing {
            self.was_playing_before_hud = true;
        }
        self.should_resume = false;
        self.request_inline_translation(ctx, &sentence);
    }

    /// Close the lightweight HUD and mark playback to resume if clicking the sub paused it.
    pub fn close_hud(&mut self) {
        self.hud_open = false;
        self.selected_word = None;
        self.last_hud_rect = None;
        if self.was_playing_before_hud {
            self.should_resume = true;
            self.was_playing_before_hud = false;
        }
    }

    pub fn take_should_resume(&mut self) -> bool {
        if self.should_resume {
            self.should_resume = false;
            true
        } else {
            false
        }
    }

    /// Spawn a background inline translation lookup for the active sentence or word.
    pub fn request_inline_translation(&self, ctx: &egui::Context, query: &str) {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return;
        }
        let target = self.translation_target_code.clone();
        let key = (trimmed.to_string(), target.clone());

        if let Ok(mut st) = self.inline_translation_state.lock() {
            if st.active_key.as_ref() == Some(&key) && (st.is_loading || st.translated_text.is_some()) {
                return;
            }
            st.active_key = Some(key.clone());
            st.is_loading = true;
            st.translated_text = None;
            st.detected_source_lang = None;
            st.error = None;
        }

        let state_arc = Arc::clone(&self.inline_translation_state);
        let egui_ctx = ctx.clone();
        let url = format!(
            "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={}&dt=t&q={}",
            url_encode(&target),
            url_encode(trimmed),
        );

        std::thread::spawn(move || {
            let result = fetch_google_translate_inline(&url);
            if let Ok(mut st) = state_arc.lock() {
                if st.active_key.as_ref() == Some(&key) {
                    st.is_loading = false;
                    match result {
                        Ok((translated, detected)) => {
                            st.translated_text = Some(translated);
                            st.detected_source_lang = detected;
                            st.error = None;
                        }
                        Err(err) => {
                            st.error = Some(err);
                        }
                    }
                }
            }
            egui_ctx.request_repaint();
        });
    }

    /// Render lightweight floating interactive lookup & translate HUD directly above the clicked subtitle
    pub fn render_lightweight_hud(
        &mut self,
        ctx: &egui::Context,
        search_engine: &str,
        osd_msg: &mut Option<String>,
    ) -> Option<Rect> {
        if !self.hud_open {
            self.last_hud_rect = None;
            return None;
        }

        let active_raw = if !self.hud_text.trim().is_empty() {
            self.hud_text.clone()
        } else {
            self.current_text.clone()
        };
        let raw_clean = clean_subtitle_lines(&active_raw, "").join(" ");
        if raw_clean.is_empty() {
            self.hud_open = false;
            self.last_hud_rect = None;
            return None;
        }

        let pic_rect = self.hud_pic_rect.unwrap_or_else(|| ctx.viewport_rect());
        let sub_zone = self.hud_sub_zone.unwrap_or_else(|| {
            Rect::from_center_size(
                Pos2::new(pic_rect.center().x, pic_rect.max.y - 60.0),
                Vec2::new(320.0, 44.0),
            )
        });

        let hud_max_w = (pic_rect.width() - 24.0).clamp(320.0, 720.0);
        let half_clamp = (hud_max_w * 0.5).min(pic_rect.width() * 0.48);
        let min_x = (pic_rect.min.x + half_clamp).min(pic_rect.center().x);
        let max_x = (pic_rect.max.x - half_clamp).max(pic_rect.center().x);

        // Place HUD directly above subtitle; if subtitle is near the very top (\an8), flip cleanly below it
        let space_above = sub_zone.min.y - pic_rect.min.y;
        let (hud_pos, pivot) = if space_above >= 170.0 {
            (
                Pos2::new(
                    sub_zone.center().x.clamp(min_x, max_x),
                    (sub_zone.min.y - 8.0).clamp(pic_rect.min.y + 40.0, pic_rect.max.y - 40.0),
                ),
                Align2::CENTER_BOTTOM,
            )
        } else {
            (
                Pos2::new(
                    sub_zone.center().x.clamp(min_x, max_x),
                    (sub_zone.max.y + 8.0).min(pic_rect.max.y - 60.0),
                ),
                Align2::CENTER_TOP,
            )
        };

        let skin = VortexTheme::current_skin();
        let mut should_close = false;
        let mut next_translation_query: Option<String> = None;

        // Live translation snapshot
        let active_query = self.selected_word.as_deref().unwrap_or(&raw_clean).to_string();
        let (tr_is_loading, tr_text, tr_src_lang, tr_err, needs_fetch) =
            if let Ok(st) = self.inline_translation_state.lock() {
                let matches_key = st.active_key.as_ref().map_or(false, |(q, l)| {
                    q == &active_query && l == &self.translation_target_code
                });
                if matches_key {
                    (
                        st.is_loading,
                        st.translated_text.clone(),
                        st.detected_source_lang.clone(),
                        st.error.clone(),
                        false,
                    )
                } else {
                    (false, None, None, None, true)
                }
            } else {
                (false, None, None, None, false)
            };

        if needs_fetch {
            next_translation_query = Some(active_query.clone());
        }

        let live_cue_clean = clean_subtitle_lines(&self.current_text, "").join(" ");
        let can_sync_live = !live_cue_clean.is_empty() && live_cue_clean != raw_clean;

        let area_resp = egui::Area::new(egui::Id::new("vortex_subtitle_lightweight_hover_hud"))
            .fixed_pos(hud_pos)
            .pivot(pivot)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(12, 16, 24, 242))
                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(85, 145, 225, 130)))
                    .corner_radius(CornerRadius::same(8))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 1,
                        color: Color32::from_black_alpha(190),
                    })
                    .inner_margin(Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_max_width(hud_max_w);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

                            // ── Row 1: Header + Target Language + Controls ──
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                ui.label(RichText::new("💬 Subtitle Lookup & Translate").size(11.5).strong().color(skin.accent_primary));

                                if self.was_playing_before_hud {
                                    ui.label(RichText::new("• ⏸ Auto-Paused").size(10.5).color(Color32::from_rgb(155, 185, 220)));
                                }

                                if can_sync_live {
                                    let sync_btn = egui::Button::new(
                                        RichText::new("↻ Sync Live").size(10.0).color(Color32::from_rgb(255, 210, 110))
                                    )
                                    .fill(Color32::from_rgb(42, 34, 18))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(110, 85, 40)))
                                    .corner_radius(CornerRadius::same(4));
                                    if ui.add(sync_btn).on_hover_text("Update to currently active subtitle line").clicked() {
                                        self.hud_text = self.current_text.clone();
                                        self.selected_word = None;
                                        next_translation_query = Some(live_cue_clean.clone());
                                    }
                                }

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let close_btn = egui::Button::new(
                                        RichText::new("✕").size(11.5).color(skin.text_secondary)
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE);
                                    if ui.add(close_btn).on_hover_text("Close & Resume Playback (Esc)").clicked() {
                                        should_close = true;
                                    }

                                    let studio_btn = egui::Button::new(
                                        RichText::new("📖 Studio").size(10.0).color(skin.text_secondary)
                                    )
                                    .fill(Color32::from_rgb(22, 26, 36))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(48, 55, 72)))
                                    .corner_radius(CornerRadius::same(4));
                                    if ui.add(studio_btn).on_hover_text("Open Full Word Lookup & Online Subtitle Studio").clicked() {
                                        self.is_open = true;
                                        self.active_tab = SubtitleLookupTab::WordLookup;
                                    }

                                    let cur_lang_label = TRANSLATE_TARGETS
                                        .iter()
                                        .find(|(c, _)| *c == self.translation_target_code)
                                        .map(|(_, l)| *l)
                                        .unwrap_or(&self.translation_target_code);
                                    egui::ComboBox::from_id_salt("vortex_hud_target_lang")
                                        .selected_text(RichText::new(format!("🌐 {}", cur_lang_label)).size(10.5).color(Color32::from_rgb(135, 225, 185)))
                                        .width(120.0)
                                        .show_ui(ui, |ui| {
                                            for (code, label) in TRANSLATE_TARGETS {
                                                if ui.selectable_value(&mut self.translation_target_code, (*code).to_string(), *label).changed() {
                                                    next_translation_query = Some(active_query.clone());
                                                }
                                            }
                                        });
                                });
                            });

                            // ── Row 2: Whole Sentence Strip & Whole Sentence Actions ──
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(18, 24, 36, 220))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(38, 52, 74)))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
                                        ui.label(RichText::new(&raw_clean).size(13.0).color(Color32::WHITE));

                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);

                                            let search_btn = egui::Button::new(
                                                RichText::new(format!("🔍 Search Sentence ({})", search_engine))
                                                    .size(10.5)
                                                    .color(Color32::from_rgb(120, 205, 255))
                                            )
                                            .fill(Color32::from_rgb(20, 38, 62))
                                            .stroke(Stroke::new(1.0, Color32::from_rgb(45, 85, 140)))
                                            .corner_radius(CornerRadius::same(4));
                                            if ui.add(search_btn).on_hover_text("Search whole sentence in browser").clicked() {
                                                Self::open_web_search(&raw_clean, search_engine);
                                                *osd_msg = Some(format!("🔍 {}: \"{}\"", search_engine, raw_clean));
                                            }

                                            let trans_btn = egui::Button::new(
                                                RichText::new("🌐 Translate Sentence")
                                                    .size(10.5)
                                                    .color(Color32::from_rgb(120, 225, 175))
                                            )
                                            .fill(Color32::from_rgb(18, 42, 34))
                                            .stroke(Stroke::new(1.0, Color32::from_rgb(38, 95, 70)))
                                            .corner_radius(CornerRadius::same(4));
                                            if ui.add(trans_btn).on_hover_text("Open Google Translate for whole sentence").clicked() {
                                                Self::open_google_translate_with_lang(&raw_clean, &self.translation_target_code);
                                                *osd_msg = Some("🌐 Opened Google Translate (Sentence)".to_string());
                                            }

                                            let speak_btn = egui::Button::new(
                                                RichText::new("🔊 Speak").size(10.5).color(Color32::from_rgb(230, 215, 120))
                                            )
                                            .fill(Color32::from_rgb(36, 34, 22))
                                            .stroke(Stroke::new(1.0, Color32::from_rgb(78, 72, 42)))
                                            .corner_radius(CornerRadius::same(4));
                                            if ui.add(speak_btn).on_hover_text("Speak whole sentence via TTS").clicked() {
                                                Self::speak_text(&raw_clean);
                                            }

                                            let copy_btn = egui::Button::new(
                                                RichText::new("📋 Copy").size(10.5).color(Color32::from_rgb(205, 210, 224))
                                            )
                                            .fill(Color32::from_rgb(28, 32, 42))
                                            .stroke(Stroke::new(1.0, Color32::from_rgb(56, 62, 78)))
                                            .corner_radius(CornerRadius::same(4));
                                            if ui.add(copy_btn).on_hover_text("Copy whole sentence to clipboard").clicked() {
                                                ui.ctx().copy_text(raw_clean.clone());
                                                *osd_msg = Some("📋 Copied subtitle sentence".to_string());
                                            }
                                        });
                                    });
                                });

                            // ── Row 3: Individual Clickable Word Chips ──
                            let words = tokenize_subtitle_words(&raw_clean);
                            if !words.is_empty() {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Words (click any word to translate / search):")
                                            .size(10.5)
                                            .color(skin.text_muted),
                                    );
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                    for tok in &words {
                                        let is_sel = self.selected_word.as_deref() == Some(tok.clean.as_str());
                                        let word_btn = egui::Button::new(
                                            RichText::new(&tok.display)
                                                .size(12.5)
                                                .strong()
                                                .color(if is_sel { Color32::from_rgb(255, 255, 255) } else { Color32::from_rgb(228, 236, 248) }),
                                        )
                                        .fill(if is_sel {
                                            Color32::from_rgb(40, 88, 165)
                                        } else {
                                            Color32::from_rgb(24, 34, 52)
                                        })
                                        .stroke(Stroke::new(
                                            if is_sel { 1.4 } else { 1.0 },
                                            if is_sel {
                                                Color32::from_rgb(120, 195, 255)
                                            } else {
                                                Color32::from_rgb(50, 80, 125)
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(5));

                                        let resp = ui.add(word_btn).on_hover_text(format!(
                                            "Click: Select & translate \"{}\"\nDouble-click: Search \"{}\"\nMiddle-click: Google Translate • Right-click: Copy",
                                            tok.clean, tok.clean
                                        ));

                                        if resp.double_clicked() {
                                            self.selected_word = Some(tok.clean.clone());
                                            Self::open_web_search(&tok.clean, search_engine);
                                            *osd_msg = Some(format!("🔍 {}: \"{}\"", search_engine, tok.clean));
                                        } else if resp.clicked() {
                                            if is_sel {
                                                self.selected_word = None;
                                                next_translation_query = Some(raw_clean.clone());
                                            } else {
                                                self.selected_word = Some(tok.clean.clone());
                                                next_translation_query = Some(tok.clean.clone());
                                            }
                                        }
                                        if resp.middle_clicked() {
                                            self.selected_word = Some(tok.clean.clone());
                                            Self::open_google_translate_with_lang(&tok.clean, &self.translation_target_code);
                                            *osd_msg = Some(format!("🌐 Translate: \"{}\"", tok.clean));
                                        }
                                        if resp.secondary_clicked() {
                                            ui.ctx().copy_text(tok.clean.clone());
                                            *osd_msg = Some(format!("📋 Copied: \"{}\"", tok.clean));
                                        }
                                    }
                                });
                            }

                            // ── Row 4: Live Inline Translation & Selected-Word Action Bar ──
                            let focus_word = self.selected_word.clone();
                            let panel_title = if let Some(ref w) = focus_word {
                                format!("Word: \"{}\"", w)
                            } else {
                                "Sentence Translation".to_string()
                            };

                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(16, 30, 34, 215))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(38, 90, 78)))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&panel_title)
                                                    .size(11.0)
                                                    .strong()
                                                    .color(Color32::from_rgb(130, 225, 185)),
                                            );
                                            if let Some(ref src) = tr_src_lang {
                                                ui.label(
                                                    RichText::new(format!("({} → {})", src, self.translation_target_code))
                                                        .size(10.0)
                                                        .color(skin.text_muted),
                                                );
                                            }
                                            if focus_word.is_some() {
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    let clr = egui::Button::new(
                                                        RichText::new("↩ Sentence").size(10.0).color(skin.text_secondary)
                                                    )
                                                    .fill(Color32::from_rgb(24, 34, 42))
                                                    .stroke(Stroke::new(1.0, Color32::from_rgb(48, 68, 82)))
                                                    .corner_radius(CornerRadius::same(4));
                                                    if ui.add(clr).clicked() {
                                                        self.selected_word = None;
                                                        next_translation_query = Some(raw_clean.clone());
                                                    }
                                                });
                                            }
                                        });

                                        if tr_is_loading {
                                            ui.label(RichText::new("⏳ Translating...").size(11.5).italics().color(skin.text_muted));
                                        } else if let Some(ref translated) = tr_text {
                                            ui.label(RichText::new(translated).size(12.5).color(Color32::from_rgb(215, 250, 232)));
                                        } else if let Some(ref err) = tr_err {
                                            ui.label(RichText::new(format!("Inline translate unavailable ({}). Use 🌐 browser button below.", err)).size(10.5).color(skin.text_muted));
                                        }

                                        if let Some(ref w) = focus_word {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);

                                                let ws_btn = egui::Button::new(
                                                    RichText::new(format!("🔍 Search \"{}\"", w))
                                                        .size(10.5)
                                                        .color(Color32::from_rgb(120, 205, 255))
                                                )
                                                .fill(Color32::from_rgb(20, 38, 62))
                                                .stroke(Stroke::new(1.0, Color32::from_rgb(45, 85, 140)))
                                                .corner_radius(CornerRadius::same(4));
                                                if ui.add(ws_btn).clicked() {
                                                    Self::open_web_search(w, search_engine);
                                                    *osd_msg = Some(format!("🔍 {}: \"{}\"", search_engine, w));
                                                }

                                                let wt_btn = egui::Button::new(
                                                    RichText::new(format!("🌐 Translate \"{}\"", w))
                                                        .size(10.5)
                                                        .color(Color32::from_rgb(120, 225, 175))
                                                )
                                                .fill(Color32::from_rgb(18, 42, 34))
                                                .stroke(Stroke::new(1.0, Color32::from_rgb(38, 95, 70)))
                                                .corner_radius(CornerRadius::same(4));
                                                if ui.add(wt_btn).clicked() {
                                                    Self::open_google_translate_with_lang(w, &self.translation_target_code);
                                                    *osd_msg = Some(format!("🌐 Translate: \"{}\"", w));
                                                }

                                                let wsp_btn = egui::Button::new(
                                                    RichText::new("🔊 Speak").size(10.5).color(Color32::from_rgb(230, 215, 120))
                                                )
                                                .fill(Color32::from_rgb(36, 34, 22))
                                                .stroke(Stroke::new(1.0, Color32::from_rgb(78, 72, 42)))
                                                .corner_radius(CornerRadius::same(4));
                                                if ui.add(wsp_btn).clicked() {
                                                    Self::speak_text(w);
                                                }

                                                let wcp_btn = egui::Button::new(
                                                    RichText::new("📋 Copy").size(10.5).color(Color32::from_rgb(205, 210, 224))
                                                )
                                                .fill(Color32::from_rgb(28, 32, 42))
                                                .stroke(Stroke::new(1.0, Color32::from_rgb(56, 62, 78)))
                                                .corner_radius(CornerRadius::same(4));
                                                if ui.add(wcp_btn).clicked() {
                                                    ui.ctx().copy_text(w.clone());
                                                    *osd_msg = Some(format!("📋 Copied: \"{}\"", w));
                                                }
                                            });
                                        }
                                    });
                                });
                        });
                    });
            });

        if let Some(q) = next_translation_query {
            self.request_inline_translation(ctx, &q);
        }

        if should_close {
            self.close_hud();
            return None;
        }

        let hud_rect = area_resp.response.rect;
        self.last_hud_rect = Some(hud_rect);
        Some(hud_rect)
    }
}

fn fetch_google_translate_inline(url: &str) -> Result<(String, Option<String>), String> {
    let mut cmd = Command::new("powershell");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let script = concat!(
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; ",
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; ",
        "$req = [System.Net.HttpWebRequest]::Create($env:VP_TR_URL); ",
        "$req.Timeout = 5000; ",
        "$req.UserAgent = 'Mozilla/5.0'; ",
        "$resp = $req.GetResponse(); ",
        "$sr = New-Object System.IO.StreamReader($resp.GetResponseStream(), [System.Text.Encoding]::UTF8); ",
        "Write-Output $sr.ReadToEnd(); ",
        "$sr.Close(); $resp.Close()"
    );
    let output = cmd
        .args(["-NoProfile", "-Command", script])
        .env("VP_TR_URL", url)
        .output()
        .map_err(|e| format!("spawn error: {}", e))?;

    if !output.status.success() {
        return Err("request failed".to_string());
    }
    let body = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value =
        serde_json::from_str(body.trim()).map_err(|_| "invalid response".to_string())?;
    let mut combined = String::new();
    if let Some(sentences) = parsed.get(0).and_then(|v| v.as_array()) {
        for seg in sentences {
            if let Some(piece) = seg.get(0).and_then(|s| s.as_str()) {
                combined.push_str(piece);
            }
        }
    }
    if combined.trim().is_empty() {
        return Err("empty translation".to_string());
    }
    let detected = parsed.get(2).and_then(|v| v.as_str()).map(|s| s.to_string());
    Ok((combined.trim().to_string(), detected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_picture_rect_handles_letterbox_pillarbox_and_fill() {
        let vr = Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 900.0));
        // Exact 16:9 fit
        let p_16_9 = compute_picture_rect(vr, 1920, 1080, "auto");
        assert!((p_16_9.width() - 1600.0).abs() < 1.0);
        assert!((p_16_9.height() - 900.0).abs() < 1.0);

        // 4:3 pillarboxed inside 16:9 canvas
        let p_4_3 = compute_picture_rect(vr, 1440, 1080, "auto");
        assert!((p_4_3.width() - 1200.0).abs() < 1.0);
        assert!((p_4_3.min.x - 200.0).abs() < 1.0);

        // 2.35:1 cinemascope letterboxed inside 16:9 canvas
        let p_scope = compute_picture_rect(vr, 1920, 1080, "2.35:1");
        assert!((p_scope.width() - 1600.0).abs() < 1.0);
        assert!(p_scope.height() < 700.0);
        assert!(p_scope.min.y > 90.0);

        // Fill ignores aspect ratio letterboxing
        let p_fill = compute_picture_rect(vr, 1440, 1080, "fill");
        assert_eq!(p_fill, vr);
    }

    #[test]
    fn parse_ass_overrides_extracts_pos_move_and_an() {
        let meta = parse_ass_overrides(r"{\an8\pos(960,120)}Top Sign");
        assert_eq!(meta.pos, Some((960.0, 120.0)));
        assert_eq!(meta.an, Some(8));

        let mv = parse_ass_overrides(r"{\move(100,200,300,400)\a6}Moved");
        assert_eq!(mv.pos, Some((100.0, 200.0)));
        assert_eq!(mv.an, Some(8)); // SSA \a6 -> ASS \an8
    }

    #[test]
    fn clean_and_tokenize_subtitle_strips_tags_drawings_and_splits_words() {
        let lines = clean_subtitle_lines(
            r#"{\i1}So it's for "closure," huh?{\i0}\NSecond line!"#,
            "",
        );
        assert_eq!(lines, vec![r#"So it's for "closure," huh?"#, "Second line!"]);

        let drawing_only = clean_subtitle_lines("", r"{\p1}m 0 0 l 100 0 100 100{\p0}");
        assert!(drawing_only.is_empty());

        let tokens = tokenize_subtitle_words(r#"So it's for "closure," huh?"#);
        let cleans: Vec<&str> = tokens.iter().map(|t| t.clean.as_str()).collect();
        assert_eq!(cleans, vec!["So", "it's", "for", "closure", "huh"]);
    }

    #[test]
    fn locate_subtitle_rect_tracks_bottom_top_and_ass_pos() {
        let mut cfg = crate::config::AppConfig::default();
        cfg.subtitle_render_to_video = true;
        cfg.subtitle_vertical_pos = 100.0;
        cfg.subtitle_align_y = "bottom".to_string();

        let vr = Rect::from_min_size(Pos2::new(0.0, 32.0), Vec2::new(1280.0, 720.0));

        // 1. Standard bottom-center subtitle
        let (_pic, bottom_opt) = locate_subtitle_rect(
            None,
            &SubtitleLocateParams {
                video_rect: vr,
                video_width: 1920,
                video_height: 1080,
                aspect_ratio: "auto",
                sub_text: "So it's for closure, huh?",
                sub_ass: "",
                sub_play_res: (1920.0, 1080.0),
                config: &cfg,
            },
        );
        let bottom = bottom_opt.expect("bottom subtitle rect should exist");
        assert!(bottom.center().x > 500.0 && bottom.center().x < 780.0);
        assert!(bottom.center().y > 550.0, "expected bottom half, got {}", bottom.center().y);

        // 2. Top-aligned ASS {\an8} subtitle
        let (_pic, top_opt) = locate_subtitle_rect(
            None,
            &SubtitleLocateParams {
                video_rect: vr,
                video_width: 1920,
                video_height: 1080,
                aspect_ratio: "auto",
                sub_text: "Chapter Title",
                sub_ass: r"{\an8}Chapter Title",
                sub_play_res: (1920.0, 1080.0),
                config: &cfg,
            },
        );
        let top = top_opt.expect("top subtitle rect should exist");
        assert!(top.center().y < 220.0, "expected top area for \\an8, got {}", top.center().y);

        // 3. Explicit ASS {\pos(320,270)} in 1920x1080 PlayRes
        let (_pic, pos_opt) = locate_subtitle_rect(
            None,
            &SubtitleLocateParams {
                video_rect: vr,
                video_width: 1920,
                video_height: 1080,
                aspect_ratio: "auto",
                sub_text: "Signpost",
                sub_ass: r"{\an5\pos(480,270)}Signpost",
                sub_play_res: (1920.0, 1080.0),
                config: &cfg,
            },
        );
        let pos_r = pos_opt.expect("positioned subtitle rect should exist");
        assert!((pos_r.center().x - 320.0).abs() < 25.0);
        assert!((pos_r.center().y - (32.0 + 180.0)).abs() < 25.0);
    }
}
