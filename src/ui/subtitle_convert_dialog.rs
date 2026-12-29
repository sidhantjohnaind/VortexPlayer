use super::theme::VortexTheme;
use crate::engine::{MediaStats, Player};
use crate::subtitles::{load_subtitles_from_file, parse_subtitles_from_content};
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke, Vec2};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const CONVERT_TARGET_LANGUAGES: &[(&str, &str)] = &[
    ("en", "English (en)"),
    ("hi", "Hindi (hi)"),
    ("es", "Spanish (es)"),
    ("fr", "French (fr)"),
    ("de", "German (de)"),
    ("ja", "Japanese (ja)"),
    ("ko", "Korean (ko)"),
    ("zh-CN", "Chinese Simplified (zh-CN)"),
    ("ar", "Arabic (ar)"),
    ("pt", "Portuguese (pt)"),
    ("ru", "Russian (ru)"),
    ("it", "Italian (it)"),
    ("id", "Indonesian (id)"),
    ("tr", "Turkish (tr)"),
    ("srt_only", "Original Language (Format Convert Only)"),
];

const BATCH_DELIMITER: &str = "\n<<<VTX_SEG>>>\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleOutputFormat {
    Srt,
    Vtt,
    Ass,
}

impl SubtitleOutputFormat {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Ass => "ass",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Srt => "SubRip (.srt)",
            Self::Vtt => "WebVTT (.vtt)",
            Self::Ass => "SubStation Alpha (.ass)",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConvertProgress {
    pub is_running: bool,
    pub completed_cues: usize,
    pub total_cues: usize,
    pub status: String,
    pub error: Option<String>,
    pub output_path: Option<PathBuf>,
    pub preview_lines: Vec<String>,
}

pub struct PendingSubtitleLoad {
    pub path: PathBuf,
    pub as_secondary: bool,
}

pub struct SubtitleConvertDialog {
    pub is_open: bool,
    pub target_lang: String,
    pub custom_lang: String,
    pub output_format: SubtitleOutputFormat,
    pub source_file_override: Option<PathBuf>,
    pub apply_on_fly: bool,
    pub as_secondary: bool,
    pub save_next_to_media: bool,
    pub progress: Arc<Mutex<ConvertProgress>>,
    pub cancel_flag: Arc<AtomicBool>,
    pub pending_apply: Option<PendingSubtitleLoad>,
    auto_applied_path: Option<PathBuf>,
}

impl Default for SubtitleConvertDialog {
    fn default() -> Self {
        Self {
            is_open: false,
            target_lang: "en".to_string(),
            custom_lang: String::new(),
            output_format: SubtitleOutputFormat::Srt,
            source_file_override: None,
            apply_on_fly: true,
            as_secondary: false,
            save_next_to_media: true,
            progress: Arc::new(Mutex::new(ConvertProgress::default())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            pending_apply: None,
            auto_applied_path: None,
        }
    }
}

impl SubtitleConvertDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn format_srt_timestamp(seconds: f64) -> String {
        let total_ms = (seconds.max(0.0) * 1000.0).round() as u64;
        let hours = total_ms / 3_600_000;
        let minutes = (total_ms % 3_600_000) / 60_000;
        let secs = (total_ms % 60_000) / 1000;
        let ms = total_ms % 1000;
        format!("{:02}:{:02}:{:02},{:03}", hours, minutes, secs, ms)
    }

    pub fn format_vtt_timestamp(seconds: f64) -> String {
        let total_ms = (seconds.max(0.0) * 1000.0).round() as u64;
        let hours = total_ms / 3_600_000;
        let minutes = (total_ms % 3_600_000) / 60_000;
        let secs = (total_ms % 60_000) / 1000;
        let ms = total_ms % 1000;
        format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, secs, ms)
    }

    pub fn format_ass_timestamp(seconds: f64) -> String {
        let total_cs = (seconds.max(0.0) * 100.0).round() as u64;
        let hours = total_cs / 360_000;
        let minutes = (total_cs % 360_000) / 6_000;
        let secs = (total_cs % 6_000) / 100;
        let cs = total_cs % 100;
        format!("{}:{:02}:{:02}.{:02}", hours, minutes, secs, cs)
    }

    pub fn serialize_cues_to_srt(cues: &[(f64, f64, String)]) -> String {
        let mut out = String::with_capacity(cues.len() * 64);
        for (idx, (start, end, text)) in cues.iter().enumerate() {
            let safe_end = if *end <= *start { *start + 2.0 } else { *end };
            out.push_str(&format!(
                "{}\n{} --> {}\n{}\n\n",
                idx + 1,
                Self::format_srt_timestamp(*start),
                Self::format_srt_timestamp(safe_end),
                text.trim()
            ));
        }
        out
    }

    pub fn serialize_cues_to_vtt(cues: &[(f64, f64, String)]) -> String {
        let mut out = String::with_capacity(cues.len() * 64 + 16);
        out.push_str("WEBVTT\n\n");
        for (start, end, text) in cues {
            let safe_end = if *end <= *start { *start + 2.0 } else { *end };
            out.push_str(&format!(
                "{} --> {}\n{}\n\n",
                Self::format_vtt_timestamp(*start),
                Self::format_vtt_timestamp(safe_end),
                text.trim()
            ));
        }
        out
    }

    pub fn serialize_cues_to_ass(cues: &[(f64, f64, String)]) -> String {
        let mut out = String::with_capacity(cues.len() * 80 + 512);
        out.push_str("[Script Info]\nScriptType: v4.00+\nPlayResX: 1920\nPlayResY: 1080\nWrapStyle: 0\n\n");
        out.push_str("[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n");
        out.push_str("Style: Default,Segoe UI,54,&H00FFFFFF,&H000000FF,&H00101218,&H80000000,0,0,0,0,100,100,0,0,1,2.4,1.0,2,40,40,42,1\n\n");
        out.push_str("[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n");
        for (start, end, text) in cues {
            let safe_end = if *end <= *start { *start + 2.0 } else { *end };
            let ass_text = text.trim().replace('\n', r"\N");
            out.push_str(&format!(
                "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
                Self::format_ass_timestamp(*start),
                Self::format_ass_timestamp(safe_end),
                ass_text
            ));
        }
        out
    }

    /// Split leading ASS override blocks (`{\an8\pos(...)}`) from dialogue text so
    /// tags are preserved verbatim when translating/rebuilding ASS cues.
    pub fn split_leading_ass_tags(raw: &str) -> (&str, &str) {
        let mut idx = 0;
        let bytes = raw.as_bytes();
        while idx < bytes.len() {
            while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                idx += 1;
            }
            if idx < bytes.len() && bytes[idx] == b'{' {
                if let Some(rel_end) = raw[idx..].find('}') {
                    idx += rel_end + 1;
                    continue;
                }
            }
            break;
        }
        (&raw[..idx], raw[idx..].trim())
    }

    /// Extract spoken `(start, end, clean_text)` cues from an `.ass`/`.ssa` document
    /// in exact `Dialogue:` file order, skipping vector drawings (`{\p1}`) or empty cues.
    /// Returns `(cues, dialogue_has_text_mask)` so `rewrite_ass_with_translated_cues` maps 1-to-1.
    pub fn extract_ass_dialogue_cues(raw_ass: &str) -> (Vec<(f64, f64, String)>, Vec<bool>) {
        let mut cues = Vec::new();
        let mut mask = Vec::new();
        for line in raw_ass.lines() {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("Dialogue:") {
                let parts: Vec<&str> = rest.splitn(10, ',').collect();
                if parts.len() == 10 {
                    let start = crate::subtitles::parse_timestamp_ass(parts[1]).unwrap_or(0.0);
                    let end = crate::subtitles::parse_timestamp_ass(parts[2]).unwrap_or(start + 3.0);
                    let raw_text = parts[9];
                    let clean = crate::subtitles::SubtitleDownloader::strip_subtitle_tags(raw_text)
                        .replace(r"\N", " ")
                        .replace(r"\n", " ")
                        .replace('\n', " ")
                        .trim()
                        .to_string();
                    if clean.is_empty() || raw_text.contains(r"\p1") {
                        mask.push(false);
                    } else {
                        mask.push(true);
                        cues.push((start, end, clean));
                    }
                } else {
                    mask.push(false);
                }
            }
        }
        (cues, mask)
    }

    /// Rebuild an existing `.ass`/`.ssa` document replacing each translatable `Dialogue:`
    /// line's spoken text while keeping `[Script Info]`, `[V4+ Styles]`, timestamps, drawings,
    /// and leading `{...}` override tags intact in exact 1-to-1 order.
    pub fn rewrite_ass_with_translated_cues(
        raw_ass: &str,
        translated: &[String],
        mask: &[bool],
    ) -> String {
        let mut out = String::with_capacity(raw_ass.len() + 256);
        let mut dlg_idx = 0usize;
        let mut cue_idx = 0usize;
        for line in raw_ass.lines() {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("Dialogue:") {
                let is_translatable = mask.get(dlg_idx).copied().unwrap_or(true);
                dlg_idx += 1;
                if is_translatable {
                    let parts: Vec<&str> = rest.splitn(10, ',').collect();
                    if parts.len() == 10 {
                        let raw_text = parts[9];
                        let (tag_prefix, _) = Self::split_leading_ass_tags(raw_text);
                        if let Some(tr) = translated.get(cue_idx) {
                            cue_idx += 1;
                            let ass_body = tr.trim().replace('\n', r"\N");
                            out.push_str("Dialogue:");
                            for field in &parts[..9] {
                                out.push_str(field);
                                out.push(',');
                            }
                            out.push_str(tag_prefix);
                            out.push_str(&ass_body);
                            out.push('\n');
                            continue;
                        }
                    }
                }
            }
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    pub fn build_convert_output_path(
        media_path: Option<&Path>,
        source_file: Option<&Path>,
        target_lang: &str,
        output_format: SubtitleOutputFormat,
        save_next_to_media: bool,
    ) -> PathBuf {
        let tag = if target_lang == "srt_only" {
            "converted".to_string()
        } else {
            target_lang
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect()
        };
        let safe_tag = if tag.is_empty() { "sub".to_string() } else { tag };
        let ext = output_format.ext();

        if save_next_to_media {
            if let Some(base) = media_path.or(source_file) {
                if let (Some(parent), Some(stem)) = (base.parent(), base.file_stem()) {
                    return parent.join(format!("{}.{}.{}", stem.to_string_lossy(), safe_tag, ext));
                }
            }
        }
        let stem = media_path
            .or(source_file)
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "vortex_sub".to_string());
        std::env::temp_dir().join(format!("{}.{}.{}", stem, safe_tag, ext))
    }

    pub fn parse_gtx_translation_text(json_str: &str) -> Result<String, String> {
        let val: serde_json::Value =
            serde_json::from_str(json_str).map_err(|e| format!("Invalid translation JSON: {}", e))?;
        let mut translated = String::new();
        if let Some(outer) = val.get(0).and_then(|v| v.as_array()) {
            for seg in outer {
                if let Some(part) = seg.get(0).and_then(|v| v.as_str()) {
                    translated.push_str(part);
                }
            }
        }
        if translated.is_empty() {
            Err("Empty translation response".to_string())
        } else {
            Ok(translated)
        }
    }

    fn translate_chunk_via_curl(text: &str, target_lang: &str) -> Result<String, String> {
        let encoded_tl = crate::ui::subtitle_lookup_dialog::url_encode(target_lang);
        let encoded_q = crate::ui::subtitle_lookup_dialog::url_encode(text);
        let url = format!(
            "https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl={}&dt=t&q={}",
            encoded_tl, encoded_q
        );
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(15)))
            .build()
            .into();
        let resp = agent
            .get(&url)
            .header("User-Agent", "Mozilla/5.0")
            .call()
            .map_err(|e| format!("Translation request failed: {}", e))?;
        let body = resp
            .into_body()
            .read_to_string()
            .map_err(|e| format!("Failed to read translation response: {}", e))?;
        Self::parse_gtx_translation_text(&body)
    }

    pub(crate) fn translate_batch(cues: &[(f64, f64, String)], target_lang: &str) -> Result<Vec<String>, String> {
        if cues.len() == 1 {
            return Ok(vec![Self::translate_chunk_via_curl(&cues[0].2, target_lang)?]);
        }

        let joined = cues
            .iter()
            .map(|(_, _, t)| t.replace('\n', " "))
            .collect::<Vec<_>>()
            .join(BATCH_DELIMITER);

        if let Ok(translated) = Self::translate_chunk_via_curl(&joined, target_lang) {
            let parts: Vec<String> = translated
                .split("<<<VTX_SEG>>>")
                .map(|s| s.trim().to_string())
                .collect();
            if parts.len() == cues.len() {
                return Ok(parts);
            }
        }

        let mut out = Vec::with_capacity(cues.len());
        for (_, _, text) in cues {
            out.push(Self::translate_chunk_via_curl(text, target_lang)?);
        }
        Ok(out)
    }

    fn start_conversion(
        &mut self,
        ctx: &egui::Context,
        media_path: Option<PathBuf>,
        stats: &MediaStats,
        explorer_cues: Vec<(f64, f64, String)>,
    ) {
        let effective_lang = if !self.custom_lang.trim().is_empty() {
            self.custom_lang.trim().to_string()
        } else {
            self.target_lang.clone()
        };

        let output_format = self.output_format;
        let source_override = self.source_file_override.clone();
        let save_next = self.save_next_to_media;
        let selected_track = stats.subtitle_tracks.iter().find(|t| t.is_selected);
        let selected_external_path = selected_track
            .filter(|t| t.is_external && !t.external_filename.is_empty())
            .map(|t| PathBuf::from(&t.external_filename));
        let selected_sub_idx = stats
            .subtitle_tracks
            .iter()
            .filter(|t| !t.is_external)
            .position(|t| t.is_selected)
            .unwrap_or(0);
        let has_selected_sub = selected_track.is_some();

        self.cancel_flag.store(false, Ordering::SeqCst);
        self.auto_applied_path = None;
        {
            let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
            p.is_running = true;
            p.completed_cues = 0;
            p.total_cues = 0;
            p.status = "Preparing subtitle cues...".to_string();
            p.error = None;
            p.output_path = None;
            p.preview_lines.clear();
        }

        let progress_arc = Arc::clone(&self.progress);
        let cancel_arc = Arc::clone(&self.cancel_flag);
        let egui_ctx = ctx.clone();

        std::thread::spawn(move || {
            let mut raw_ass_source: Option<(String, Vec<bool>)> = None;

            let cues: Vec<(f64, f64, String)> = if let Some(ref src) = source_override {
                let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                if (ext == "ass" || ext == "ssa") && output_format == SubtitleOutputFormat::Ass {
                    if let Ok(raw) = std::fs::read_to_string(src) {
                        let (ass_cues, mask) = Self::extract_ass_dialogue_cues(&raw);
                        if !ass_cues.is_empty() {
                            raw_ass_source = Some((raw, mask));
                            ass_cues
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    }
                } else {
                    match load_subtitles_from_file(src) {
                        Ok(c) => c,
                        Err(e) => {
                            let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                            p.is_running = false;
                            p.error = Some(format!("Failed to read subtitle file: {}", e));
                            egui_ctx.request_repaint();
                            return;
                        }
                    }
                }
            } else if let Some(ref ext_src) = selected_external_path.filter(|p| p.is_file()) {
                match load_subtitles_from_file(ext_src) {
                    Ok(c) => c,
                    Err(e) => {
                        let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                        p.is_running = false;
                        p.error = Some(format!("Failed to read external subtitle file: {}", e));
                        egui_ctx.request_repaint();
                        return;
                    }
                }
            } else if has_selected_sub && media_path.as_ref().map_or(false, |m| m.is_file()) {
                let mpath = media_path.as_ref().unwrap();
                let extract_ext = if output_format == SubtitleOutputFormat::Ass { "ass" } else { "srt" };
                let run_ns = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let tmp_extract = std::env::temp_dir().join(format!(
                    "vortex_extract_source_{}_{}.{}",
                    std::process::id(),
                    run_ns,
                    extract_ext
                ));
                let map_arg = format!("0:s:{}", selected_sub_idx);
                if let Ok(mut p) = progress_arc.lock() {
                    p.status = "Extracting active subtitle track...".to_string();
                }
                egui_ctx.request_repaint();

                let ff_res = crate::platform::silent_command("ffmpeg")
                    .args([
                        "-y",
                        "-i",
                        &mpath.to_string_lossy(),
                        "-map",
                        &map_arg,
                        "-f",
                        extract_ext,
                        &tmp_extract.to_string_lossy(),
                    ])
                    .output();

                let extracted = ff_res
                    .ok()
                    .filter(|o| o.status.success())
                    .and_then(|_| {
                        if extract_ext == "ass" {
                            if let Ok(raw) = std::fs::read_to_string(&tmp_extract) {
                                let (ass_cues, mask) = Self::extract_ass_dialogue_cues(&raw);
                                if !ass_cues.is_empty() {
                                    raw_ass_source = Some((raw, mask));
                                    return Some(ass_cues);
                                }
                            }
                            None
                        } else {
                            load_subtitles_from_file(&tmp_extract).ok()
                        }
                    })
                    .unwrap_or_default();

                if !extracted.is_empty() {
                    extracted
                } else if !explorer_cues.is_empty() {
                    raw_ass_source = None;
                    explorer_cues
                } else {
                    let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                    p.is_running = false;
                    p.error = Some("Could not extract embedded subtitle track (or track is image-based PGS/VobSub). Try browsing an .srt/.ass/.vtt file.".to_string());
                    egui_ctx.request_repaint();
                    return;
                }
            } else if !explorer_cues.is_empty() {
                explorer_cues
            } else {
                Vec::new()
            };

            if cues.is_empty() {
                let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                p.is_running = false;
                p.error = Some("No subtitle cues found. Load a subtitle or pick a file with Browse...".to_string());
                egui_ctx.request_repaint();
                return;
            }

            let total = cues.len();
            {
                let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                p.total_cues = total;
                p.status = if effective_lang == "srt_only" {
                    format!("Converting {} cues to .{}...", total, output_format.ext())
                } else {
                    format!("Translating {} cues to '{}' (.{})...", total, effective_lang, output_format.ext())
                };
            }
            egui_ctx.request_repaint();

            let mut converted: Vec<(f64, f64, String)> = Vec::with_capacity(total);

            if effective_lang == "srt_only" {
                converted = cues;
                let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                p.completed_cues = total;
            } else {
                let mut i = 0;
                while i < total {
                    if cancel_arc.load(Ordering::SeqCst) {
                        let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                        p.is_running = false;
                        p.status = "Cancelled.".to_string();
                        egui_ctx.request_repaint();
                        return;
                    }

                    let mut end = i;
                    let mut char_budget = 0usize;
                    while end < total && (end - i) < 18 {
                        let len = cues[end].2.len() + BATCH_DELIMITER.len();
                        if end > i && char_budget + len > 1400 {
                            break;
                        }
                        char_budget += len;
                        end += 1;
                    }

                    let chunk = &cues[i..end];
                    match Self::translate_batch(chunk, &effective_lang) {
                        Ok(translated_texts) => {
                            for (idx, (s, e, _)) in chunk.iter().enumerate() {
                                let txt = translated_texts
                                    .get(idx)
                                    .cloned()
                                    .unwrap_or_else(|| chunk[idx].2.clone());
                                converted.push((*s, *e, txt));
                            }
                        }
                        Err(err) => {
                            let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                            p.is_running = false;
                            p.error = Some(err);
                            egui_ctx.request_repaint();
                            return;
                        }
                    }

                    i = end;
                    if let Ok(mut p) = progress_arc.lock() {
                        p.completed_cues = i;
                        p.status = format!("Translated {} / {} cues...", i, total);
                    }
                    egui_ctx.request_repaint();
                }
            }

            let serialized = match output_format {
                SubtitleOutputFormat::Srt => Self::serialize_cues_to_srt(&converted),
                SubtitleOutputFormat::Vtt => Self::serialize_cues_to_vtt(&converted),
                SubtitleOutputFormat::Ass => {
                    if let Some((ref raw_ass, ref mask)) = raw_ass_source {
                        let texts: Vec<String> = converted.iter().map(|(_, _, t)| t.clone()).collect();
                        Self::rewrite_ass_with_translated_cues(raw_ass, &texts, mask)
                    } else {
                        Self::serialize_cues_to_ass(&converted)
                    }
                }
            };

            let out_path = Self::build_convert_output_path(
                media_path.as_deref(),
                source_override.as_deref(),
                &effective_lang,
                output_format,
                save_next,
            );

            match std::fs::write(&out_path, serialized.as_bytes()) {
                Ok(()) => {
                    let preview: Vec<String> = converted
                        .iter()
                        .take(4)
                        .map(|(s, _, t)| format!("[{}] {}", Self::format_srt_timestamp(*s), t))
                        .collect();
                    let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                    p.is_running = false;
                    p.completed_cues = total;
                    p.output_path = Some(out_path);
                    p.preview_lines = preview;
                    p.status = format!("✓ Ready ({} cues, .{})", total, output_format.ext());
                }
                Err(e) => {
                    let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                    p.is_running = false;
                    p.error = Some(format!("Failed to write .{} file: {}", output_format.ext(), e));
                }
            }
            egui_ctx.request_repaint();
        });
    }

    pub fn render(
        &mut self,
        ctx: &egui::Context,
        media_path: Option<&Path>,
        stats: &MediaStats,
        explorer_cues: &[(f64, f64, String)],
        _player: Option<&Player>,
    ) -> Option<egui::Rect> {
        if !self.is_open {
            return None;
        }

        let prog_snapshot = self.progress.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if !prog_snapshot.is_running {
            if let Some(ref out_path) = prog_snapshot.output_path {
                if self.apply_on_fly && self.auto_applied_path.as_ref() != Some(out_path) {
                    self.auto_applied_path = Some(out_path.clone());
                    self.pending_apply = Some(PendingSubtitleLoad {
                        path: out_path.clone(),
                        as_secondary: self.as_secondary,
                    });
                }
            }
        }

        let skin = VortexTheme::current_skin();
        let mut open = self.is_open;
        let mut close_clicked = false;
        let mut start_clicked = false;
        let mut save_as_clicked = false;
        let mut load_now_clicked = false;

        let rect = crate::ui::native_window::show_native_window(
            ctx,
            "vortex_subtitle_convert_window",
            "Convert / Translate Whole Subtitle",
            Vec2::new(570.0, 470.0),
            false,
            &mut open,
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);

                // Source info card
                egui::Frame::new()
                    .fill(skin.bg_panel)
                    .stroke(Stroke::new(1.0, skin.border_dark))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.label(RichText::new("Source Subtitle").size(12.0).strong().color(skin.text_primary));
                        let src_desc = if let Some(ref f) = self.source_file_override {
                            format!("File: {}", f.file_name().unwrap_or_default().to_string_lossy())
                        } else if let Some(active) = stats.subtitle_tracks.iter().find(|t| t.is_selected) {
                            format!("Active Track: {}", active.title)
                        } else if !explorer_cues.is_empty() {
                            format!("Loaded Subtitle Cues ({} lines)", explorer_cues.len())
                        } else {
                            "No active text subtitle detected — browse an .srt/.ass/.vtt/.smi file".to_string()
                        };
                        ui.label(RichText::new(src_desc).size(11.0).color(skin.text_secondary));
                        ui.horizontal(|ui| {
                            if ui.button("Browse Subtitle File...").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Subtitles", &["srt", "ass", "ssa", "vtt", "smi"])
                                    .pick_file()
                                {
                                    self.source_file_override = Some(path);
                                }
                            }
                            if self.source_file_override.is_some() && ui.button("Use Active Track").clicked() {
                                self.source_file_override = None;
                            }
                        });
                    });

                // Target language, format & options
                egui::Frame::new()
                    .fill(skin.bg_panel)
                    .stroke(Stroke::new(1.0, skin.border_dark))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.label(RichText::new("Target Language & Output Format").size(12.0).strong().color(skin.text_primary));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Convert To:").color(skin.text_secondary));
                            let cur_label = CONVERT_TARGET_LANGUAGES
                                .iter()
                                .find(|(c, _)| *c == self.target_lang)
                                .map(|(_, l)| *l)
                                .unwrap_or(&self.target_lang);
                            egui::ComboBox::from_id_salt("sub_convert_target_lang")
                                .selected_text(cur_label)
                                .width(230.0)
                                .show_ui(ui, |ui| {
                                    for (code, label) in CONVERT_TARGET_LANGUAGES {
                                        ui.selectable_value(&mut self.target_lang, (*code).to_string(), *label);
                                    }
                                });
                            ui.label(RichText::new("or ISO:").size(10.5).color(skin.text_muted));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.custom_lang)
                                    .hint_text("e.g. nl, pl")
                                    .desired_width(68.0),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Output Format:").color(skin.text_secondary));
                            egui::ComboBox::from_id_salt("sub_convert_output_fmt")
                                .selected_text(self.output_format.label())
                                .width(200.0)
                                .show_ui(ui, |ui| {
                                    for fmt in [
                                        SubtitleOutputFormat::Srt,
                                        SubtitleOutputFormat::Vtt,
                                        SubtitleOutputFormat::Ass,
                                    ] {
                                        ui.selectable_value(&mut self.output_format, fmt, fmt.label());
                                    }
                                });
                        });

                        ui.checkbox(&mut self.apply_on_fly, "Apply immediately to video on the fly");
                        ui.checkbox(&mut self.as_secondary, "Load as Secondary Subtitle (keep original visible)");
                        ui.checkbox(
                            &mut self.save_next_to_media,
                            format!("Save converted .{} alongside video file", self.output_format.ext()),
                        );
                    });

                // Progress / Status
                egui::Frame::new()
                    .fill(skin.bg_panel)
                    .stroke(Stroke::new(1.0, skin.border_dark))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        if prog_snapshot.total_cues > 0 {
                            let frac = (prog_snapshot.completed_cues as f32 / prog_snapshot.total_cues as f32).clamp(0.0, 1.0);
                            ui.add(egui::ProgressBar::new(frac).show_percentage());
                        }
                        if let Some(ref err) = prog_snapshot.error {
                            ui.label(RichText::new(err).size(11.0).color(Color32::from_rgb(240, 95, 95)));
                        } else if !prog_snapshot.status.is_empty() {
                            ui.label(RichText::new(&prog_snapshot.status).size(11.0).color(skin.accent_primary));
                        } else {
                            ui.label(
                                RichText::new(format!(
                                    "Ready to convert whole subtitle track into synced .{}.",
                                    self.output_format.ext()
                                ))
                                .size(11.0)
                                .color(skin.text_muted),
                            );
                        }

                        if !prog_snapshot.preview_lines.is_empty() {
                            ui.separator();
                            for line in &prog_snapshot.preview_lines {
                                VortexTheme::ensure_cjk_fonts_for_text(ui.ctx(), line);
                                ui.label(RichText::new(line).size(10.5).color(skin.text_secondary));
                            }
                        }
                    });

                // Action buttons
                ui.horizontal(|ui| {
                    if prog_snapshot.is_running {
                        if ui.button("Cancel").clicked() {
                            self.cancel_flag.store(true, Ordering::SeqCst);
                        }
                    } else {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("Convert & Load on the Fly").strong().color(Color32::WHITE))
                                    .fill(skin.accent_primary),
                            )
                            .clicked()
                        {
                            start_clicked = true;
                        }
                        if prog_snapshot.output_path.is_some() {
                            if ui.button("Reload Track").clicked() {
                                load_now_clicked = true;
                            }
                            if ui.button("Save As...").clicked() {
                                save_as_clicked = true;
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            close_clicked = true;
                        }
                    });
                });
            },
        );

        self.is_open = open && !close_clicked;

        if start_clicked {
            self.start_conversion(
                ctx,
                media_path.map(|p| p.to_path_buf()),
                stats,
                explorer_cues.to_vec(),
            );
        }
        if load_now_clicked {
            if let Some(ref p) = prog_snapshot.output_path {
                self.pending_apply = Some(PendingSubtitleLoad {
                    path: p.clone(),
                    as_secondary: self.as_secondary,
                });
            }
        }
        if save_as_clicked {
            if let Some(ref src_out) = prog_snapshot.output_path {
                let ext = src_out.extension().and_then(|e| e.to_str()).unwrap_or("srt");
                if let Some(dest) = rfd::FileDialog::new()
                    .add_filter("Subtitle File", &[ext, "srt", "vtt", "ass"])
                    .set_file_name(format!("converted.{}", ext))
                    .save_file()
                {
                    if let Err(e) = std::fs::copy(src_out, dest) {
                        let mut p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
                        p.error = Some(format!("Failed to save subtitle file: {}", e));
                    }
                }
            }
        }

        let _ = parse_subtitles_from_content;

        rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt_timestamp_and_serialization_preserve_order_and_formatting() {
        let cues = vec![
            (1.25, 3.5, "Hello world".to_string()),
            (65.0, 65.0, "Fallback duration".to_string()),
        ];
        let srt = SubtitleConvertDialog::serialize_cues_to_srt(&cues);
        assert!(srt.contains("1\n00:00:01,250 --> 00:00:03,500\nHello world\n\n"));
        assert!(srt.contains("2\n00:01:05,000 --> 00:01:07,000\nFallback duration\n\n"));
    }

    #[test]
    fn vtt_and_ass_serialization_produce_valid_headers_and_cues() {
        let cues = vec![(1.5, 4.0, "Line one\nLine two".to_string())];
        let vtt = SubtitleConvertDialog::serialize_cues_to_vtt(&cues);
        assert!(vtt.starts_with("WEBVTT\n\n"));
        assert!(vtt.contains("00:00:01.500 --> 00:00:04.000\nLine one\nLine two"));

        let ass = SubtitleConvertDialog::serialize_cues_to_ass(&cues);
        assert!(ass.contains("[Script Info]"));
        assert!(ass.contains("[V4+ Styles]"));
        assert!(ass.contains("Dialogue: 0,0:00:01.50,0:00:04.00,Default,,0,0,0,,Line one\\NLine two"));
    }

    #[test]
    fn ass_rewrite_preserves_styles_drawings_and_leading_override_tags() {
        let raw = "[Script Info]\nTitle: Test\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:05.00,0:00:06.00,Signs,,0,0,0,,{\\p1}m 0 0 l 10 10{\\p0}\nDialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,{\\an8\\pos(960,80)}Hello world\n";
        let (cues, mask) = SubtitleConvertDialog::extract_ass_dialogue_cues(raw);
        assert_eq!(cues.len(), 1);
        assert_eq!(mask, vec![false, true]);
        let out = SubtitleConvertDialog::rewrite_ass_with_translated_cues(
            raw,
            &["नमस्ते दुनिया".to_string()],
            &mask,
        );
        assert!(out.contains("Title: Test"));
        assert!(out.contains("{\\p1}m 0 0 l 10 10{\\p0}"));
        assert!(out.contains("Dialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,{\\an8\\pos(960,80)}नमस्ते दुनिया"));
    }

    #[test]
    fn gtx_json_parser_concatenates_segments() {
        let raw = r#"[[["Hola ","Hello ",null,null,1],["mundo","world",null,null,1]],null,"en"]"#;
        let parsed = SubtitleConvertDialog::parse_gtx_translation_text(raw).unwrap();
        assert_eq!(parsed, "Hola mundo");
    }

    #[test]
    fn output_path_uses_media_stem_lang_tag_and_format() {
        let out = SubtitleConvertDialog::build_convert_output_path(
            Some(Path::new("C:/Videos/Anime.mkv")),
            None,
            "hi",
            SubtitleOutputFormat::Ass,
            true,
        );
        assert_eq!(out, PathBuf::from("C:/Videos/Anime.hi.ass"));
    }
}
