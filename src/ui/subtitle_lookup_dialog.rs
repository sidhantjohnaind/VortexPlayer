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

#[derive(Debug, Clone, PartialEq)]
pub struct WordDefinitionEntry {
    pub pos: String,
    pub meaning: String,
    pub example: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct InlineTranslationState {
    pub active_key: Option<(String, String)>,
    pub is_loading: bool,
    pub translated_text: Option<String>,
    pub detected_source_lang: Option<String>,
    pub phonetic: Option<String>,
    pub definitions: Vec<WordDefinitionEntry>,
    pub bilingual_terms: Vec<(String, Vec<String>)>,
    pub synonyms: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubtitleWordToken {
    pub display: String,
    pub clean: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubtitleWordHit {
    pub display: String,
    pub clean: String,
    pub rect: Rect,
}

#[derive(Debug, Clone)]
pub struct SubtitleLocateResult {
    pub pic_rect: Rect,
    pub sub_zone: Option<Rect>,
    pub word_hits: Vec<SubtitleWordHit>,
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
                let bytes = tag_buf.as_bytes();
                let mut idx = 0;
                while let Some(rel) = tag_buf[idx..].find(r"\p") {
                    let p_idx = idx + rel;
                    let after = p_idx + 2;
                    if let Some(&b) = bytes.get(after) {
                        if b.is_ascii_digit() {
                            is_drawing = b != b'0';
                        }
                    }
                    idx = after;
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
            } else {
                let mut idx = 0;
                while let Some(rel) = block[idx..].find(r"\a") {
                    let a_idx = idx + rel;
                    let after = a_idx + 2;
                    let digits: String = block[after..].chars().take_while(|c| c.is_ascii_digit()).collect();
                    if !digits.is_empty() {
                        if let Ok(ssa_a) = digits.parse::<u8>() {
                            an = match ssa_a {
                                1..=3 => Some(ssa_a),
                                5..=7 => Some(ssa_a + 2),
                                9..=11 => Some(ssa_a - 5),
                                _ => None,
                            };
                            if an.is_some() {
                                break;
                            }
                        }
                    }
                    idx = after;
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
    pub sub_ass_style: Option<(f32, f32, u8)>,
    pub config: &'a crate::config::AppConfig,
}

/// Locate both the active picture rect (`pic_rect`), subtitle bounding zone (`sub_zone`),
/// and individual per-word on-screen bounding boxes (`word_hits`).
pub fn locate_subtitle_words(
    ctx: Option<&egui::Context>,
    params: &SubtitleLocateParams<'_>,
) -> SubtitleLocateResult {
    let pic_rect = compute_picture_rect(
        params.video_rect,
        params.video_width,
        params.video_height,
        params.aspect_ratio,
    );
    let lines = clean_subtitle_lines(params.sub_text, params.sub_ass);
    if lines.is_empty() {
        return SubtitleLocateResult {
            pic_rect,
            sub_zone: None,
            word_hits: Vec::new(),
        };
    }

    let sub_bounds = if params.config.subtitle_render_to_video {
        pic_rect
    } else {
        params.video_rect
    };
    if sub_bounds.width() < 20.0 || sub_bounds.height() < 20.0 {
        return SubtitleLocateResult {
            pic_rect,
            sub_zone: None,
            word_hits: Vec::new(),
        };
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

    // Estimate rendered subtitle font size & margins in logical points (using ASS style when available)
    let pr_y_safe = if params.sub_play_res.1 > 1.0 {
        params.sub_play_res.1
    } else {
        720.0
    };
    let use_ass_style = !params.sub_ass.is_empty()
        && !ass_override_mode.eq_ignore_ascii_case("force")
        && !ass_override_mode.eq_ignore_ascii_case("strip");

    let raw_font = if use_ass_style {
        if let Some((ass_fs, _, _)) = params.sub_ass_style {
            ((ass_fs / pr_y_safe) * sub_bounds.height() * 0.85).clamp(18.0, 56.0)
        } else {
            (sub_bounds.height() * 0.044).clamp(18.0, 54.0)
        }
    } else {
        (cfg.subtitle_font_size * (sub_bounds.height() / 720.0)).clamp(15.0, 58.0)
    };

    let effective_margin_y = if cfg.subtitle_margin_y < 50 || cfg.subtitle_margin_y >= 150 {
        65.0
    } else {
        cfg.subtitle_margin_y as f32
    };
    let margin_x_px = (cfg.subtitle_margin_x.max(0) as f32) * (sub_bounds.height() / 720.0);
    let margin_y_px = if use_ass_style {
        if let Some((_, ass_mv, _)) = params.sub_ass_style {
            (ass_mv / pr_y_safe) * sub_bounds.height()
        } else {
            (sub_bounds.height() * 0.045).clamp(24.0, 72.0)
        }
    } else {
        effective_margin_y * (sub_bounds.height() / 720.0)
    };
    let max_text_w = (sub_bounds.width() - margin_x_px * 2.0).max(160.0);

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

    let egui_halign = match align_x {
        "left" => egui::Align::LEFT,
        "right" => egui::Align::RIGHT,
        _ => egui::Align::Center,
    };

    let ((text_w, text_h), local_spans) =
        measure_subtitle_layout(ctx, &lines, raw_font, max_text_w, egui_halign);

    let baseline_nudge_y = raw_font * 0.12;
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
                sub_bounds.min.y + margin_y_px + usable_span * (effective_pos / 100.0) + baseline_nudge_y
            }
        };
        Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(text_w, text_h))
    };

    let clamp_to_bounds = |r: Rect| -> Rect {
        Rect::from_min_max(
            Pos2::new(
                r.min.x.clamp(sub_bounds.min.x, (sub_bounds.max.x - 16.0).max(sub_bounds.min.x)),
                r.min.y.clamp(sub_bounds.min.y, (sub_bounds.max.y - 16.0).max(sub_bounds.min.y)),
            ),
            Pos2::new(
                r.max.x.clamp((sub_bounds.min.x + 16.0).min(sub_bounds.max.x), sub_bounds.max.x),
                r.max.y.clamp((sub_bounds.min.y + 16.0).min(sub_bounds.max.y), sub_bounds.max.y),
            ),
        )
    };

    let origin = raw_rect.min.to_vec2();
    let word_hits: Vec<SubtitleWordHit> = local_spans
        .into_iter()
        .map(|(display, clean, lr)| SubtitleWordHit {
            display,
            clean,
            rect: clamp_to_bounds(lr.translate(origin)),
        })
        .collect();

    let pad_x = (raw_font * 0.45).clamp(10.0, 22.0);
    let pad_y = (raw_font * 0.30).clamp(8.0, 16.0);
    let mut hit_rect = raw_rect.expand2(Vec2::new(pad_x, pad_y));
    if hit_rect.width() < 100.0 {
        let extra = (100.0 - hit_rect.width()) * 0.5;
        hit_rect = hit_rect.expand2(Vec2::new(extra, 0.0));
    }
    if hit_rect.height() < 36.0 {
        let extra = (36.0 - hit_rect.height()) * 0.5;
        hit_rect = hit_rect.expand2(Vec2::new(0.0, extra));
    }

    SubtitleLocateResult {
        pic_rect,
        sub_zone: Some(clamp_to_bounds(hit_rect)),
        word_hits,
    }
}

/// Find the individual word hit under `pointer` (exact or nearest word on the same line within a small gap).
pub fn find_hovered_word<'a>(word_hits: &'a [SubtitleWordHit], pointer: Pos2) -> Option<&'a SubtitleWordHit> {
    if let Some(exact) = word_hits
        .iter()
        .find(|w| w.rect.expand2(Vec2::new(3.0, 4.0)).contains(pointer))
    {
        return Some(exact);
    }

    // Smooth gap-free selection between words on the same subtitle line
    let mut best: Option<(&SubtitleWordHit, f32)> = None;
    for w in word_hits {
        if pointer.y >= w.rect.min.y - 6.0 && pointer.y <= w.rect.max.y + 6.0 {
            let dx = if pointer.x < w.rect.min.x {
                w.rect.min.x - pointer.x
            } else if pointer.x > w.rect.max.x {
                pointer.x - w.rect.max.x
            } else {
                0.0
            };
            if dx <= 14.0 && best.map_or(true, |(_, bd)| dx < bd) {
                best = Some((w, dx));
            }
        }
    }
    best.map(|(w, _)| w)
}

/// Locate both the active picture rect (`pic_rect`) and estimated screen bounding
/// rectangle (`sub_zone`) of the currently visible subtitle line.
pub fn locate_subtitle_rect(
    ctx: Option<&egui::Context>,
    params: &SubtitleLocateParams<'_>,
) -> (Rect, Option<Rect>) {
    let res = locate_subtitle_words(ctx, params);
    (res.pic_rect, res.sub_zone)
}

fn measure_subtitle_layout(
    ctx: Option<&egui::Context>,
    lines: &[String],
    font_px: f32,
    max_width: f32,
    halign: egui::Align,
) -> ((f32, f32), Vec<(String, String, Rect)>) {
    let is_cjk_punct = |c: char| matches!(c, '、' | '。' | '！' | '？' | '「' | '」' | '『' | '』' | '・' | '，' | '；' | '：');
    let trim_word_outer = |chars: &[char]| -> Option<(usize, usize, String)> {
        let mut s = 0;
        let mut e = chars.len();
        let is_outer_trim = |c: char| !c.is_alphanumeric() && c != '\'' && c != '’' && c != '-';
        while s < e && (is_outer_trim(chars[s]) || chars[s] == '-') {
            s += 1;
        }
        while e > s && (is_outer_trim(chars[e - 1]) || chars[e - 1] == '-') {
            e -= 1;
        }
        if s >= e {
            return None;
        }
        let clean: String = chars[s..e].iter().collect();
        Some((s, e, clean))
    };

    if let Some(egui_ctx) = ctx {
        let joined = lines.join("\n");
        return egui_ctx.fonts_mut(|f| {
            let mut job = egui::text::LayoutJob::simple(
                joined,
                FontId::proportional(font_px),
                Color32::WHITE,
                max_width,
            );
            job.halign = halign;
            let galley = f.layout_job(job);
            let g_min = galley.rect.min;
            let size = galley.size();
            let mut spans = Vec::new();

            for row in &galley.rows {
                let row_origin = row.pos - g_min;
                let row_h = row.size.y.max(font_px);
                let glyphs = &row.glyphs;
                let mut i = 0;
                while i < glyphs.len() {
                    if glyphs[i].chr.is_whitespace() || is_cjk_punct(glyphs[i].chr) {
                        i += 1;
                        continue;
                    }
                    let start = i;
                    while i < glyphs.len() && !glyphs[i].chr.is_whitespace() && !is_cjk_punct(glyphs[i].chr) {
                        i += 1;
                    }
                    let chars: Vec<char> = glyphs[start..i].iter().map(|g| g.chr).collect();
                    let display: String = chars.iter().collect();
                    if let Some((cs, ce, clean)) = trim_word_outer(&chars) {
                        let g_start = &glyphs[start + cs];
                        let g_end = &glyphs[start + ce - 1];
                        let x0 = row_origin.x + g_start.pos.x;
                        let x1 = (row_origin.x + g_end.pos.x + g_end.advance_width).max(x0 + 4.0);
                        let rect = Rect::from_min_max(
                            Pos2::new(x0, row_origin.y),
                            Pos2::new(x1, row_origin.y + row_h),
                        );
                        spans.push((display, clean, rect));
                    }
                }
            }

            (
                (size.x.clamp(48.0, max_width), size.y.max(font_px * 1.2)),
                spans,
            )
        });
    }

    // Deterministic fallback estimation used in unit tests without an egui Context
    let avg_char_w = font_px * 0.54;
    let line_h = font_px * 1.25;
    let line_widths: Vec<f32> = lines
        .iter()
        .map(|l| ((l.chars().count() as f32) * avg_char_w).min(max_width))
        .collect();
    let max_w = line_widths.iter().copied().fold(48.0_f32, f32::max);
    let mut spans = Vec::new();
    let mut cur_y = 0.0_f32;

    for (line_idx, line) in lines.iter().enumerate() {
        let lw = line_widths[line_idx];
        let x_offset = match halign {
            egui::Align::LEFT => 0.0,
            egui::Align::RIGHT => (max_w - lw).max(0.0),
            egui::Align::Center => ((max_w - lw) * 0.5).max(0.0),
        };
        let mut byte_cursor = 0.0_f32;
        let line_chars: Vec<char> = line.chars().collect();
        let mut idx = 0;
        while idx < line_chars.len() {
            let c = line_chars[idx];
            if c.is_whitespace() || is_cjk_punct(c) {
                byte_cursor += avg_char_w;
                idx += 1;
                continue;
            }
            let start = idx;
            while idx < line_chars.len() && !line_chars[idx].is_whitespace() && !is_cjk_punct(line_chars[idx]) {
                idx += 1;
            }
            let run = &line_chars[start..idx];
            let display: String = run.iter().collect();
            if let Some((cs, ce, clean)) = trim_word_outer(run) {
                let x0 = x_offset + byte_cursor + (cs as f32) * avg_char_w;
                let x1 = x_offset + byte_cursor + (ce as f32) * avg_char_w;
                spans.push((
                    display,
                    clean,
                    Rect::from_min_max(Pos2::new(x0, cur_y), Pos2::new(x1.max(x0 + 4.0), cur_y + line_h)),
                ));
            }
            byte_cursor += (run.len() as f32) * avg_char_w;
        }
        cur_y += line_h;
    }

    let total_h = (lines.len().max(1) as f32) * line_h;
    ((max_w, total_h), spans)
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
    pub hud_lookup_draft: String,
    pub target_language: String,
    pub translation_target_code: String,
    pub last_hud_rect: Option<Rect>,
    pub last_hover_bar_rect: Option<Rect>,
    pub hover_anchor_zones: Option<(Rect, Rect)>,
    hover_zone_since: Option<std::time::Instant>,
    pub was_playing_before_hud: bool,
    pub should_resume: bool,
    pub inline_translation_state: Arc<Mutex<InlineTranslationState>>,
    search_rx: Option<std::sync::mpsc::Receiver<(String, Vec<SubtitleSearchResult>)>>,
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
            hud_lookup_draft: String::new(),
            target_language: "English".to_string(),
            translation_target_code: "en".to_string(),
            last_hud_rect: None,
            last_hover_bar_rect: None,
            hover_anchor_zones: None,
            hover_zone_since: None,
            was_playing_before_hud: false,
            should_resume: false,
            inline_translation_state: Arc::new(Mutex::new(InlineTranslationState::default())),
            search_rx: None,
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
                .env("VORTEX_TTS_TEXT", clean)
                .args(&[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Add-Type -AssemblyName System.Speech; $synth = New-Object System.Speech.Synthesis.SpeechSynthesizer; $synth.Speak($env:VORTEX_TTS_TEXT)",
                ])
                .spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("say").arg("--").arg(clean).spawn();
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let mut cmd = Command::new("espeak-ng");
            crate::platform::strip_appimage_env(&mut cmd);
            if cmd.arg("--").arg(clean).spawn().is_err() {
                let mut fallback = Command::new("espeak");
                crate::platform::strip_appimage_env(&mut fallback);
                let _ = fallback.arg("--").arg(clean).spawn();
            }
        }
    }

    /// Silently launch URL in default browser
    pub fn open_url(url: &str) {
        let trimmed = url.trim();
        let lower = trimmed.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:"))
            || trimmed.chars().any(|c| c.is_control())
        {
            return;
        }
        #[cfg(windows)]
        {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            let wide: Vec<u16> = OsStr::new(trimmed).encode_wide().chain(std::iter::once(0)).collect();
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
                // Invoke protocol handler directly instead of cmd.exe to avoid shell metacharacter injection.
                let _ = crate::platform::silent_command("rundll32.exe")
                    .args(["url.dll,FileProtocolHandler", trimmed])
                    .spawn();
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("open").arg(trimmed).spawn();
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let mut cmd = Command::new("xdg-open");
            crate::platform::strip_appimage_env(&mut cmd);
            let _ = cmd.arg(trimmed).spawn();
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

    /// Execute subtitle query across OpenSubtitles on a background thread
    pub fn perform_search(&mut self) {
        let query_text = self.search_query.trim().to_string();
        if query_text.is_empty() {
            self.status_message = "Please enter a title or filename to search subtitles".to_string();
            return;
        }
        if std::env::var("OPENSUBTITLES_API_KEY").unwrap_or_default().trim().is_empty() {
            self.is_searching = false;
            self.search_results.clear();
            self.status_message = "Set OPENSUBTITLES_API_KEY environment variable to search OpenSubtitles API.".to_string();
            return;
        }

        self.is_searching = true;
        self.status_message = format!("Searching OpenSubtitles for \"{}\"...", query_text);

        let query = SubtitleQuery {
            movie_hash: None,
            file_size: None,
            query_text: Some(query_text.clone()),
            target_lang: self.language_filter.clone(),
        };

        let (tx, rx) = std::sync::mpsc::channel();
        self.search_rx = Some(rx);
        std::thread::spawn(move || {
            let results = SubtitleDownloader::search_subtitles(&query);
            let _ = tx.send((query_text, results));
        });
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

        if let Some(ref rx) = self.search_rx {
            match rx.try_recv() {
                Ok((query_text, results)) => {
                    self.status_message = format!("Found {} subtitle matches for \"{}\"", results.len(), query_text);
                    self.search_results = results;
                    self.is_searching = false;
                    self.search_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.is_searching = false;
                    self.status_message = "Subtitle search failed unexpectedly.".to_string();
                    self.search_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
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
                                                        RichText::new("🌐 Open on OpenSubtitles")
                                                            .size(11.0)
                                                            .strong()
                                                            .color(Color32::WHITE)
                                                    )
                                                    .fill(Color32::from_rgb(28, 60, 42))
                                                    .stroke(Stroke::new(1.0, Color32::from_rgb(45, 130, 80)))
                                                    .corner_radius(CornerRadius::same(4));

                                                    if ui.add(dl_btn).on_hover_text("Open this subtitle listing in your browser").clicked() {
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

    /// Open the lightweight click-on-subtitle lookup HUD anchored to `sub_zone`,
    /// optionally pre-selecting an individual word (`initial_word`) clicked on screen.
    pub fn open_hud_for_sub(
        &mut self,
        ctx: &egui::Context,
        text: &str,
        pic_rect: Rect,
        sub_zone: Rect,
        initial_word: Option<&str>,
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
        if let Some(word) = initial_word.map(str::trim).filter(|w| !w.is_empty()) {
            self.selected_word = Some(word.to_string());
            self.hud_lookup_draft = word.to_string();
            self.request_inline_translation(ctx, word);
        } else {
            self.selected_word = None;
            self.hud_lookup_draft.clear();
            self.request_inline_translation(ctx, &sentence);
        }
        if was_playing {
            self.was_playing_before_hud = true;
        }
        self.should_resume = false;
    }

    /// Close the lightweight HUD and mark playback to resume if clicking the sub paused it.
    pub fn close_hud(&mut self) {
        self.hud_open = false;
        self.selected_word = None;
        self.hud_lookup_draft.clear();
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

    /// Spawn a background inline translation & dictionary definition lookup for the active sentence or word.
    pub fn request_inline_translation(&self, ctx: &egui::Context, query: &str) {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return;
        }
        let target = self.translation_target_code.clone();
        let key = (trimmed.to_string(), target.clone());

        if let Ok(mut st) = self.inline_translation_state.lock() {
            if st.active_key.as_ref() == Some(&key)
                && (st.is_loading || st.translated_text.is_some() || !st.definitions.is_empty())
            {
                return;
            }
            st.active_key = Some(key.clone());
            st.is_loading = true;
            st.translated_text = None;
            st.detected_source_lang = None;
            st.phonetic = None;
            st.definitions.clear();
            st.bilingual_terms.clear();
            st.synonyms.clear();
            st.error = None;
        }

        let state_arc = Arc::clone(&self.inline_translation_state);
        let egui_ctx = ctx.clone();
        let tr_url = format!(
            "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={}&dt=t&dt=bd&dt=md&dt=ss&q={}",
            url_encode(&target),
            url_encode(trimmed),
        );
        let is_single_ascii_word = !trimmed.contains(char::is_whitespace)
            && trimmed
                .chars()
                .all(|c| c.is_ascii_alphabetic() || c == '\'' || c == '-');
        let dict_url = if is_single_ascii_word {
            Some(format!(
                "https://api.dictionaryapi.dev/api/v2/entries/en/{}",
                url_encode(&trimmed.to_lowercase()),
            ))
        } else {
            None
        };

        std::thread::spawn(move || {
            let result = fetch_inline_lookup(&tr_url, dict_url.as_deref());
            if let Ok(mut st) = state_arc.lock() {
                if st.active_key.as_ref() == Some(&key) {
                    st.is_loading = false;
                    match result {
                        Ok(parsed) => {
                            st.translated_text = parsed.translated_text;
                            st.detected_source_lang = parsed.detected_source_lang;
                            st.phonetic = parsed.phonetic;
                            st.definitions = parsed.definitions;
                            st.bilingual_terms = parsed.bilingual_terms;
                            st.synonyms = parsed.synonyms;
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

    /// Render lightweight floating interactive lookup, definition & translate HUD above the clicked subtitle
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

        let hud_max_w = (pic_rect.width() - 24.0).clamp(340.0, 740.0);
        let half_clamp = (hud_max_w * 0.5).min(pic_rect.width() * 0.48);
        let min_x = (pic_rect.min.x + half_clamp).min(pic_rect.center().x);
        let max_x = (pic_rect.max.x - half_clamp).max(pic_rect.center().x);

        // Place HUD directly above subtitle; if subtitle is near the very top (\an8), flip cleanly below it
        let space_above = sub_zone.min.y - pic_rect.min.y;
        let (hud_pos, pivot) = if space_above >= 220.0 {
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
        let mut next_lookup_query: Option<String> = None;

        // Live translation & definition snapshot
        let active_query = self.selected_word.as_deref().unwrap_or(&raw_clean).to_string();
        let (snapshot, needs_fetch) = if let Ok(st) = self.inline_translation_state.lock() {
            let matches_key = st.active_key.as_ref().map_or(false, |(q, l)| {
                q == &active_query && l == &self.translation_target_code
            });
            if matches_key {
                (st.clone(), false)
            } else {
                (InlineTranslationState::default(), true)
            }
        } else {
            (InlineTranslationState::default(), false)
        };

        if needs_fetch {
            next_lookup_query = Some(active_query.clone());
        }

        let live_cue_clean = clean_subtitle_lines(&self.current_text, "").join(" ");
        let can_sync_live = !live_cue_clean.is_empty() && live_cue_clean != raw_clean;
        let shift_down = ctx.input(|i| i.modifiers.shift);

        let area_resp = egui::Area::new(egui::Id::new("vortex_subtitle_lightweight_hover_hud"))
            .fixed_pos(hud_pos)
            .pivot(pivot)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(skin.bg_panel.r(), skin.bg_panel.g(), skin.bg_panel.b(), 245))
                    .stroke(Stroke::new(1.0, skin.border_light))
                    .corner_radius(CornerRadius::same(8))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 1,
                        color: Color32::from_black_alpha(195),
                    })
                    .inner_margin(Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_max_width(hud_max_w);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

                            // ── Row 1: Header + Target Language + Controls ──
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                ui.label(RichText::new("💬 Subtitle Lookup, Define & Translate").size(11.5).strong().color(skin.accent_primary));

                                if self.was_playing_before_hud {
                                    ui.label(RichText::new("• ⏸ Paused").size(10.5).color(Color32::from_rgb(155, 185, 220)));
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
                                        self.hud_lookup_draft.clear();
                                        next_lookup_query = Some(live_cue_clean.clone());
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
                                                    next_lookup_query = Some(active_query.clone());
                                                }
                                            }
                                        });
                                });
                            });

                            // ── Row 2: Full-Width Whole Sentence Strip & Actions ──
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(skin.bg_canvas.r(), skin.bg_canvas.g(), skin.bg_canvas.b(), 220))
                                .stroke(Stroke::new(1.0, skin.border_dark))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(9, 7))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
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

                            // ── Row 3: Individual Clickable Word Chips + Custom Idiom Input ──
                            let words = tokenize_subtitle_words(&raw_clean);
                            if !words.is_empty() {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Words (Click: Define & Translate • Shift+Click: Build Phrase):")
                                            .size(10.5)
                                            .color(skin.text_muted),
                                    );
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                    for tok in &words {
                                        let is_sel = self.selected_word.as_deref() == Some(tok.clean.as_str());
                                        let word_btn = egui::Button::new(
                                            RichText::new(&tok.clean)
                                                .size(12.5)
                                                .strong()
                                                .color(if is_sel { Color32::WHITE } else { Color32::from_rgb(228, 236, 248) }),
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
                                            "Click: Define & translate \"{}\"\nShift+Click: Append to phrase • Double-click: Search\nMiddle-click: Google Translate • Right-click: Copy",
                                            tok.clean
                                        ));

                                        if resp.double_clicked() {
                                            self.selected_word = Some(tok.clean.clone());
                                            self.hud_lookup_draft = tok.clean.clone();
                                            Self::open_web_search(&tok.clean, search_engine);
                                            *osd_msg = Some(format!("🔍 {}: \"{}\"", search_engine, tok.clean));
                                        } else if resp.clicked() {
                                            if shift_down {
                                                let combined = match self.selected_word.as_deref() {
                                                    Some(existing) if !existing.is_empty() => format!("{} {}", existing, tok.clean),
                                                    _ => tok.clean.clone(),
                                                };
                                                self.selected_word = Some(combined.clone());
                                                self.hud_lookup_draft = combined.clone();
                                                next_lookup_query = Some(combined);
                                            } else if is_sel {
                                                self.selected_word = None;
                                                self.hud_lookup_draft.clear();
                                                next_lookup_query = Some(raw_clean.clone());
                                            } else {
                                                self.selected_word = Some(tok.clean.clone());
                                                self.hud_lookup_draft = tok.clean.clone();
                                                next_lookup_query = Some(tok.clean.clone());
                                            }
                                        }
                                        if resp.middle_clicked() {
                                            self.selected_word = Some(tok.clean.clone());
                                            self.hud_lookup_draft = tok.clean.clone();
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

                            // ── Row 4: Full-Width Definition, Translation & Word Actions Panel ──
                            let focus_word = self.selected_word.clone();
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(skin.bg_toolbar.r(), skin.bg_toolbar.g(), skin.bg_toolbar.b(), 230))
                                .stroke(Stroke::new(1.0, skin.border_light))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(9, 7))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);

                                        // Panel header + custom word/phrase box
                                        ui.horizontal(|ui| {
                                            if let Some(ref w) = focus_word {
                                                ui.label(
                                                    RichText::new(format!("📖 \"{}\"", w))
                                                        .size(12.0)
                                                        .strong()
                                                        .color(Color32::from_rgb(135, 228, 192)),
                                                );
                                                if let Some(ref ph) = snapshot.phonetic {
                                                    ui.label(RichText::new(ph).size(11.0).color(Color32::from_rgb(175, 200, 230)));
                                                }
                                                if let Some(ref src) = snapshot.detected_source_lang {
                                                    ui.label(RichText::new(format!("({})", src)).size(10.0).color(skin.text_muted));
                                                }
                                            } else {
                                                ui.label(
                                                    RichText::new("🌐 Sentence Overview")
                                                        .size(11.5)
                                                        .strong()
                                                        .color(Color32::from_rgb(135, 228, 192)),
                                                );
                                                if let Some(ref src) = snapshot.detected_source_lang {
                                                    ui.label(
                                                        RichText::new(format!("({} → {})", src, self.translation_target_code))
                                                            .size(10.0)
                                                            .color(skin.text_muted),
                                                    );
                                                }
                                            }

                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if focus_word.is_some() {
                                                    let clr = egui::Button::new(
                                                        RichText::new("↩ Sentence").size(10.0).color(skin.text_secondary)
                                                    )
                                                    .fill(Color32::from_rgb(24, 34, 42))
                                                    .stroke(Stroke::new(1.0, Color32::from_rgb(48, 68, 82)))
                                                    .corner_radius(CornerRadius::same(4));
                                                    if ui.add(clr).clicked() {
                                                        self.selected_word = None;
                                                        self.hud_lookup_draft.clear();
                                                        next_lookup_query = Some(raw_clean.clone());
                                                    }
                                                }

                                                let go_btn = egui::Button::new(
                                                    RichText::new("Go").size(10.0).color(Color32::from_rgb(140, 210, 255))
                                                )
                                                .fill(Color32::from_rgb(22, 38, 56))
                                                .stroke(Stroke::new(1.0, Color32::from_rgb(48, 82, 120)))
                                                .corner_radius(CornerRadius::same(4));
                                                let go_clicked = ui.add(go_btn).clicked();

                                                let edit_resp = ui.add(
                                                    egui::TextEdit::singleline(&mut self.hud_lookup_draft)
                                                        .desired_width(135.0)
                                                        .hint_text("Type word/idiom...")
                                                        .font(FontId::proportional(11.0)),
                                                );
                                                if go_clicked
                                                    || (edit_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                                                {
                                                    let q = self.hud_lookup_draft.trim().to_string();
                                                    if !q.is_empty() {
                                                        self.selected_word = Some(q.clone());
                                                        next_lookup_query = Some(q);
                                                    }
                                                }
                                            });
                                        });

                                        if snapshot.is_loading {
                                            ui.label(RichText::new("⏳ Fetching definition & translation...").size(11.5).italics().color(skin.text_muted));
                                        } else {
                                            // Translation line (skip redundant identical echo when source == target)
                                            let is_same_lang = snapshot
                                                .detected_source_lang
                                                .as_deref()
                                                .map_or(false, |s| s.eq_ignore_ascii_case(&self.translation_target_code))
                                                || snapshot
                                                    .translated_text
                                                    .as_deref()
                                                    .map_or(false, |t| t.trim().eq_ignore_ascii_case(active_query.trim()));

                                            if focus_word.is_none() && is_same_lang {
                                                let src_up = snapshot.detected_source_lang.as_deref().unwrap_or("same").to_uppercase();
                                                ui.label(
                                                    RichText::new(format!(
                                                        "Subtitle is already in {} — click any word above for its Dictionary Definition & Synonyms, or switch 🌐 language to translate.",
                                                        src_up
                                                    ))
                                                    .size(11.0)
                                                    .color(Color32::from_rgb(170, 200, 195)),
                                                );
                                            } else if let Some(ref translated) = snapshot.translated_text {
                                                if !is_same_lang {
                                                    super::theme::VortexTheme::ensure_cjk_fonts_for_text(ui.ctx(), translated);
                                                    ui.horizontal_wrapped(|ui| {
                                                        ui.label(RichText::new("Translation:").size(11.0).strong().color(Color32::from_rgb(125, 225, 180)));
                                                        ui.label(RichText::new(translated).size(12.5).color(Color32::from_rgb(222, 252, 236)));
                                                    });
                                                }
                                            } else if let Some(ref err) = snapshot.error {
                                                ui.label(
                                                    RichText::new(format!("Inline lookup unavailable ({}). Use browser buttons below.", err))
                                                        .size(10.5)
                                                        .color(skin.text_muted),
                                                );
                                            }

                                            // Definitions + Bilingual Meanings + Synonyms in compact scroll area when present
                                            let has_dict_body = !snapshot.definitions.is_empty()
                                                || !snapshot.bilingual_terms.is_empty()
                                                || !snapshot.synonyms.is_empty();

                                            if has_dict_body {
                                                egui::ScrollArea::vertical()
                                                    .id_salt("vortex_hud_def_scroll")
                                                    .max_height(165.0)
                                                    .auto_shrink([false, true])
                                                    .show(ui, |ui| {
                                                        ui.vertical(|ui| {
                                                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);

                                                            for (idx, def) in snapshot.definitions.iter().take(4).enumerate() {
                                                                ui.horizontal_wrapped(|ui| {
                                                                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 2.0);
                                                                    ui.label(
                                                                        RichText::new(format!("{}.", idx + 1))
                                                                            .size(11.0)
                                                                            .strong()
                                                                            .color(Color32::from_rgb(140, 195, 245)),
                                                                    );
                                                                    if !def.pos.is_empty() {
                                                                        ui.label(
                                                                            RichText::new(format!("[{}]", def.pos))
                                                                                .size(10.5)
                                                                                .strong()
                                                                                .color(Color32::from_rgb(255, 205, 115)),
                                                                        );
                                                                    }
                                                                    ui.label(RichText::new(&def.meaning).size(11.8).color(Color32::from_rgb(235, 242, 250)));
                                                                });
                                                                if let Some(ref ex) = def.example {
                                                                    ui.label(
                                                                        RichText::new(format!("    \"{}\"", ex))
                                                                            .size(10.8)
                                                                            .italics()
                                                                            .color(Color32::from_rgb(160, 178, 196)),
                                                                    );
                                                                }
                                                            }

                                                            if !snapshot.bilingual_terms.is_empty() {
                                                                for (pos, terms) in snapshot.bilingual_terms.iter().take(3) {
                                                                    let label_prefix = if pos.is_empty() {
                                                                        "Meanings:".to_string()
                                                                    } else {
                                                                        format!("{}:", pos)
                                                                    };
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        ui.label(RichText::new(label_prefix).size(10.8).strong().color(Color32::from_rgb(135, 220, 185)));
                                                                        ui.label(RichText::new(terms.join(", ")).size(11.2).color(Color32::from_rgb(215, 242, 228)));
                                                                    });
                                                                }
                                                            }

                                                            if !snapshot.synonyms.is_empty() {
                                                                ui.horizontal_wrapped(|ui| {
                                                                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                                                                    ui.label(RichText::new("Synonyms:").size(10.5).strong().color(Color32::from_rgb(165, 190, 220)));
                                                                    for syn in snapshot.synonyms.iter().take(6) {
                                                                        let syn_btn = egui::Button::new(
                                                                            RichText::new(syn).size(10.5).color(Color32::from_rgb(195, 225, 255))
                                                                        )
                                                                        .fill(Color32::from_rgb(22, 34, 48))
                                                                        .stroke(Stroke::new(1.0, Color32::from_rgb(48, 76, 110)))
                                                                        .corner_radius(CornerRadius::same(4));
                                                                        if ui.add(syn_btn).on_hover_text(format!("Look up synonym \"{}\"", syn)).clicked() {
                                                                            self.selected_word = Some(syn.clone());
                                                                            self.hud_lookup_draft = syn.clone();
                                                                            next_lookup_query = Some(syn.clone());
                                                                        }
                                                                    }
                                                                });
                                                            }
                                                        });
                                                    });
                                            }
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

                                                let def_btn = egui::Button::new(
                                                    RichText::new(format!("📖 Define \"{}\"", w))
                                                        .size(10.5)
                                                        .color(Color32::from_rgb(255, 205, 125))
                                                )
                                                .fill(Color32::from_rgb(44, 34, 18))
                                                .stroke(Stroke::new(1.0, Color32::from_rgb(115, 82, 38)))
                                                .corner_radius(CornerRadius::same(4));
                                                if ui.add(def_btn).on_hover_text("Open full web dictionary definition").clicked() {
                                                    Self::open_google_search(&format!("define {}", w));
                                                    *osd_msg = Some(format!("📖 Define: \"{}\"", w));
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

        if let Some(q) = next_lookup_query {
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

    /// Render a sleek frosted interactive word-pill bar cleanly above the active subtitle when
    /// hovered (without drawing dimmed boxes or guesses over the subtitle's own white glyphs).
    /// Returns `Some(Some(word))` if a word pill was clicked, or `Some(None)` for full sentence.
    pub fn render_hover_word_bar(
        &mut self,
        ctx: &egui::Context,
        sub_text: &str,
        search_engine: &str,
        click_search_enabled: bool,
        suppressed_by_overlay: bool,
        pointer_pos: Option<Pos2>,
        osd_msg: &mut Option<String>,
    ) -> Option<Option<String>> {
        if self.hud_open || !click_search_enabled || suppressed_by_overlay {
            self.hover_zone_since = None;
            self.last_hover_bar_rect = None;
            return None;
        }
        let Some((pic_rect, sub_zone)) = self.hover_anchor_zones else {
            self.hover_zone_since = None;
            self.last_hover_bar_rect = None;
            return None;
        };
        let clean_sentence = clean_subtitle_lines(sub_text, "").join(" ");
        if clean_sentence.is_empty() {
            self.hover_zone_since = None;
            self.last_hover_bar_rect = None;
            return None;
        }
        let words = tokenize_subtitle_words(&clean_sentence);
        if words.is_empty() {
            self.hover_zone_since = None;
            self.last_hover_bar_rect = None;
            return None;
        }

        let in_zone = pointer_pos.map_or(false, |p| {
            let over_sub = sub_zone.expand2(Vec2::new(20.0, 10.0)).contains(p);
            let over_bar = self.last_hover_bar_rect.map_or(false, |b| b.expand(6.0).contains(p));
            let over_bridge = self.last_hover_bar_rect.map_or(false, |b| {
                b.union(sub_zone).expand2(Vec2::new(10.0, 2.0)).contains(p)
            });
            over_sub || over_bar || over_bridge
        });

        if !in_zone {
            self.hover_zone_since = None;
            self.last_hover_bar_rect = None;
            ctx.animate_bool_with_time(egui::Id::new("vortex_sub_hover_bar_vis"), false, 0.10);
            return None;
        }

        let started = self.hover_zone_since.get_or_insert_with(std::time::Instant::now);
        // Short hover dwell prevents flashing while sweeping toward the seekbar
        if self.last_hover_bar_rect.is_none() && started.elapsed().as_millis() < 80 {
            ctx.request_repaint_after(std::time::Duration::from_millis(85));
            return None;
        }

        let alpha_factor = ctx.animate_bool_with_time(egui::Id::new("vortex_sub_hover_bar_vis"), true, 0.12);
        let skin = VortexTheme::current_skin();
        let bg_a = (228.0 * alpha_factor).round().clamp(40.0, 228.0) as u8;
        let stroke_a = (210.0 * alpha_factor).round().clamp(30.0, 210.0) as u8;

        let max_w = (pic_rect.width() - 36.0).clamp(280.0, 760.0);
        let half_clamp = (max_w * 0.5).min(pic_rect.width() * 0.48);
        let min_x = (pic_rect.min.x + half_clamp).min(pic_rect.center().x);
        let max_x = (pic_rect.max.x - half_clamp).max(pic_rect.center().x);

        let space_above = sub_zone.min.y - pic_rect.min.y;
        let (bar_pos, pivot) = if space_above >= 70.0 {
            (
                Pos2::new(
                    sub_zone.center().x.clamp(min_x, max_x),
                    (sub_zone.min.y - 10.0).clamp(pic_rect.min.y + 38.0, pic_rect.max.y - 44.0),
                ),
                Align2::CENTER_BOTTOM,
            )
        } else {
            (
                Pos2::new(
                    sub_zone.center().x.clamp(min_x, max_x),
                    (sub_zone.max.y + 10.0).min(pic_rect.max.y - 52.0),
                ),
                Align2::CENTER_TOP,
            )
        };

        let mut clicked_action: Option<Option<String>> = None;
        let area_resp = egui::Area::new(egui::Id::new("vortex_subtitle_hover_word_bar"))
            .fixed_pos(bar_pos)
            .pivot(pivot)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(skin.bg_panel.r(), skin.bg_panel.g(), skin.bg_panel.b(), bg_a))
                    .stroke(Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(skin.border_light.r(), skin.border_light.g(), skin.border_light.b(), stroke_a),
                    ))
                    .corner_radius(CornerRadius::same(8))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 4],
                        blur: 14,
                        spread: 0,
                        color: Color32::from_black_alpha((165.0 * alpha_factor) as u8),
                    })
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_max_width(max_w);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);

                            for tok in &words {
                                let word_btn = egui::Button::new(
                                    RichText::new(&tok.clean).size(12.5).color(skin.text_primary),
                                )
                                .fill(Color32::from_rgba_unmultiplied(
                                    skin.bg_btn.r(),
                                    skin.bg_btn.g(),
                                    skin.bg_btn.b(),
                                    135,
                                ))
                                .stroke(Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(
                                        skin.border_dark.r(),
                                        skin.border_dark.g(),
                                        skin.border_dark.b(),
                                        150,
                                    ),
                                ))
                                .corner_radius(CornerRadius::same(5));

                                let resp = ui.add(word_btn).on_hover_text(format!(
                                    "Click: Define & translate \"{}\"\nMiddle-click: Google Translate • Right-click: Copy",
                                    tok.clean
                                ));
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if resp.clicked() {
                                    clicked_action = Some(Some(tok.clean.clone()));
                                } else if resp.middle_clicked() {
                                    Self::open_google_translate_with_lang(&tok.clean, &self.translation_target_code);
                                    *osd_msg = Some(format!("🌐 Translate: \"{}\"", tok.clean));
                                } else if resp.secondary_clicked() {
                                    ui.ctx().copy_text(tok.clean.clone());
                                    *osd_msg = Some(format!("📋 Copied: \"{}\"", tok.clean));
                                }
                            }

                            ui.add_space(4.0);

                            let all_btn = egui::Button::new(
                                RichText::new("Aa All").size(11.0).strong().color(skin.accent_primary),
                            )
                            .fill(Color32::from_rgba_unmultiplied(skin.bg_toolbar.r(), skin.bg_toolbar.g(), skin.bg_toolbar.b(), 200))
                            .stroke(Stroke::new(1.0, skin.border_light))
                            .corner_radius(CornerRadius::same(5));

                            let all_resp = ui.add(all_btn).on_hover_text(format!(
                                "Open full sentence lookup & {} search",
                                search_engine
                            ));
                            if all_resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if all_resp.clicked() {
                                clicked_action = Some(None);
                            }
                        });
                    });
            });

        self.last_hover_bar_rect = Some(area_resp.response.rect);
        clicked_action
    }
}

fn fetch_inline_lookup(tr_url: &str, dict_url: Option<&str>) -> Result<InlineTranslationState, String> {
    #[cfg(windows)]
    let out = fetch_inline_lookup_powershell(tr_url, dict_url);

    #[cfg(not(windows))]
    let out = {
        // Non-Windows: talk to the translation / dictionary endpoints directly.
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(6)))
            .build()
            .into();
        let tr_json = agent
            .get(tr_url)
            .header("User-Agent", "Mozilla/5.0")
            .call()
            .map_err(|e| format!("request failed: {}", e))?
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("read failed: {}", e))?;
        let dict_json = dict_url.and_then(|url| {
            agent
                .get(url)
                .header("User-Agent", "Mozilla/5.0")
                .call()
                .ok()?
                .body_mut()
                .read_to_string()
                .ok()
                .filter(|s| !s.trim().is_empty())
        });
        parse_inline_lookup_response(&tr_json, dict_json.as_deref())
    };

    out
}

#[cfg(windows)]
fn fetch_inline_lookup_powershell(
    tr_url: &str,
    dict_url: Option<&str>,
) -> Result<InlineTranslationState, String> {
    let mut cmd = Command::new("powershell");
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
        "$tr = ($sr.ReadToEnd() -replace '[\\r\\n]+', ' '); ",
        "$sr.Close(); $resp.Close(); ",
        "Write-Output $tr; ",
        "if ($env:VP_DICT_URL) { ",
        "  try { ",
        "    $dr = [System.Net.HttpWebRequest]::Create($env:VP_DICT_URL); ",
        "    $dr.Timeout = 4000; ",
        "    $dr.UserAgent = 'Mozilla/5.0'; ",
        "    $dresp = $dr.GetResponse(); ",
        "    $dsr = New-Object System.IO.StreamReader($dresp.GetResponseStream(), [System.Text.Encoding]::UTF8); ",
        "    Write-Output '---DICT_JSON---'; ",
        "    Write-Output ($dsr.ReadToEnd() -replace '[\\r\\n]+', ' '); ",
        "    $dsr.Close(); $dresp.Close(); ",
        "  } catch {} ",
        "}"
    );
    cmd.args(["-NoProfile", "-Command", script])
        .env("VP_TR_URL", tr_url);
    if let Some(d_url) = dict_url {
        cmd.env("VP_DICT_URL", d_url);
    }

    let output = cmd.output().map_err(|e| format!("spawn error: {}", e))?;
    if !output.status.success() {
        return Err("request failed".to_string());
    }
    let body = String::from_utf8_lossy(&output.stdout);
    let (tr_json, dict_json) = match body.split_once("---DICT_JSON---") {
        Some((a, b)) => (a.trim(), Some(b.trim()).filter(|s| !s.is_empty())),
        None => (body.trim(), None),
    };
    parse_inline_lookup_response(tr_json, dict_json)
}

fn push_unique_def(out: &mut Vec<WordDefinitionEntry>, pos: String, meaning: &str, example: Option<String>) {
    let clean = meaning.trim();
    if clean.is_empty() {
        return;
    }
    if out.iter().any(|d| d.meaning.eq_ignore_ascii_case(clean)) {
        return;
    }
    out.push(WordDefinitionEntry {
        pos,
        meaning: clean.to_string(),
        example: example.map(|e| e.trim().to_string()).filter(|e| !e.is_empty()),
    });
}

/// Parse combined Google Translate (`dt=t&dt=bd&dt=md&dt=ss`) and optional
/// Free Dictionary API JSON responses into structured translation + definition data.
pub fn parse_inline_lookup_response(tr_json: &str, dict_json: Option<&str>) -> Result<InlineTranslationState, String> {
    let parsed: serde_json::Value =
        serde_json::from_str(tr_json.trim()).map_err(|_| "invalid response".to_string())?;

    let mut out = InlineTranslationState::default();

    // 1. Translation chunks (index 0)
    let mut combined = String::new();
    if let Some(sentences) = parsed.get(0).and_then(|v| v.as_array()) {
        for seg in sentences {
            if let Some(piece) = seg.get(0).and_then(|s| s.as_str()) {
                combined.push_str(piece);
            }
        }
    }
    let tr_trimmed = combined.trim();
    if !tr_trimmed.is_empty() {
        out.translated_text = Some(tr_trimmed.to_string());
    }
    out.detected_source_lang = parsed.get(2).and_then(|v| v.as_str()).map(|s| s.to_string());

    // 2. Bilingual dictionary terms (index 1: [[pos, [term, ...]], ...])
    if let Some(bd_groups) = parsed.get(1).and_then(|v| v.as_array()) {
        for grp in bd_groups {
            let pos = grp.get(0).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
            let terms: Vec<String> = grp
                .get(1)
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|t| t.as_str().map(|s| s.trim().to_string()))
                        .filter(|s| !s.is_empty())
                        .take(5)
                        .collect()
                })
                .unwrap_or_default();
            if !terms.is_empty() {
                out.bilingual_terms.push((pos, terms));
            }
        }
    }

    // 3. Free Dictionary API (IPA phonetic + crisp English meanings + examples + synonyms)
    if let Some(d_raw) = dict_json {
        if let Ok(d_val) = serde_json::from_str::<serde_json::Value>(d_raw.trim()) {
            if let Some(entry) = d_val.as_array().and_then(|arr| arr.first()) {
                out.phonetic = entry
                    .get("phonetic")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        entry
                            .get("phonetics")
                            .and_then(|v| v.as_array())
                            .and_then(|arr| {
                                arr.iter()
                                    .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                                    .map(str::trim)
                                    .find(|s| !s.is_empty())
                                    .map(|s| s.to_string())
                            })
                    });

                if let Some(meanings) = entry.get("meanings").and_then(|v| v.as_array()) {
                    for m in meanings {
                        let pos = m.get("partOfSpeech").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                        if let Some(defs) = m.get("definitions").and_then(|v| v.as_array()) {
                            for d in defs.iter().take(2) {
                                if let Some(text) = d.get("definition").and_then(|v| v.as_str()) {
                                    let ex = d.get("example").and_then(|v| v.as_str()).map(|s| s.to_string());
                                    push_unique_def(&mut out.definitions, pos.clone(), text, ex);
                                }
                            }
                        }
                        if let Some(syns) = m.get("synonyms").and_then(|v| v.as_array()) {
                            for s in syns.iter().filter_map(|v| v.as_str()) {
                                let st = s.trim().to_string();
                                if !st.is_empty() && !out.synonyms.contains(&st) && out.synonyms.len() < 8 {
                                    out.synonyms.push(st);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // 4. Google monolingual definitions (index 12: [[pos, [[meaning, id, example], ...]], ...])
    if let Some(md_groups) = parsed.get(12).and_then(|v| v.as_array()) {
        for grp in md_groups {
            let pos = grp.get(0).and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
            if let Some(defs) = grp.get(1).and_then(|v| v.as_array()) {
                for d in defs.iter().take(2) {
                    if let Some(text) = d.get(0).and_then(|v| v.as_str()) {
                        let ex = d.get(2).and_then(|v| v.as_str()).map(|s| s.to_string());
                        push_unique_def(&mut out.definitions, pos.clone(), text, ex);
                    }
                }
            }
        }
    }

    // 5. Google synonyms (index 11: [[pos, [[[syn, ...], ...]], ...]])
    if let Some(ss_groups) = parsed.get(11).and_then(|v| v.as_array()) {
        for grp in ss_groups {
            if let Some(clusters) = grp.get(1).and_then(|v| v.as_array()) {
                for cluster in clusters {
                    if let Some(syn_arr) = cluster.get(0).and_then(|v| v.as_array()) {
                        for s in syn_arr.iter().filter_map(|v| v.as_str()) {
                            let st = s.trim().to_string();
                            if !st.is_empty() && !out.synonyms.contains(&st) && out.synonyms.len() < 8 {
                                out.synonyms.push(st);
                            }
                        }
                    }
                }
            }
        }
    }

    if out.translated_text.is_none() && out.definitions.is_empty() {
        return Err("empty response".to_string());
    }
    Ok(out)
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
                sub_ass_style: None,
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
                sub_ass_style: None,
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
                sub_ass_style: None,
                config: &cfg,
            },
        );
        let pos_r = pos_opt.expect("positioned subtitle rect should exist");
        assert!((pos_r.center().x - 320.0).abs() < 25.0);
        assert!((pos_r.center().y - (32.0 + 180.0)).abs() < 25.0);
    }

    #[test]
    fn parse_inline_lookup_response_merges_definitions_phonetic_bilingual_and_synonyms() {
        let tr = r#"[
            [["awful","awful",null,null,5]],
            [["adjective",["भयानक","डरावना"],[],"awful",3]],
            "en",
            null,null,null,1,[],[],[],null,
            [["adjective",[[["terrible","dreadful"],"m1"]],"awful",3]],
            [["adjective",[["very bad or unpleasant.","m1","awful weather"]],"awful",3]]
        ]"#;
        let dict = r#"[{
            "word": "awful",
            "phonetic": "/ˈɔːfəl/",
            "meanings": [{
                "partOfSpeech": "adjective",
                "definitions": [{"definition": "Exceedingly great.", "example": "an awful lot"}],
                "synonyms": ["appalling"]
            }]
        }]"#;

        let res = parse_inline_lookup_response(tr, Some(dict)).expect("should parse");
        assert_eq!(res.translated_text.as_deref(), Some("awful"));
        assert_eq!(res.detected_source_lang.as_deref(), Some("en"));
        assert_eq!(res.phonetic.as_deref(), Some("/ˈɔːfəl/"));
        assert_eq!(res.definitions.len(), 2);
        assert_eq!(res.definitions[0].meaning, "Exceedingly great.");
        assert_eq!(res.definitions[1].meaning, "very bad or unpleasant.");
        assert_eq!(res.definitions[1].example.as_deref(), Some("awful weather"));
        assert_eq!(res.bilingual_terms[0].0, "adjective");
        assert!(res.synonyms.contains(&"appalling".to_string()));
        assert!(res.synonyms.contains(&"terrible".to_string()));
    }

    #[test]
    fn locate_subtitle_words_tracks_individual_word_hits() {
        let cfg = crate::config::AppConfig::default();
        let vr = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let loc = locate_subtitle_words(
            None,
            &SubtitleLocateParams {
                video_rect: vr,
                video_width: 1920,
                video_height: 1080,
                aspect_ratio: "auto",
                sub_text: "That girl is awful.",
                sub_ass: "",
                sub_play_res: (1920.0, 1080.0),
                sub_ass_style: None,
                config: &cfg,
            },
        );
        let words: Vec<&str> = loc.word_hits.iter().map(|w| w.clean.as_str()).collect();
        assert_eq!(words, vec!["That", "girl", "is", "awful"]);
        assert!(loc.word_hits[0].rect.max.x < loc.word_hits[3].rect.min.x);
        let hovered = find_hovered_word(&loc.word_hits, loc.word_hits[3].rect.center());
        assert_eq!(hovered.map(|w| w.clean.as_str()), Some("awful"));
    }
}
