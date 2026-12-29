use super::subtitle_convert_dialog::{CONVERT_TARGET_LANGUAGES, SubtitleConvertDialog};
use super::theme::VortexTheme;
use crate::engine::{MediaStats, Player};
use crate::subtitles::{load_subtitles_from_file, parse_subtitles_from_content};
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke, Vec2};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const BATCH_DELIMITER: &str = "\n<<<VTX_SEG>>>\n";

pub const SOURCE_LANGUAGES: &[(&str, &str)] = &[
    ("auto", "Auto-Detect"),
    ("ja", "Japanese (ja)"),
    ("en", "English (en)"),
    ("ko", "Korean (ko)"),
    ("zh", "Chinese (zh)"),
    ("hi", "Hindi (hi)"),
    ("es", "Spanish (es)"),
    ("fr", "French (fr)"),
    ("de", "German (de)"),
    ("pt", "Portuguese (pt)"),
    ("ru", "Russian (ru)"),
    ("it", "Italian (it)"),
    ("ar", "Arabic (ar)"),
    ("id", "Indonesian (id)"),
    ("tr", "Turkish (tr)"),
];

pub const NEURAL_VOICES: &[(&str, &str, &str)] = &[
    ("en", "en-US-AndrewNeural", "English (US) - Andrew (Natural Male)"),
    ("en", "en-US-AvaNeural", "English (US) - Ava (Natural Female)"),
    ("en", "en-US-BrianNeural", "English (US) - Brian (Warm Male)"),
    ("en", "en-US-EmmaNeural", "English (US) - Emma (Warm Female)"),
    ("en", "en-GB-RyanNeural", "English (UK) - Ryan (Male)"),
    ("en", "en-GB-SoniaNeural", "English (UK) - Sonia (Female)"),
    ("hi", "hi-IN-MadhurNeural", "Hindi - Madhur (Male)"),
    ("hi", "hi-IN-SwaraNeural", "Hindi - Swara (Female)"),
    ("ja", "ja-JP-KeitaNeural", "Japanese - Keita (Male)"),
    ("ja", "ja-JP-NanamiNeural", "Japanese - Nanami (Female)"),
    ("es", "es-ES-AlvaroNeural", "Spanish - Alvaro (Male)"),
    ("es", "es-ES-ElviraNeural", "Spanish - Elvira (Female)"),
    ("fr", "fr-FR-HenriNeural", "French - Henri (Male)"),
    ("fr", "fr-FR-DeniseNeural", "French - Denise (Female)"),
    ("de", "de-DE-KillianNeural", "German - Killian (Male)"),
    ("de", "de-DE-KatjaNeural", "German - Katja (Female)"),
    ("ko", "ko-KR-InJoonNeural", "Korean - InJoon (Male)"),
    ("ko", "ko-KR-SunHiNeural", "Korean - SunHi (Female)"),
    ("zh-CN", "zh-CN-YunxiNeural", "Chinese - Yunxi (Male)"),
    ("zh-CN", "zh-CN-XiaoxiaoNeural", "Chinese - Xiaoxiao (Female)"),
    ("pt", "pt-BR-AntonioNeural", "Portuguese - Antonio (Male)"),
    ("pt", "pt-BR-FranciscaNeural", "Portuguese - Francisca (Female)"),
    ("ru", "ru-RU-DmitryNeural", "Russian - Dmitry (Male)"),
    ("ru", "ru-RU-SvetlanaNeural", "Russian - Svetlana (Female)"),
    ("it", "it-IT-DiegoNeural", "Italian - Diego (Male)"),
    ("ar", "ar-SA-HamedNeural", "Arabic - Hamed (Male)"),
    ("id", "id-ID-ArdiNeural", "Indonesian - Ardi (Male)"),
    ("tr", "tr-TR-AhmetNeural", "Turkish - Ahmet (Male)"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DubTab {
    VideoPipeline,
    TextToAudio,
    Models,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SttEngine {
    AutoLocalWhisper,
    CloudWhisperApi,
    UseExistingSubtitles,
}

impl SttEngine {
    pub fn label(self) -> &'static str {
        match self {
            Self::AutoLocalWhisper => "Local Whisper (whisper-cli / Python whisper)",
            Self::CloudWhisperApi => "Cloud Whisper API (Groq / OpenAI)",
            Self::UseExistingSubtitles => "Use Existing / Loaded Subtitle File",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudSttProvider {
    Groq,
    OpenAI,
    Custom,
}

impl CloudSttProvider {
    pub fn label(self) -> &'static str {
        match self {
            Self::Groq => "Groq (whisper-large-v3-turbo)",
            Self::OpenAI => "OpenAI (whisper-1)",
            Self::Custom => "Custom OpenAI-Compatible Endpoint",
        }
    }

    pub fn default_endpoint(self) -> &'static str {
        match self {
            Self::Groq => "https://api.groq.com/openai/v1/audio/transcriptions",
            Self::OpenAI => "https://api.openai.com/v1/audio/transcriptions",
            Self::Custom => "http://127.0.0.1:8000/v1/audio/transcriptions",
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            Self::Groq => "whisper-large-v3-turbo",
            Self::OpenAI => "whisper-1",
            Self::Custom => "whisper-1",
        }
    }
}

pub const KOKORO_VOICES: &[(&str, &str)] = &[
    ("af_heart", "American Female - Heart (af_heart)"),
    ("af_bella", "American Female - Bella (af_bella)"),
    ("af_nicole", "American Female - Nicole (af_nicole)"),
    ("af_sky", "American Female - Sky (af_sky)"),
    ("am_adam", "American Male - Adam (am_adam)"),
    ("am_michael", "American Male - Michael (am_michael)"),
    ("bf_emma", "British Female - Emma (bf_emma)"),
    ("bm_george", "British Male - George (bm_george)"),
    ("jf_alpha", "Japanese Female - Alpha (jf_alpha)"),
    ("jm_kumo", "Japanese Male - Kumo (jm_kumo)"),
    ("hf_alpha", "Hindi Female - Alpha (hf_alpha)"),
    ("hm_omega", "Hindi Male - Omega (hm_omega)"),
    ("ef_dora", "Spanish Female - Dora (ef_dora)"),
    ("ff_siwis", "French Female - Siwis (ff_siwis)"),
    ("zf_xiaoxiao", "Chinese Female - Xiaoxiao (zf_xiaoxiao)"),
    ("zm_yunxi", "Chinese Male - Yunxi (zm_yunxi)"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranslationEngine {
    GoogleTranslateOnline,
    OfflineWhisperToEnglish,
    OfflineOllamaLlm,
}

impl TranslationEngine {
    pub fn label(self) -> &'static str {
        match self {
            Self::GoogleTranslateOnline => "Google Translate (Online, Any Language)",
            Self::OfflineWhisperToEnglish => "Offline Whisper Translate (Any → English, No Internet)",
            Self::OfflineOllamaLlm => "Offline Local LLM (Ollama / LM Studio)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VocalSeparationMode {
    DuckWholeAudio,
    CenterVocalCancel,
    DemucsCli,
}

impl VocalSeparationMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::DuckWholeAudio => "Duck Whole Original Audio",
            Self::CenterVocalCancel => "Built-in Center Vocal Reducer (Keep Stereo Music/SFX)",
            Self::DemucsCli => "Demucs Stem Separator (Strip Vocals, Keep Music/SFX)",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ModelDownloadState {
    pub is_downloading: bool,
    pub progress_frac: f32,
    pub status: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatterboxVariant {
    Standard,
    Turbo,
    Nano,
}

impl ChatterboxVariant {
    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard (Chatterbox 500M)",
            Self::Turbo => "Turbo (Chatterbox-Turbo 350M, Fast)",
            Self::Nano => "Nano (Chatterbox-Nano, Lightweight)",
        }
    }

    pub fn model_id(self) -> &'static str {
        match self {
            Self::Standard => "chatterbox",
            Self::Turbo => "chatterbox-turbo",
            Self::Nano => "chatterbox-nano",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TtsEngine {
    EdgeNeural,
    Kokoro82M,
    Chatterbox,
    WindowsSapi,
}

impl TtsEngine {
    pub fn label(self) -> &'static str {
        match self {
            Self::EdgeNeural => "Built-in Rust Neural AI Voices (OS-Independent)",
            Self::Kokoro82M => "Kokoro-82M (Local AI / FastAPI Server)",
            Self::Chatterbox => "Chatterbox TTS (Expressive / Voice Clone)",
            Self::WindowsSapi => "Windows Offline SAPI5 (Fallback)",
        }
    }

    pub fn output_ext(self) -> &'static str {
        match self {
            Self::EdgeNeural => "mp3",
            Self::Kokoro82M | Self::Chatterbox | Self::WindowsSapi => "wav",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DetectedTools {
    pub scanned: bool,
    pub python_exe: Option<PathBuf>,
    pub whisper_cli_exe: Option<PathBuf>,
    pub whisper_py_exe: Option<PathBuf>,
    pub has_faster_whisper: bool,
    pub has_openai_whisper: bool,
    pub has_kokoro_onnx: bool,
    pub demucs_exe: Option<PathBuf>,
}

impl DetectedTools {
    pub fn detect() -> Self {
        let mut out = Self {
            scanned: true,
            ..Default::default()
        };
        out.whisper_cli_exe = find_executable("whisper-cli", &[]);
        out.whisper_py_exe = find_executable("whisper", &[]);
        out.demucs_exe = find_executable("demucs", &[
            r"D:\Portable\WPy64-313130\python\Scripts\demucs.exe",
        ]);
        out.python_exe = find_executable("python", &[
            r"D:\Portable\WPy64-313130\python\python.exe",
        ]);

        if let Some(ref py) = out.python_exe {
            if let Ok(output) = silent_cmd(py)
                .args([
                    "-c",
                    "import importlib.util as u; print(','.join([m for m in ('faster_whisper','whisper','kokoro_onnx') if u.find_spec(m) is not None]))",
                ])
                .output()
            {
                let txt = String::from_utf8_lossy(&output.stdout);
                out.has_faster_whisper = txt.contains("faster_whisper");
                out.has_openai_whisper = txt.contains("whisper");
                out.has_kokoro_onnx = txt.contains("kokoro_onnx");
            }
        }
        out
    }

    pub fn has_any_local_whisper(&self) -> bool {
        self.whisper_cli_exe.is_some()
            || self.whisper_py_exe.is_some()
            || self.has_faster_whisper
            || self.has_openai_whisper
    }
}

#[derive(Debug, Clone, Default)]
pub struct AiDubProgress {
    pub is_running: bool,
    pub progress_frac: f32,
    pub status: String,
    pub log_lines: Vec<String>,
    pub error: Option<String>,
    pub output_sub_path: Option<PathBuf>,
    pub output_audio_path: Option<PathBuf>,
    pub translated_text: Option<String>,
}

impl AiDubProgress {
    fn push_log(&mut self, msg: impl Into<String>) {
        let line = msg.into();
        self.status = line.clone();
        self.log_lines.push(line);
        if self.log_lines.len() > 80 {
            self.log_lines.remove(0);
        }
    }
}

pub struct AiDubDialog {
    pub is_open: bool,
    pub active_tab: DubTab,
    pub source_media_override: Option<PathBuf>,
    pub existing_sub_override: Option<PathBuf>,
    pub selected_aid: Option<i64>,
    pub source_lang: String,
    pub target_lang: String,
    pub stt_engine: SttEngine,
    pub whisper_model: String,
    pub cloud_provider: CloudSttProvider,
    pub api_key: String,
    pub api_endpoint: String,
    pub api_model: String,
    pub tts_engine: TtsEngine,
    pub tts_voice: String,
    pub tts_rate_pct: i32,
    pub kokoro_endpoint: String,
    pub kokoro_voice: String,
    pub chatterbox_endpoint: String,
    pub chatterbox_variant: ChatterboxVariant,
    pub chatterbox_ref_audio: Option<PathBuf>,
    pub chatterbox_exaggeration: f32,
    pub chatterbox_cfg_weight: f32,
    pub auto_clone_per_cue: bool,
    pub enable_multi_speaker_voices: bool,
    pub secondary_tts_voice: String,
    pub translation_engine: TranslationEngine,
    pub ollama_endpoint: String,
    pub ollama_model: String,
    pub vocal_sep_mode: VocalSeparationMode,
    pub live_lookahead_mode: bool,
    pub auto_fit_cue_timing: bool,
    pub mix_with_original_audio: bool,
    pub original_bg_volume: f32,
    pub generate_subtitles: bool,
    pub generate_dubbed_audio: bool,
    pub auto_load_into_player: bool,
    pub tta_auto_play: bool,

    // Quick Text-to-Audio tab state
    pub tta_input_text: String,
    pub tta_translate_first: bool,
    pub tta_translated_preview: String,
    pub tta_output_path: Option<PathBuf>,

    pub detected_tools: DetectedTools,
    tools_scan_rx: Option<std::sync::mpsc::Receiver<DetectedTools>>,
    pub model_download: Arc<Mutex<ModelDownloadState>>,
    pub progress: Arc<Mutex<AiDubProgress>>,
    pub cancel_flag: Arc<AtomicBool>,
    pub pending_load_sub: Option<PathBuf>,
    pub pending_load_audio: Option<PathBuf>,
    auto_applied_sub: Option<PathBuf>,
    auto_applied_audio: Option<PathBuf>,
}

impl Default for AiDubDialog {
    fn default() -> Self {
        Self::new()
    }
}

impl AiDubDialog {
    pub fn new() -> Self {
        let env_key = std::env::var("GROQ_API_KEY")
            .or_else(|_| std::env::var("OPENAI_API_KEY"))
            .unwrap_or_default();
        let default_provider = if std::env::var("GROQ_API_KEY").is_ok() {
            CloudSttProvider::Groq
        } else {
            CloudSttProvider::OpenAI
        };
        Self {
            is_open: false,
            active_tab: DubTab::VideoPipeline,
            source_media_override: None,
            existing_sub_override: None,
            selected_aid: None,
            source_lang: "ja".to_string(),
            target_lang: "en".to_string(),
            stt_engine: SttEngine::AutoLocalWhisper,
            whisper_model: "base".to_string(),
            cloud_provider: default_provider,
            api_key: env_key,
            api_endpoint: default_provider.default_endpoint().to_string(),
            api_model: default_provider.default_model().to_string(),
            tts_engine: TtsEngine::EdgeNeural,
            tts_voice: default_voice_for_lang("en").to_string(),
            tts_rate_pct: 5,
            kokoro_endpoint: "http://127.0.0.1:8880/v1/audio/speech".to_string(),
            kokoro_voice: "af_heart".to_string(),
            chatterbox_endpoint: "http://127.0.0.1:8004/v1/audio/speech".to_string(),
            chatterbox_variant: ChatterboxVariant::Turbo,
            chatterbox_ref_audio: None,
            chatterbox_exaggeration: 0.5,
            chatterbox_cfg_weight: 0.5,
            auto_clone_per_cue: false,
            enable_multi_speaker_voices: false,
            secondary_tts_voice: "en-US-AvaNeural".to_string(),
            translation_engine: TranslationEngine::GoogleTranslateOnline,
            ollama_endpoint: "http://127.0.0.1:11434/api/chat".to_string(),
            ollama_model: "qwen2.5:7b".to_string(),
            vocal_sep_mode: VocalSeparationMode::CenterVocalCancel,
            live_lookahead_mode: false,
            auto_fit_cue_timing: true,
            mix_with_original_audio: true,
            original_bg_volume: 0.22,
            generate_subtitles: true,
            generate_dubbed_audio: true,
            auto_load_into_player: true,
            tta_auto_play: true,
            tta_input_text: String::new(),
            tta_translate_first: false,
            tta_translated_preview: String::new(),
            tta_output_path: None,
            detected_tools: DetectedTools::default(),
            tools_scan_rx: None,
            model_download: Arc::new(Mutex::new(ModelDownloadState::default())),
            progress: Arc::new(Mutex::new(AiDubProgress::default())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            pending_load_sub: None,
            pending_load_audio: None,
            auto_applied_sub: None,
            auto_applied_audio: None,
        }
    }

    pub fn open_for_current_media(&mut self, stats: &MediaStats) {
        self.is_open = true;
        if !self.detected_tools.scanned && self.tools_scan_rx.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            self.tools_scan_rx = Some(rx);
            std::thread::spawn(move || {
                let _ = tx.send(DetectedTools::detect());
            });
        }
        if self.selected_aid.is_none() && stats.selected_audio_track > 0 {
            self.selected_aid = Some(stats.selected_audio_track);
        }
    }

    pub fn render(
        &mut self,
        ctx: &egui::Context,
        stats: &MediaStats,
        explorer_cues: &[(f64, f64, String)],
        player: Option<&Player>,
    ) -> Option<egui::Rect> {
        if !self.is_open {
            return None;
        }

        if let Some(ref rx) = self.tools_scan_rx {
            match rx.try_recv() {
                Ok(detected) => {
                    self.detected_tools = detected;
                    self.tools_scan_rx = None;
                    if !self.detected_tools.has_any_local_whisper()
                        && self.stt_engine == SttEngine::AutoLocalWhisper
                        && !self.api_key.trim().is_empty()
                    {
                        self.stt_engine = SttEngine::CloudWhisperApi;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.detected_tools.scanned = true;
                    self.tools_scan_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
        }
        if !self.detected_tools.scanned && self.tools_scan_rx.is_none() {
            self.open_for_current_media(stats);
        }

        // Sync translated preview & auto-apply completed outputs once on main UI thread
        if let Ok(mut p) = self.progress.lock() {
            if let Some(t) = p.translated_text.take() {
                self.tta_translated_preview = t;
            }
        }
        let should_auto_apply = if self.active_tab == DubTab::TextToAudio {
            self.tta_auto_play
        } else {
            self.auto_load_into_player
        };
        if should_auto_apply {
            let (done_sub, done_aud) = if let Ok(p) = self.progress.lock() {
                if !p.is_running && p.error.is_none() {
                    (p.output_sub_path.clone(), p.output_audio_path.clone())
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            };
            if let Some(sub) = done_sub {
                if self.auto_applied_sub.as_ref() != Some(&sub) {
                    self.auto_applied_sub = Some(sub.clone());
                    self.pending_load_sub = Some(sub);
                }
            }
            if let Some(aud) = done_aud {
                if self.auto_applied_audio.as_ref() != Some(&aud) {
                    self.auto_applied_audio = Some(aud.clone());
                    self.pending_load_audio = Some(aud);
                }
            }
        }

        let skin = VortexTheme::current_skin();
        let mut is_open = self.is_open;
        let mut popup_rect = None;

        let win_resp = egui::Window::new("AI Audio Dubbing & Subtitle Studio")
            .id(egui::Id::new("vortex_ai_dub_studio"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .default_width(660.0)
            .min_width(660.0)
            .max_width(660.0)
            .auto_sized()
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                egui::Frame::window(&ctx.global_style())
                    .fill(skin.bg_panel)
                    .stroke(Stroke::new(1.0, skin.border_light))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(0)),
            )
            .show(ctx, |ui| {
                ui.set_width(660.0);

                let (is_running, prog_frac, status, error, out_sub, out_aud, logs) = {
                    let p = self.progress.lock().unwrap_or_else(|e| e.into_inner());
                    (
                        p.is_running,
                        p.progress_frac,
                        p.status.clone(),
                        p.error.clone(),
                        p.output_sub_path.clone(),
                        p.output_audio_path.clone(),
                        p.log_lines.clone(),
                    )
                };

                // Custom full-width title bar
                egui::Frame::new()
                    .fill(skin.bg_titlebar)
                    .corner_radius(CornerRadius {
                        nw: 10,
                        ne: 10,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(16, 11))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            egui::Frame::new()
                                .fill(skin.accent_primary.gamma_multiply(0.18))
                                .stroke(Stroke::new(1.0, skin.accent_primary.gamma_multiply(0.55)))
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("AI STUDIO")
                                            .size(9.5)
                                            .strong()
                                            .color(skin.accent_bright),
                                    );
                                });
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Audio Dubbing & Subtitle Studio")
                                    .size(14.0)
                                    .strong()
                                    .color(skin.text_primary),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let close_btn = egui::Button::new(
                                    RichText::new("×").size(16.0).color(skin.text_muted),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                                .min_size(Vec2::new(24.0, 24.0));
                                if ui.add(close_btn).on_hover_text("Close").clicked() {
                                    is_open = false;
                                }
                            });
                        });
                    });

                // Subtle divider below titlebar
                let (div_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(div_rect, 0.0, skin.border_light);

                // Body padding
                egui::Frame::new()
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        // Segmented tab bar
                        egui::Frame::new()
                            .fill(skin.bg_canvas)
                            .stroke(Stroke::new(1.0, skin.border_dark))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let tabs = [
                                        (DubTab::VideoPipeline, "Dub & Subtitles"),
                                        (DubTab::TextToAudio, "Text to Audio"),
                                        (DubTab::Models, "Offline Models"),
                                    ];
                                    let tab_w = (ui.available_width() - 8.0) / 3.0;
                                    for (tab_val, tab_label) in tabs {
                                        let active = self.active_tab == tab_val;
                                        let fill = if active {
                                            skin.accent_primary
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let text_col = if active {
                                            Color32::from_rgb(16, 18, 24)
                                        } else {
                                            skin.text_secondary
                                        };
                                        let btn = egui::Button::new(
                                            RichText::new(tab_label).size(12.0).strong().color(text_col),
                                        )
                                        .fill(fill)
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(6))
                                        .min_size(Vec2::new(tab_w, 28.0));
                                        if ui.add(btn).clicked() {
                                            self.active_tab = tab_val;
                                        }
                                    }
                                });
                            });

                        ui.add_space(12.0);

                        egui::ScrollArea::vertical()
                            .max_height(500.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                match self.active_tab {
                                    DubTab::VideoPipeline => {
                                        self.render_video_pipeline_tab(
                                            ui,
                                            ctx,
                                            stats,
                                            explorer_cues,
                                            player,
                                            is_running,
                                        );
                                    }
                                    DubTab::TextToAudio => {
                                        self.render_text_to_audio_tab(ui, ctx, player, is_running);
                                    }
                                    DubTab::Models => {
                                        self.render_model_manager(ui, ctx);
                                    }
                                }

                                // Progress, Error & Output Controls
                                if is_running || !status.is_empty() || error.is_some() || out_sub.is_some() || out_aud.is_some() {
                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.add_space(6.0);

                                    if is_running {
                                        ui.add(
                                            egui::ProgressBar::new(prog_frac.clamp(0.0, 1.0))
                                                .text(status.clone())
                                                .animate(true),
                                        );
                                        ctx.request_repaint_after(std::time::Duration::from_millis(120));
                                    } else if !status.is_empty() {
                                        ui.label(RichText::new(&status).size(11.5).color(skin.accent_bright));
                                    }

                                    if let Some(ref err) = error {
                                        ui.add_space(4.0);
                                        ui.label(RichText::new(format!("Error: {}", err)).size(11.5).color(Color32::from_rgb(255, 110, 110)));
                                    }

                                    if !logs.is_empty() {
                                        egui::CollapsingHeader::new(RichText::new("Pipeline Log").size(11.0).color(skin.text_muted))
                                            .default_open(false)
                                            .show(ui, |ui| {
                                                egui::ScrollArea::vertical().max_height(95.0).stick_to_bottom(true).show(ui, |ui| {
                                                    for l in &logs {
                                                        ui.label(RichText::new(l).size(10.5).monospace().color(skin.text_secondary));
                                                    }
                                                });
                                            });
                                    }

                                    if out_sub.is_some() || out_aud.is_some() {
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            if let Some(ref sub_p) = out_sub {
                                                if ui.button("Load Subtitle").clicked() {
                                                    self.pending_load_sub = Some(sub_p.clone());
                                                }
                                            }
                                            if let Some(ref aud_p) = out_aud {
                                                if ui.button("Load Dubbed Audio").clicked() {
                                                    self.pending_load_audio = Some(aud_p.clone());
                                                }
                                            }
                                        });
                                    }
                                }
                            }); // ScrollArea
                    });
            });

        if let Some(r) = win_resp {
            popup_rect = Some(r.response.rect);
        }
        self.is_open = is_open;
        popup_rect
    }

    fn render_video_pipeline_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        stats: &MediaStats,
        explorer_cues: &[(f64, f64, String)],
        player: Option<&Player>,
        is_running: bool,
    ) {
        let skin = VortexTheme::current_skin();
        let active_media = self
            .source_media_override
            .clone()
            .or_else(|| {
                if stats.file_path.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(&stats.file_path))
                }
            });

        let card = || {
            egui::Frame::new()
                .fill(skin.bg_canvas)
                .stroke(Stroke::new(1.0, skin.border_dark))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(14))
        };

        card().show(ui, |ui| {
            ui.set_width(ui.available_width());

            // Row 1: Media source bar
            ui.horizontal(|ui| {
                ui.label(RichText::new("Media").size(12.0).color(skin.text_muted));
                ui.add_space(6.0);
                let has_media = active_media.is_some();
                let lbl = active_media
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "No media loaded".to_string());
                ui.add(
                    egui::Label::new(
                        RichText::new(lbl)
                            .size(12.0)
                            .strong()
                            .color(if has_media { skin.text_primary } else { skin.text_muted }),
                    )
                    .truncate(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.source_media_override.is_some()
                        && ui
                            .add(egui::Button::new(RichText::new("Reset").size(11.5)).min_size(Vec2::new(56.0, 24.0)))
                            .clicked()
                    {
                        self.source_media_override = None;
                    }
                    if ui
                        .add_enabled(
                            !is_running,
                            egui::Button::new(RichText::new("Browse...").size(11.5))
                                .min_size(Vec2::new(76.0, 24.0)),
                        )
                        .clicked()
                    {
                        if let Some(p) = rfd::FileDialog::new()
                            .add_filter("Media", &["mkv", "mp4", "avi", "mov", "webm", "mp3", "wav", "flac", "m4a", "ogg"])
                            .pick_file()
                        {
                            self.source_media_override = Some(p);
                        }
                    }
                });
            });

            ui.add_space(10.0);

            egui::Grid::new("ai_dub_pipeline_grid")
                .num_columns(2)
                .spacing([12.0, 10.0])
                .show(ui, |ui| {
                    // Row 2: Languages
                    ui.label(RichText::new("Languages").size(12.0).color(skin.text_muted));
                    ui.horizontal(|ui| {
                        let src_lbl = SOURCE_LANGUAGES
                            .iter()
                            .find(|(c, _)| *c == self.source_lang)
                            .map(|(_, l)| *l)
                            .unwrap_or(&self.source_lang);
                        egui::ComboBox::from_id_salt("ai_dub_src_lang")
                            .selected_text(src_lbl)
                            .width(185.0)
                            .show_ui(ui, |ui| {
                                for &(code, label) in SOURCE_LANGUAGES {
                                    ui.selectable_value(&mut self.source_lang, code.to_string(), label);
                                }
                            });

                        ui.label(RichText::new("→").size(13.0).color(skin.accent_primary));

                        let tgt_lbl = CONVERT_TARGET_LANGUAGES
                            .iter()
                            .find(|(c, _)| *c == self.target_lang)
                            .map(|(_, l)| *l)
                            .unwrap_or(&self.target_lang);
                        let prev_tgt = self.target_lang.clone();
                        egui::ComboBox::from_id_salt("ai_dub_tgt_lang")
                            .selected_text(tgt_lbl)
                            .width(195.0)
                            .show_ui(ui, |ui| {
                                for &(code, label) in CONVERT_TARGET_LANGUAGES {
                                    if code == "srt_only" {
                                        continue;
                                    }
                                    ui.selectable_value(&mut self.target_lang, code.to_string(), label);
                                }
                            });
                        if self.target_lang != prev_tgt {
                            self.tts_voice = default_voice_for_lang(&self.target_lang).to_string();
                        }
                    });
                    ui.end_row();

                    // Row 3: Voice Engine & Voice/Model
                    ui.label(RichText::new("Voice").size(12.0).color(skin.text_muted));
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("ai_dub_tts_engine")
                            .selected_text(self.tts_engine.label())
                            .width(245.0)
                            .show_ui(ui, |ui| {
                                for eng in [
                                    TtsEngine::EdgeNeural,
                                    TtsEngine::Kokoro82M,
                                    TtsEngine::Chatterbox,
                                    TtsEngine::WindowsSapi,
                                ] {
                                    ui.selectable_value(&mut self.tts_engine, eng, eng.label());
                                }
                            });

                        match self.tts_engine {
                            TtsEngine::EdgeNeural => {
                                let voice_lbl = NEURAL_VOICES
                                    .iter()
                                    .find(|(_, id, _)| *id == self.tts_voice)
                                    .map(|(_, _, lbl)| *lbl)
                                    .unwrap_or(&self.tts_voice);
                                egui::ComboBox::from_id_salt("ai_dub_voice")
                                    .selected_text(voice_lbl)
                                    .width(225.0)
                                    .show_ui(ui, |ui| {
                                        for &(_, id, label) in NEURAL_VOICES {
                                            ui.selectable_value(&mut self.tts_voice, id.to_string(), label);
                                        }
                                    });
                            }
                            TtsEngine::Kokoro82M => {
                                let kv_lbl = KOKORO_VOICES
                                    .iter()
                                    .find(|(id, _)| *id == self.kokoro_voice)
                                    .map(|(_, lbl)| *lbl)
                                    .unwrap_or(&self.kokoro_voice);
                                egui::ComboBox::from_id_salt("ai_dub_kokoro_voice")
                                    .selected_text(kv_lbl)
                                    .width(225.0)
                                    .show_ui(ui, |ui| {
                                        for &(id, label) in KOKORO_VOICES {
                                            ui.selectable_value(&mut self.kokoro_voice, id.to_string(), label);
                                        }
                                    });
                            }
                            TtsEngine::Chatterbox => {
                                egui::ComboBox::from_id_salt("ai_dub_cb_variant")
                                    .selected_text(self.chatterbox_variant.label())
                                    .width(225.0)
                                    .show_ui(ui, |ui| {
                                        for v in [
                                            ChatterboxVariant::Turbo,
                                            ChatterboxVariant::Nano,
                                            ChatterboxVariant::Standard,
                                        ] {
                                            ui.selectable_value(&mut self.chatterbox_variant, v, v.label());
                                        }
                                    });
                            }
                            TtsEngine::WindowsSapi => {}
                        }
                    });
                    ui.end_row();

                    if self.stt_engine == SttEngine::CloudWhisperApi {
                        ui.label(RichText::new("API Key").size(12.0).color(skin.text_muted));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.api_key)
                                .password(true)
                                .desired_width(478.0)
                                .hint_text("Groq (gsk_...) or OpenAI (sk-...) API key"),
                        );
                        ui.end_row();
                    }
                });
        });

        ui.add_space(10.0);
        egui::CollapsingHeader::new(RichText::new("Settings & Advanced Options").size(12.0).color(skin.text_secondary))
            .default_open(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    if !stats.audio_tracks.is_empty() && self.source_media_override.is_none() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Audio Track:").size(11.0).color(skin.text_muted));
                            let cur_aid = self.selected_aid.unwrap_or(stats.selected_audio_track);
                            let cur_label = stats
                                .audio_tracks
                                .iter()
                                .find(|t| t.id == cur_aid)
                                .map(|t| format!("#{} [{}] {}", t.id, t.lang, t.title))
                                .unwrap_or_else(|| format!("Track #{}", cur_aid));
                            egui::ComboBox::from_id_salt("ai_dub_aid")
                                .selected_text(cur_label)
                                .width(320.0)
                                .show_ui(ui, |ui| {
                                    for tr in &stats.audio_tracks {
                                        let label = format!("#{} [{}] {} ({})", tr.id, tr.lang, tr.title, tr.codec);
                                        ui.selectable_value(&mut self.selected_aid, Some(tr.id), label);
                                    }
                                });
                        });
                    }

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Speech-to-Text:").size(11.0).color(skin.text_muted));
                        egui::ComboBox::from_id_salt("ai_dub_stt_engine")
                            .selected_text(self.stt_engine.label())
                            .width(230.0)
                            .show_ui(ui, |ui| {
                                for eng in [
                                    SttEngine::AutoLocalWhisper,
                                    SttEngine::CloudWhisperApi,
                                    SttEngine::UseExistingSubtitles,
                                ] {
                                    ui.selectable_value(&mut self.stt_engine, eng, eng.label());
                                }
                            });
                        if self.stt_engine == SttEngine::AutoLocalWhisper {
                            egui::ComboBox::from_id_salt("ai_dub_whisper_model")
                                .selected_text(&self.whisper_model)
                                .width(85.0)
                                .show_ui(ui, |ui| {
                                    for m in ["tiny", "base", "small", "medium", "large-v3"] {
                                        ui.selectable_value(&mut self.whisper_model, m.to_string(), m);
                                    }
                                });
                        }
                    });

                    if self.stt_engine == SttEngine::CloudWhisperApi {
                        ui.horizontal(|ui| {
                            let prev_p = self.cloud_provider;
                            egui::ComboBox::from_id_salt("ai_dub_cloud_provider")
                                .selected_text(self.cloud_provider.label())
                                .width(195.0)
                                .show_ui(ui, |ui| {
                                    for p in [CloudSttProvider::Groq, CloudSttProvider::OpenAI, CloudSttProvider::Custom] {
                                        ui.selectable_value(&mut self.cloud_provider, p, p.label());
                                    }
                                });
                            if self.cloud_provider != prev_p {
                                self.api_endpoint = self.cloud_provider.default_endpoint().to_string();
                                self.api_model = self.cloud_provider.default_model().to_string();
                            }
                        });
                        if self.cloud_provider == CloudSttProvider::Custom {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Endpoint:").size(11.0).color(skin.text_muted));
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.api_endpoint)
                                        .desired_width(250.0)
                                        .hint_text("http://127.0.0.1:8000/v1/audio/transcriptions"),
                                );
                                ui.label(RichText::new("Model:").size(11.0).color(skin.text_muted));
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.api_model)
                                        .desired_width(110.0)
                                        .hint_text("whisper-1"),
                                );
                            });
                        }
                    } else if self.stt_engine == SttEngine::UseExistingSubtitles {
                        ui.horizontal(|ui| {
                            let sub_lbl = self
                                .existing_sub_override
                                .as_ref()
                                .and_then(|p| p.file_name())
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| {
                                    if !explorer_cues.is_empty() {
                                        format!("Loaded cues ({} lines)", explorer_cues.len())
                                    } else {
                                        "(Pick .srt/.ass/.vtt)".to_string()
                                    }
                                });
                            ui.label(RichText::new(sub_lbl).size(11.0).color(Color32::WHITE));
                            if ui.small_button("Pick Subtitle...").clicked() && !is_running {
                                if let Some(p) = rfd::FileDialog::new()
                                    .add_filter("Subtitles", &["srt", "ass", "ssa", "vtt"])
                                    .pick_file()
                                {
                                    self.existing_sub_override = Some(p);
                                }
                            }
                        });
                    }

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Translation:").size(11.0).color(skin.text_muted));
                        egui::ComboBox::from_id_salt("ai_dub_trans_engine")
                            .selected_text(self.translation_engine.label())
                            .width(290.0)
                            .show_ui(ui, |ui| {
                                for te in [
                                    TranslationEngine::GoogleTranslateOnline,
                                    TranslationEngine::OfflineWhisperToEnglish,
                                    TranslationEngine::OfflineOllamaLlm,
                                ] {
                                    ui.selectable_value(&mut self.translation_engine, te, te.label());
                                }
                            });
                    });
                    if self.translation_engine == TranslationEngine::OfflineOllamaLlm {
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.ollama_endpoint).desired_width(240.0));
                            ui.add(egui::TextEdit::singleline(&mut self.ollama_model).desired_width(110.0));
                        });
                    }

                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.mix_with_original_audio, "Keep Music/SFX");
                        if self.mix_with_original_audio {
                            egui::ComboBox::from_id_salt("ai_dub_vocal_sep")
                                .selected_text(self.vocal_sep_mode.label())
                                .width(195.0)
                                .show_ui(ui, |ui| {
                                    for vm in [
                                        VocalSeparationMode::CenterVocalCancel,
                                        VocalSeparationMode::DuckWholeAudio,
                                        VocalSeparationMode::DemucsCli,
                                    ] {
                                        ui.selectable_value(&mut self.vocal_sep_mode, vm, vm.label());
                                    }
                                });
                            ui.add(egui::Slider::new(&mut self.original_bg_volume, 0.05..=0.60).text("BG"));
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut self.tts_rate_pct, -20..=40).suffix("%").text("Speech Rate"));
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.generate_subtitles, "Subtitles (.srt)");
                        ui.checkbox(&mut self.generate_dubbed_audio, "Dubbed Audio (.wav)");
                        ui.checkbox(&mut self.auto_load_into_player, "Auto-load");
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.live_lookahead_mode, "Live Lookahead (25s)");
                        ui.checkbox(&mut self.auto_fit_cue_timing, "Auto-fit timing");
                        ui.checkbox(&mut self.enable_multi_speaker_voices, "Multi-speaker");
                    });

                    if self.tts_engine == TtsEngine::Kokoro82M {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Kokoro URL:").size(10.5).color(skin.text_muted));
                            ui.add(egui::TextEdit::singleline(&mut self.kokoro_endpoint).desired_width(290.0));
                        });
                    } else if self.tts_engine == TtsEngine::Chatterbox {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Chatterbox URL:").size(10.5).color(skin.text_muted));
                            ui.add(egui::TextEdit::singleline(&mut self.chatterbox_endpoint).desired_width(270.0));
                        });
                        ui.horizontal(|ui| {
                            ui.add(egui::Slider::new(&mut self.chatterbox_exaggeration, 0.0..=1.0).text("Exag"));
                            ui.add(egui::Slider::new(&mut self.chatterbox_cfg_weight, 0.0..=1.0).text("CFG"));
                        });
                        ui.horizontal(|ui| {
                            let ref_lbl = self
                                .chatterbox_ref_audio
                                .as_ref()
                                .and_then(|p| p.file_name())
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Default voice".to_string());
                            if ui.small_button(format!("Ref Audio: {}", ref_lbl)).clicked() && !is_running {
                                if let Some(p) = rfd::FileDialog::new().add_filter("Audio", &["wav", "mp3", "flac"]).pick_file() {
                                    self.chatterbox_ref_audio = Some(p);
                                }
                            }
                            ui.checkbox(&mut self.auto_clone_per_cue, "Auto-clone per cue");
                        });
                    }
                });
            });

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if is_running {
                let cancel_btn = egui::Button::new(RichText::new("Cancel").size(12.5).strong().color(Color32::WHITE))
                    .fill(Color32::from_rgb(175, 55, 55))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(100.0, 32.0));
                if ui.add(cancel_btn).clicked() {
                    self.cancel_flag.store(true, Ordering::SeqCst);
                }
            } else {
                let can_run = active_media.is_some() && (self.generate_subtitles || self.generate_dubbed_audio);
                let btn_fill = if can_run { skin.accent_primary } else { skin.bg_btn };
                let btn_text = if can_run { Color32::from_rgb(16, 18, 24) } else { skin.text_muted };
                let btn = ui.add_enabled(
                    can_run,
                    egui::Button::new(RichText::new("Generate Dub & Subtitles").size(12.5).strong().color(btn_text))
                        .fill(btn_fill)
                        .corner_radius(CornerRadius::same(6))
                        .min_size(Vec2::new(200.0, 32.0)),
                );
                if active_media.is_none() {
                    ui.add_space(8.0);
                    ui.label(RichText::new("Load a video/audio file or click Browse... to begin").size(11.5).color(skin.text_muted));
                }
                if btn.clicked() {
                    if let Some(media_path) = active_media {
                        self.start_video_pipeline(
                            ctx.clone(),
                            media_path,
                            self.selected_aid.or_else(|| {
                                if stats.selected_audio_track > 0 {
                                    Some(stats.selected_audio_track)
                                } else {
                                    None
                                }
                            }),
                            stats.time_pos,
                            explorer_cues.to_vec(),
                            player,
                        );
                    }
                }
            }
        });
    }

    fn render_text_to_audio_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        _player: Option<&Player>,
        is_running: bool,
    ) {
        let skin = VortexTheme::current_skin();
        ui.label(RichText::new("Enter or paste text to convert into natural neural speech:").size(11.5).color(skin.text_secondary));
        ui.add_space(4.0);
        ui.add(
            egui::TextEdit::multiline(&mut self.tta_input_text)
                .desired_rows(5)
                .desired_width(f32::INFINITY)
                .hint_text("Enter or paste text in any language (English, Japanese, Hindi, etc.)..."),
        );
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.tta_translate_first, "Translate to:");
            let tgt_lbl = CONVERT_TARGET_LANGUAGES
                .iter()
                .find(|(c, _)| *c == self.target_lang)
                .map(|(_, l)| *l)
                .unwrap_or(&self.target_lang);
            let prev_tgt = self.target_lang.clone();
            egui::ComboBox::from_id_salt("tta_tgt_lang")
                .selected_text(tgt_lbl)
                .width(155.0)
                .show_ui(ui, |ui| {
                    for &(code, label) in CONVERT_TARGET_LANGUAGES {
                        if code == "srt_only" {
                            continue;
                        }
                        ui.selectable_value(&mut self.target_lang, code.to_string(), label);
                    }
                });
            if self.target_lang != prev_tgt {
                self.tts_voice = default_voice_for_lang(&self.target_lang).to_string();
            }

            egui::ComboBox::from_id_salt("tta_engine")
                .selected_text(self.tts_engine.label())
                .width(195.0)
                .show_ui(ui, |ui| {
                    for eng in [
                        TtsEngine::EdgeNeural,
                        TtsEngine::Kokoro82M,
                        TtsEngine::Chatterbox,
                        TtsEngine::WindowsSapi,
                    ] {
                        ui.selectable_value(&mut self.tts_engine, eng, eng.label());
                    }
                });

            if self.tts_engine == TtsEngine::Kokoro82M {
                let kv_lbl = KOKORO_VOICES
                    .iter()
                    .find(|(id, _)| *id == self.kokoro_voice)
                    .map(|(_, lbl)| *lbl)
                    .unwrap_or(&self.kokoro_voice);
                egui::ComboBox::from_id_salt("tta_kokoro_voice")
                    .selected_text(kv_lbl)
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for &(id, label) in KOKORO_VOICES {
                            ui.selectable_value(&mut self.kokoro_voice, id.to_string(), label);
                        }
                    });
            } else if self.tts_engine == TtsEngine::Chatterbox {
                egui::ComboBox::from_id_salt("tta_cb_variant")
                    .selected_text(self.chatterbox_variant.label())
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for v in [
                            ChatterboxVariant::Turbo,
                            ChatterboxVariant::Nano,
                            ChatterboxVariant::Standard,
                        ] {
                            ui.selectable_value(&mut self.chatterbox_variant, v, v.label());
                        }
                    });
            } else if self.tts_engine == TtsEngine::EdgeNeural {
                let voice_lbl = NEURAL_VOICES
                    .iter()
                    .find(|(_, id, _)| *id == self.tts_voice)
                    .map(|(_, _, lbl)| *lbl)
                    .unwrap_or(&self.tts_voice);
                egui::ComboBox::from_id_salt("tta_voice")
                    .selected_text(voice_lbl)
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for &(_, id, label) in NEURAL_VOICES {
                            ui.selectable_value(&mut self.tts_voice, id.to_string(), label);
                        }
                    });
            }
        });

        ui.add_space(4.0);
        egui::CollapsingHeader::new(RichText::new("Voice & Server Settings").size(11.5).color(skin.text_muted))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut self.tts_rate_pct, -20..=40).suffix("%").text("Speech Rate"));
                    ui.checkbox(&mut self.tta_auto_play, "Play when done");
                });
                if self.tts_engine == TtsEngine::Chatterbox {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Server URL:").size(10.5).color(skin.text_muted));
                        ui.add(egui::TextEdit::singleline(&mut self.chatterbox_endpoint).desired_width(220.0));
                        let ref_lbl = self
                            .chatterbox_ref_audio
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "Default voice".to_string());
                        if ui.small_button(format!("Ref: {}", ref_lbl)).clicked() && !is_running {
                            if let Some(p) = rfd::FileDialog::new().add_filter("Audio", &["wav", "mp3", "flac"]).pick_file() {
                                self.chatterbox_ref_audio = Some(p);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::Slider::new(&mut self.chatterbox_exaggeration, 0.0..=1.0).text("Exaggeration"));
                        ui.add(egui::Slider::new(&mut self.chatterbox_cfg_weight, 0.0..=1.0).text("CFG"));
                    });
                } else if self.tts_engine == TtsEngine::Kokoro82M {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Kokoro URL:").size(10.5).color(skin.text_muted));
                        ui.add(egui::TextEdit::singleline(&mut self.kokoro_endpoint).desired_width(290.0));
                    });
                }
            });

        if !self.tta_translated_preview.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(format!("Translated: {}", self.tta_translated_preview)).size(11.5).color(Color32::from_rgb(155, 225, 195)));
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let can_run = !is_running && !self.tta_input_text.trim().is_empty();
            let primary_label = if self.tta_translate_first {
                "Translate & Convert to Audio"
            } else {
                "Convert Text to Audio"
            };
            if ui
                .add_enabled(can_run, egui::Button::new(RichText::new(primary_label).strong()))
                .clicked()
            {
                self.start_text_to_audio(ctx.clone());
            }
            if ui.add_enabled(can_run, egui::Button::new("💾 Save As...")).clicked() {
                let ext = self.tts_engine.output_ext();
                if let Some(dest) = rfd::FileDialog::new()
                    .add_filter("Audio", &[ext, "wav", "mp3"])
                    .set_file_name(&format!("vortex_tts.{}", ext))
                    .save_file()
                {
                    self.tta_output_path = Some(dest);
                    self.start_text_to_audio(ctx.clone());
                }
            }
        });
    }

    fn start_text_to_audio(&mut self, egui_ctx: egui::Context) {
        self.cancel_flag.store(false, Ordering::SeqCst);
        self.auto_applied_audio = None;
        let text = self.tta_input_text.trim().to_string();
        let translate = self.tta_translate_first;
        let target_lang = self.target_lang.clone();
        let tts_engine = self.tts_engine;
        let rate_pct = self.tts_rate_pct;
        let tts_opts = TtsSynthOptions {
            voice: self.tts_voice.clone(),
            rate_pct,
            kokoro_endpoint: self.kokoro_endpoint.trim().to_string(),
            kokoro_voice: self.kokoro_voice.clone(),
            chatterbox_endpoint: self.chatterbox_endpoint.trim().to_string(),
            chatterbox_variant: self.chatterbox_variant,
            chatterbox_ref_audio: self.chatterbox_ref_audio.clone(),
            chatterbox_exaggeration: self.chatterbox_exaggeration,
            chatterbox_cfg_weight: self.chatterbox_cfg_weight,
            python_exe: self.detected_tools.python_exe.clone(),
        };
        let custom_out = self.tta_output_path.take();
        let progress_arc = Arc::clone(&self.progress);

        {
            let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
            *p = AiDubProgress {
                is_running: true,
                progress_frac: 0.1,
                status: "Preparing Text-to-Audio synthesis...".to_string(),
                ..Default::default()
            };
        }

        std::thread::spawn(move || {
            let spoken_text = if translate {
                if let Ok(mut p) = progress_arc.lock() {
                    p.progress_frac = 0.25;
                    p.push_log(format!("Translating text to '{}'...", target_lang));
                }
                egui_ctx.request_repaint();
                let fake_cues = [(0.0, 1.0, text.clone())];
                match SubtitleConvertDialog::translate_batch(&fake_cues, &target_lang) {
                    Ok(v) => {
                        let t = v.into_iter().next().unwrap_or(text);
                        if let Ok(mut p) = progress_arc.lock() {
                            p.translated_text = Some(t.clone());
                        }
                        t
                    }
                    Err(e) => {
                        let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
                        p.is_running = false;
                        p.error = Some(format!("Translation failed: {}", e));
                        egui_ctx.request_repaint();
                        return;
                    }
                }
            } else {
                text
            };

            if let Ok(mut p) = progress_arc.lock() {
                p.progress_frac = 0.55;
                p.push_log(format!("Synthesizing natural speech ({})...", tts_engine.label()));
            }
            egui_ctx.request_repaint();

            let out_path = custom_out.unwrap_or_else(|| {
                std::env::temp_dir().join(format!("vortex_tts_{}.{}", std::process::id(), tts_engine.output_ext()))
            });

            let res = synthesize_speech_clip(&spoken_text, tts_engine, &tts_opts, &out_path);
            let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
            p.is_running = false;
            match res {
                Ok(()) => {
                    p.progress_frac = 1.0;
                    p.output_audio_path = Some(out_path.clone());
                    p.push_log(format!("Audio ready: {}", out_path.display()));
                }
                Err(e) => {
                    p.error = Some(e);
                }
            }
            egui_ctx.request_repaint();
        });
    }

    fn render_model_manager(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let skin = VortexTheme::current_skin();
        let base_dir = models_base_dir();
        let whisper_bin = base_dir.join("whisper").join(format!("ggml-{}.bin", self.whisper_model));
        let kokoro_onnx = base_dir.join("kokoro").join("kokoro-v1.0.onnx");
        let kokoro_voices = base_dir.join("kokoro").join("voices-v1.0.bin");

        let (dl_active, dl_frac, dl_status, dl_err) = {
            let d = self.model_download.lock().unwrap_or_else(|e| e.into_inner());
            (d.is_downloading, d.progress_frac, d.status.clone(), d.error.clone())
        };

        let card = || {
            egui::Frame::new()
                .fill(Color32::from_rgb(22, 26, 38))
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(10))
        };

        card().show(ui, |ui| {
            ui.label(RichText::new("Offline AI Models Folder").strong().size(12.0).color(skin.accent_primary));
            ui.label(RichText::new(base_dir.display().to_string()).size(10.5).monospace().color(skin.text_muted));
            ui.add_space(6.0);

            // Whisper GGML card row
            ui.horizontal(|ui| {
                ui.label(RichText::new("Whisper Model:").size(11.5).color(Color32::WHITE));
                egui::ComboBox::from_id_salt("models_tab_whisper")
                    .selected_text(&self.whisper_model)
                    .width(95.0)
                    .show_ui(ui, |ui| {
                        for m in ["tiny", "base", "small", "medium", "large-v3"] {
                            ui.selectable_value(&mut self.whisper_model, m.to_string(), m);
                        }
                    });
                let w_ok = whisper_bin.exists();
                if w_ok {
                    ui.label(RichText::new("✓ Downloaded").size(11.0).color(Color32::from_rgb(80, 220, 140)));
                } else if ui.add_enabled(!dl_active, egui::Button::new("Download Whisper GGML")).clicked() {
                    let url = format!(
                        "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{}.bin",
                        self.whisper_model
                    );
                    self.start_model_download(ctx.clone(), vec![(url, whisper_bin.clone())], format!("Whisper {}", self.whisper_model));
                }
            });

            ui.add_space(6.0);

            // Kokoro-82M ONNX row
            ui.horizontal(|ui| {
                ui.label(RichText::new("Kokoro-82M ONNX (~310 MB):").size(11.5).color(Color32::WHITE));
                let k_ok = kokoro_onnx.exists() && kokoro_voices.exists();
                if k_ok {
                    ui.label(RichText::new("✓ Downloaded").size(11.0).color(Color32::from_rgb(80, 220, 140)));
                } else if ui.add_enabled(!dl_active, egui::Button::new("Download Kokoro-82M ONNX")).clicked() {
                    let files = vec![
                        (
                            "https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/kokoro-v1.0.onnx".to_string(),
                            kokoro_onnx.clone(),
                        ),
                        (
                            "https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0/voices-v1.0.bin".to_string(),
                            kokoro_voices.clone(),
                        ),
                    ];
                    self.start_model_download(ctx.clone(), files, "Kokoro-82M ONNX".to_string());
                }
            });

            ui.add_space(6.0);
            let stt_txt = if self.detected_tools.has_any_local_whisper() {
                "● Local Whisper binary/package detected"
            } else {
                "● No local Whisper CLI detected (use Cloud Whisper API or install whisper-cli / faster-whisper)"
            };
            ui.label(RichText::new(stt_txt).size(10.5).color(skin.text_muted));

            if dl_active {
                ui.add_space(6.0);
                ui.add(egui::ProgressBar::new(dl_frac.clamp(0.0, 1.0)).text(dl_status).animate(true));
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
            } else if !dl_status.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(dl_status).size(10.5).color(Color32::from_rgb(165, 220, 255)));
            }
            if let Some(err) = dl_err {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Download Error: {}", err)).size(10.5).color(Color32::from_rgb(255, 110, 110)));
            }
        });
    }

    fn start_model_download(&self, egui_ctx: egui::Context, items: Vec<(String, PathBuf)>, label: String) {
        let dl_arc = Arc::clone(&self.model_download);
        {
            let mut d = dl_arc.lock().unwrap_or_else(|e| e.into_inner());
            *d = ModelDownloadState {
                is_downloading: true,
                progress_frac: 0.02,
                status: format!("Downloading {}...", label),
                error: None,
            };
        }
        std::thread::spawn(move || {
            let total_items = items.len().max(1);
            for (idx, (url, dest)) in items.into_iter().enumerate() {
                if let Err(e) = download_url_to_file(&url, &dest, &dl_arc, idx, total_items, &egui_ctx) {
                    let mut d = dl_arc.lock().unwrap_or_else(|e| e.into_inner());
                    d.is_downloading = false;
                    d.error = Some(e);
                    egui_ctx.request_repaint();
                    return;
                }
            }
            let mut d = dl_arc.lock().unwrap_or_else(|e| e.into_inner());
            d.is_downloading = false;
            d.progress_frac = 1.0;
            d.status = format!("{} downloaded to {}", label, models_base_dir().display());
            egui_ctx.request_repaint();
        });
    }

    fn start_video_pipeline(
        &mut self,
        egui_ctx: egui::Context,
        media_path: PathBuf,
        aid: Option<i64>,
        playhead_sec: f64,
        explorer_cues: Vec<(f64, f64, String)>,
        _player: Option<&Player>,
    ) {
        // Allocate a fresh cancel flag per run so starting a new run never un-cancels a finishing worker.
        let cancel_arc = Arc::new(AtomicBool::new(false));
        self.cancel_flag = Arc::clone(&cancel_arc);
        self.auto_applied_sub = None;
        self.auto_applied_audio = None;

        let progress_arc = Arc::clone(&self.progress);
        let source_lang = self.source_lang.clone();
        let target_lang = self.target_lang.clone();
        let stt_engine = self.stt_engine;
        let whisper_model = self.whisper_model.clone();
        let api_key = self.api_key.trim().to_string();
        let api_endpoint = self.api_endpoint.trim().to_string();
        let api_model = self.api_model.trim().to_string();
        let existing_sub = self.existing_sub_override.clone();
        let tts_engine = self.tts_engine;
        let tts_opts = TtsSynthOptions {
            voice: self.tts_voice.clone(),
            rate_pct: self.tts_rate_pct,
            kokoro_endpoint: self.kokoro_endpoint.trim().to_string(),
            kokoro_voice: self.kokoro_voice.clone(),
            chatterbox_endpoint: self.chatterbox_endpoint.trim().to_string(),
            chatterbox_variant: self.chatterbox_variant,
            chatterbox_ref_audio: self.chatterbox_ref_audio.clone(),
            chatterbox_exaggeration: self.chatterbox_exaggeration,
            chatterbox_cfg_weight: self.chatterbox_cfg_weight,
            python_exe: self.detected_tools.python_exe.clone(),
        };
        let auto_clone_per_cue = self.auto_clone_per_cue;
        let multi_speaker = self.enable_multi_speaker_voices;
        let sec_voice = self.secondary_tts_voice.clone();
        let trans_engine = self.translation_engine;
        let ollama_endpoint = self.ollama_endpoint.trim().to_string();
        let ollama_model = self.ollama_model.trim().to_string();
        let vocal_sep_mode = self.vocal_sep_mode;
        let live_lookahead = self.live_lookahead_mode;
        let auto_fit = self.auto_fit_cue_timing;
        let mix_orig = self.mix_with_original_audio;
        let bg_vol = self.original_bg_volume;
        let gen_sub = self.generate_subtitles;
        let gen_aud = self.generate_dubbed_audio;
        let tools = self.detected_tools.clone();

        {
            let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
            *p = AiDubProgress {
                is_running: true,
                progress_frac: 0.03,
                status: "Starting AI Dubbing & Subtitle pipeline...".to_string(),
                ..Default::default()
            };
        }

        std::thread::spawn(move || {
            let run_ns = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let work_dir = std::env::temp_dir().join(format!("vortex_aidub_{}_{}", std::process::id(), run_ns));
            let _ = std::fs::create_dir_all(&work_dir);

            let stem = media_path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "media".to_string());
            let parent_dir = media_path.parent().unwrap_or_else(|| Path::new("."));

            // ── Step 1: Obtain Source Subtitles (STT or Existing) ────────────────
            let source_cues: Vec<(f64, f64, String)> = match stt_engine {
                SttEngine::UseExistingSubtitles => {
                    if let Some(ref sp) = existing_sub {
                        match load_subtitles_from_file(sp) {
                            Ok(c) if !c.is_empty() => c,
                            Ok(_) => {
                                fail_progress(&progress_arc, &egui_ctx, "Selected subtitle file has no cues.");
                                return;
                            }
                            Err(e) => {
                                fail_progress(&progress_arc, &egui_ctx, format!("Failed to read subtitle: {}", e));
                                return;
                            }
                        }
                    } else if !explorer_cues.is_empty() {
                        explorer_cues
                    } else {
                        fail_progress(&progress_arc, &egui_ctx, "No subtitle loaded or selected.");
                        return;
                    }
                }
                SttEngine::AutoLocalWhisper | SttEngine::CloudWhisperApi => {
                    if let Ok(mut p) = progress_arc.lock() {
                        p.progress_frac = 0.08;
                        p.push_log("Step 1/4: Extracting audio track (16kHz mono WAV via libmpv)...");
                    }
                    egui_ctx.request_repaint();

                    let wav_16k = work_dir.join("extracted_16k.wav");
                    if let Err(e) = Player::extract_audio_to_wav_with_progress(
                        &media_path,
                        aid,
                        16000,
                        true,
                        &wav_16k,
                        &cancel_arc,
                        |pos, dur| {
                            if let Ok(mut p) = progress_arc.lock() {
                                let frac = (pos / dur).clamp(0.0, 1.0) as f32;
                                p.progress_frac = 0.08 + 0.14 * frac;
                                p.status = format!("Step 1/4: Extracting audio ({:.0}%)...", frac * 100.0);
                            }
                            egui_ctx.request_repaint();
                        },
                    ) {
                        fail_progress(&progress_arc, &egui_ctx, e);
                        return;
                    }

                    if cancel_arc.load(Ordering::SeqCst) {
                        fail_progress(&progress_arc, &egui_ctx, "Cancelled.");
                        return;
                    }

                    if let Ok(mut p) = progress_arc.lock() {
                        p.progress_frac = 0.22;
                        p.push_log("Step 2/4: Transcribing speech to timestamped .srt...");
                    }
                    egui_ctx.request_repaint();

                    let raw_srt_path = work_dir.join("transcribed.srt");
                    let whisper_translate_en =
                        trans_engine == TranslationEngine::OfflineWhisperToEnglish && target_lang == "en";
                    let stt_res = if stt_engine == SttEngine::AutoLocalWhisper {
                        transcribe_local_whisper(
                            &tools,
                            &wav_16k,
                            &source_lang,
                            &whisper_model,
                            whisper_translate_en,
                            &raw_srt_path,
                        )
                    } else {
                        transcribe_cloud_whisper(&api_endpoint, &api_key, &api_model, &wav_16k, &source_lang, &raw_srt_path)
                    };

                    match stt_res {
                        Ok(srt_text) => {
                            let parsed = parse_subtitles_from_content(&srt_text);
                            if parsed.is_empty() {
                                fail_progress(&progress_arc, &egui_ctx, "Transcription returned zero subtitle cues.");
                                return;
                            }
                            parsed
                        }
                        Err(e) => {
                            fail_progress(&progress_arc, &egui_ctx, e);
                            return;
                        }
                    }
                }
            };

            if cancel_arc.load(Ordering::SeqCst) {
                fail_progress(&progress_arc, &egui_ctx, "Cancelled.");
                return;
            }

            // ── Step 2: Translate Subtitles to Target Language ───────────────────
            let already_translated_by_whisper = stt_engine == SttEngine::AutoLocalWhisper
                && trans_engine == TranslationEngine::OfflineWhisperToEnglish
                && target_lang == "en";
            let need_translate = source_lang != target_lang && !already_translated_by_whisper;
            let final_cues_full: Vec<(f64, f64, String)> = if need_translate {
                if let Ok(mut p) = progress_arc.lock() {
                    p.progress_frac = 0.40;
                    p.push_log(format!("Step 3/4: Translating {} cues to '{}'...", source_cues.len(), target_lang));
                }
                egui_ctx.request_repaint();

                let mut translated = Vec::with_capacity(source_cues.len());
                let mut i = 0;
                while i < source_cues.len() {
                    if cancel_arc.load(Ordering::SeqCst) {
                        fail_progress(&progress_arc, &egui_ctx, "Cancelled.");
                        return;
                    }
                    let mut end = i;
                    let mut chars = 0usize;
                    while end < source_cues.len() && (end - i) < 18 {
                        let len = source_cues[end].2.len() + BATCH_DELIMITER.len();
                        if end > i && chars + len > 1400 {
                            break;
                        }
                        chars += len;
                        end += 1;
                    }
                    let chunk = &source_cues[i..end];
                    let batch_res = match trans_engine {
                        TranslationEngine::OfflineOllamaLlm => {
                            translate_batch_ollama(&ollama_endpoint, &ollama_model, chunk, &target_lang)
                        }
                        TranslationEngine::GoogleTranslateOnline => {
                            SubtitleConvertDialog::translate_batch(chunk, &target_lang)
                        }
                        TranslationEngine::OfflineWhisperToEnglish => {
                            Err("Offline Whisper translation only supports English output with Local Whisper STT (no data sent online). Switch to Ollama LLM or Google Translate Online.".to_string())
                        }
                    };
                    match batch_res {
                        Ok(texts) => {
                            for (idx, (s, e, orig)) in chunk.iter().enumerate() {
                                let txt = texts.get(idx).cloned().unwrap_or_else(|| orig.clone());
                                translated.push((*s, *e, txt));
                            }
                        }
                        Err(err) => {
                            fail_progress(&progress_arc, &egui_ctx, err);
                            return;
                        }
                    }
                    i = end;
                    if let Ok(mut p) = progress_arc.lock() {
                        p.progress_frac = 0.40 + 0.15 * (i as f32 / source_cues.len().max(1) as f32);
                    }
                    egui_ctx.request_repaint();
                }
                translated
            } else {
                source_cues
            };

            let final_cues: Vec<(f64, f64, String)> = if live_lookahead {
                let win_start = (playhead_sec - 1.0).max(0.0);
                let win_end = win_start + 26.0;
                if let Ok(mut p) = progress_arc.lock() {
                    p.push_log(format!("Live Lookahead: dubbing 25s window ({:.1}s .. {:.1}s)", win_start, win_end));
                }
                final_cues_full
                    .iter()
                    .filter(|(s, e, _)| *e >= win_start && *s <= win_end)
                    .cloned()
                    .collect()
            } else {
                final_cues_full.clone()
            };

            let mut out_sub_path = None;
            if gen_sub {
                let sub_file = parent_dir.join(format!("{}.{}.srt", stem, target_lang));
                let srt_str = SubtitleConvertDialog::serialize_cues_to_srt(&final_cues_full);
                if let Err(e) = std::fs::write(&sub_file, srt_str) {
                    fail_progress(&progress_arc, &egui_ctx, format!("Failed to write subtitle file: {}", e));
                    return;
                }
                if let Ok(mut p) = progress_arc.lock() {
                    p.output_sub_path = Some(sub_file.clone());
                    p.push_log(format!("Saved subtitle: {}", sub_file.display()));
                }
                out_sub_path = Some(sub_file);
                egui_ctx.request_repaint();
            }

            // ── Step 3: Natural TTS Synthesis + Time-Aligned Audio Mix ───────────
            let mut out_aud_path = None;
            if gen_aud {
                // Extract original 48kHz stereo audio upfront if needed for mixing OR per-cue voice cloning
                let need_orig_48k = mix_orig || (tts_engine == TtsEngine::Chatterbox && auto_clone_per_cue);
                let orig_48k_path = work_dir.join("orig_48k.wav");
                let base_samples = if need_orig_48k {
                    if let Ok(mut p) = progress_arc.lock() {
                        p.progress_frac = 0.56;
                        p.push_log("Extracting 48kHz stereo audio for background/cloning...");
                    }
                    egui_ctx.request_repaint();
                    if let Err(e) = Player::extract_audio_to_wav(&media_path, aid, 48000, false, &orig_48k_path, &cancel_arc) {
                        fail_progress(&progress_arc, &egui_ctx, format!("Audio extraction failed: {}", e));
                        return;
                    }
                    if mix_orig && vocal_sep_mode == VocalSeparationMode::DemucsCli {
                        if let Ok(mut p) = progress_arc.lock() {
                            p.push_log("Running Demucs vocal separation (keeping music/SFX)...");
                        }
                        egui_ctx.request_repaint();
                        match run_demucs_no_vocals(&tools, &orig_48k_path, &work_dir) {
                            Ok(nv_path) => read_wav_pcm16(&nv_path)
                                .ok()
                                .map(|(sr, ch, s)| normalize_pcm_to_48k_stereo(sr, ch, s)),
                            Err(e) => {
                                if let Ok(mut p) = progress_arc.lock() {
                                    p.push_log(format!("Demucs unavailable ({}); using Center Vocal Reducer.", e));
                                }
                                read_wav_pcm16(&orig_48k_path)
                                    .ok()
                                    .map(|(sr, ch, s)| normalize_pcm_to_48k_stereo(sr, ch, s))
                            }
                        }
                    } else if mix_orig {
                        read_wav_pcm16(&orig_48k_path)
                            .ok()
                            .map(|(sr, ch, s)| normalize_pcm_to_48k_stereo(sr, ch, s))
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let Ok(mut p) = progress_arc.lock() {
                    p.progress_frac = 0.60;
                    p.push_log(format!("Step 4/4: Synthesizing natural speech for {} cues...", final_cues.len()));
                }
                egui_ctx.request_repaint();

                let mut synthesized_clips: Vec<(f64, f64, Vec<i16>)> = Vec::with_capacity(final_cues.len());
                let total_cues = final_cues.len().max(1);
                for (idx, (start_s, end_s, text)) in final_cues.iter().enumerate() {
                    if cancel_arc.load(Ordering::SeqCst) {
                        fail_progress(&progress_arc, &egui_ctx, "Cancelled.");
                        return;
                    }
                    let (speaker_idx, spoken_body) = parse_speaker_tag(text);
                    let clean_txt = spoken_body.replace('\n', " ").trim().to_string();
                    if clean_txt.is_empty() {
                        continue;
                    }

                    let mut cue_opts = tts_opts.clone();
                    if multi_speaker && speaker_idx % 2 == 1 && tts_engine == TtsEngine::EdgeNeural {
                        cue_opts.voice = sec_voice.clone();
                    }
                    if tts_engine == TtsEngine::Chatterbox && auto_clone_per_cue && orig_48k_path.exists() {
                        let ref_clip = work_dir.join(format!("ref_cue_{}.wav", idx));
                        if extract_wav_segment_pcm16(&orig_48k_path, *start_s, (*end_s).max(*start_s + 2.5), &ref_clip).is_ok() {
                            cue_opts.chatterbox_ref_audio = Some(ref_clip);
                        }
                    }

                    let clip_raw = work_dir.join(format!("cue_{}.{}", idx, tts_engine.output_ext()));
                    if let Err(e) = synthesize_speech_clip(&clean_txt, tts_engine, &cue_opts, &clip_raw) {
                        fail_progress(&progress_arc, &egui_ctx, format!("TTS failed on cue {}: {}", idx + 1, e));
                        return;
                    }

                    let clip_wav = work_dir.join(format!("cue_{}_48k.wav", idx));
                    if let Err(e) = Player::extract_audio_to_wav(&clip_raw, None, 48000, false, &clip_wav, &cancel_arc) {
                        fail_progress(&progress_arc, &egui_ctx, format!("Decode TTS cue {} failed: {}", idx + 1, e));
                        return;
                    }

                    if let Ok((sr, ch, samples)) = read_wav_pcm16(&clip_wav) {
                        synthesized_clips.push((*start_s, *end_s, normalize_pcm_to_48k_stereo(sr, ch, samples)));
                    }

                    if let Ok(mut p) = progress_arc.lock() {
                        p.progress_frac = 0.60 + 0.32 * ((idx + 1) as f32 / total_cues as f32);
                        p.status = format!("Synthesized cue {} / {}...", idx + 1, total_cues);
                    }
                    egui_ctx.request_repaint();
                }

                let apply_center_cancel = mix_orig && vocal_sep_mode == VocalSeparationMode::CenterVocalCancel;
                let mixed = mix_cues_into_stereo_wav_with_mode(
                    base_samples,
                    &synthesized_clips,
                    48000,
                    if mix_orig { bg_vol } else { 0.0 },
                    auto_fit,
                    apply_center_cancel,
                );

                let suffix = if live_lookahead { "live_dub.wav" } else { "dub.wav" };
                let dub_file = parent_dir.join(format!("{}.{}.{}", stem, target_lang, suffix));
                if let Err(e) = write_wav_pcm16(&dub_file, 48000, 2, &mixed) {
                    fail_progress(&progress_arc, &egui_ctx, format!("Failed to write dubbed WAV: {}", e));
                    return;
                }
                out_aud_path = Some(dub_file);
            }

            let _ = std::fs::remove_dir_all(&work_dir);

            let mut p = progress_arc.lock().unwrap_or_else(|e| e.into_inner());
            p.is_running = false;
            p.progress_frac = 1.0;
            p.output_sub_path = out_sub_path;
            p.output_audio_path = out_aud_path;
            p.push_log("Done! Generated outputs are ready.");
            egui_ctx.request_repaint();
        });
    }
}

fn fail_progress(progress_arc: &Arc<Mutex<AiDubProgress>>, egui_ctx: &egui::Context, err: impl Into<String>) {
    if let Ok(mut p) = progress_arc.lock() {
        p.is_running = false;
        p.error = Some(err.into());
    }
    egui_ctx.request_repaint();
}

pub fn default_voice_for_lang(lang: &str) -> &'static str {
    NEURAL_VOICES
        .iter()
        .find(|(l, _, _)| *l == lang)
        .map(|(_, id, _)| *id)
        .unwrap_or("en-US-AndrewNeural")
}

fn silent_cmd<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

fn find_executable(name: &str, extra_candidates: &[&str]) -> Option<PathBuf> {
    for &c in extra_candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    let checker = if cfg!(windows) { "where" } else { "which" };
    if let Ok(out) = silent_cmd(checker).arg(name).output() {
        if out.status.success() {
            let first = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !first.is_empty() {
                return Some(PathBuf::from(first));
            }
        }
    }
    None
}

fn models_base_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("VortexPlayer")
        .join("models")
}

fn download_url_to_file(
    url: &str,
    dest: &Path,
    dl_arc: &Arc<Mutex<ModelDownloadState>>,
    item_idx: usize,
    total_items: usize,
    egui_ctx: &egui::Context,
) -> Result<(), String> {
    use std::io::Read;
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = dest.with_extension("part");
    let mut resp = ureq::get(url)
        .call()
        .map_err(|e| format!("GET {} failed: {}", url, e))?;
    let total_bytes = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = resp.body_mut().as_reader();
    let mut out = std::fs::File::create(&tmp).map_err(|e| format!("Create file failed: {}", e))?;
    let mut buf = [0u8; 65536];
    let mut downloaded = 0u64;
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Download read error: {}", e))?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut out, &buf[..n]).map_err(|e| format!("Write error: {}", e))?;
        downloaded += n as u64;
        if let Ok(mut d) = dl_arc.lock() {
            let item_frac = if total_bytes > 0 {
                (downloaded as f32 / total_bytes as f32).clamp(0.0, 1.0)
            } else {
                0.5
            };
            d.progress_frac = (item_idx as f32 + item_frac) / total_items as f32;
            d.status = format!(
                "Downloading {} ({:.1} MB)...",
                dest.file_name().unwrap_or_default().to_string_lossy(),
                downloaded as f64 / (1024.0 * 1024.0)
            );
        }
        egui_ctx.request_repaint();
    }
    drop(out);
    std::fs::rename(&tmp, dest).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("Failed to finalize download {}: {}", dest.display(), e)
    })?;
    Ok(())
}

/// Parses optional speaker prefix like `[SPEAKER_01] Hello` or `SPEAKER_02: Hello`.
pub fn parse_speaker_tag(text: &str) -> (usize, &str) {
    let trimmed = text.trim_start();
    if let Some(rest) = trimmed.strip_prefix("[SPEAKER_") {
        if let Some(end) = rest.find(']') {
            if let Ok(id) = rest[..end].trim().parse::<usize>() {
                return (id, rest[end + 1..].trim_start());
            }
        }
    }
    if let Some(rest) = trimmed.strip_prefix("SPEAKER_") {
        if let Some(end) = rest.find(':') {
            if let Ok(id) = rest[..end].trim().parse::<usize>() {
                return (id, rest[end + 1..].trim_start());
            }
        }
    }
    (0, text)
}

fn translate_batch_ollama(
    endpoint: &str,
    model: &str,
    cues: &[(f64, f64, String)],
    target_lang: &str,
) -> Result<Vec<String>, String> {
    let joined = cues
        .iter()
        .enumerate()
        .map(|(i, (_, _, t))| format!("[{}] {}", i + 1, t.replace('\n', " ")))
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = format!(
        "Translate each numbered line below into language '{}'. Keep the exact `[N]` prefix and line count, with no extra commentary:\n\n{}",
        target_lang, joined
    );
    let payload = serde_json::json!({
        "model": model,
        "stream": false,
        "messages": [{"role": "user", "content": prompt}]
    });
    let mut resp = ureq::post(endpoint)
        .header("Content-Type", "application/json")
        .send_json(&payload)
        .map_err(|e| format!("Ollama request failed ({}): {}", endpoint, e))?;
    let json: serde_json::Value = serde_json::from_str(
        &resp.body_mut().read_to_string().map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("Invalid Ollama JSON: {}", e))?;
    let content = json["message"]["content"]
        .as_str()
        .or_else(|| json["choices"][0]["message"]["content"].as_str())
        .unwrap_or("")
        .to_string();
    let mut out: Vec<String> = cues.iter().map(|(_, _, t)| t.clone()).collect();
    for line in content.lines() {
        let lt = line.trim();
        if let Some(rest) = lt.strip_prefix('[') {
            if let Some(end) = rest.find(']') {
                if let Ok(idx) = rest[..end].trim().parse::<usize>() {
                    if idx >= 1 && idx <= out.len() {
                        let clean = rest[end + 1..].trim();
                        if !clean.is_empty() {
                            out[idx - 1] = clean.to_string();
                        }
                    }
                }
            }
        }
    }
    Ok(out)
}

fn run_demucs_no_vocals(tools: &DetectedTools, wav_path: &Path, work_dir: &Path) -> Result<PathBuf, String> {
    let out_dir = work_dir.join("demucs_out");
    let mut cmd = if let Some(ref exe) = tools.demucs_exe {
        silent_cmd(exe)
    } else if let Some(ref py) = tools.python_exe {
        let mut c = silent_cmd(py);
        c.args(["-m", "demucs"]);
        c
    } else {
        return Err("demucs not installed".to_string());
    };
    let out = cmd
        .args(["--two-stems=vocals", "-o"])
        .arg(&out_dir)
        .arg(wav_path)
        .output()
        .map_err(|e| format!("demucs spawn failed: {}", e))?;
    if !out.status.success() {
        return Err(format!("demucs failed: {}", String::from_utf8_lossy(&out.stderr)));
    }
    let stem = wav_path.file_stem().unwrap_or_default().to_string_lossy();
    let candidate = out_dir.join("htdemucs").join(&*stem).join("no_vocals.wav");
    if candidate.exists() {
        return Ok(candidate);
    }
    Err("demucs no_vocals.wav not found".to_string())
}

fn transcribe_local_whisper(
    tools: &DetectedTools,
    wav_path: &Path,
    source_lang: &str,
    model: &str,
    translate_to_en: bool,
    out_srt: &Path,
) -> Result<String, String> {
    let out_dir = out_srt.parent().unwrap_or_else(|| Path::new("."));
    let ggml_path = models_base_dir().join("whisper").join(format!("ggml-{}.bin", model));
    if let Some(ref wcli) = tools.whisper_cli_exe {
        let mut cmd = silent_cmd(wcli);
        cmd.arg("-f").arg(wav_path).arg("-osrt").arg("-of").arg(out_srt.with_extension(""));
        if ggml_path.exists() {
            cmd.arg("-m").arg(&ggml_path);
        }
        if source_lang != "auto" {
            cmd.arg("-l").arg(source_lang);
        }
        if translate_to_en {
            cmd.arg("-tr");
        }
        let out = cmd.output().map_err(|e| format!("whisper-cli failed: {}", e))?;
        if out.status.success() && out_srt.exists() {
            return std::fs::read_to_string(out_srt).map_err(|e| e.to_string());
        }
    }

    if let Some(ref py) = tools.python_exe {
        if tools.has_faster_whisper {
            let lang_arg = if source_lang == "auto" { "None" } else { source_lang };
            let task_arg = if translate_to_en { "translate" } else { "transcribe" };
            let script = r#"
import sys
from faster_whisper import WhisperModel
wav_path, model_name, lang, task, out_srt = sys.argv[1:6]
m = WhisperModel(model_name, device="auto", compute_type="int8")
segs, _ = m.transcribe(wav_path, language=None if lang == "None" else lang, task=task, vad_filter=True)
def fmt(t):
    ms = int(round(t * 1000))
    h, rem = divmod(ms, 3600000)
    mi, rem = divmod(rem, 60000)
    s, ms = divmod(rem, 1000)
    return f"{h:02d}:{mi:02d}:{s:02d},{ms:03d}"
with open(out_srt, "w", encoding="utf-8") as f:
    for idx, seg in enumerate(segs, 1):
        f.write(f"{idx}\n{fmt(seg.start)} --> {fmt(seg.end)}\n{seg.text.strip()}\n\n")
"#;
            let out = silent_cmd(py)
                .args([
                    "-c",
                    script,
                    &wav_path.to_string_lossy(),
                    model,
                    lang_arg,
                    task_arg,
                    &out_srt.to_string_lossy(),
                ])
                .output()
                .map_err(|e| format!("Python faster-whisper failed: {}", e))?;
            if out.status.success() && out_srt.exists() {
                return std::fs::read_to_string(out_srt).map_err(|e| e.to_string());
            }
            return Err(format!("faster-whisper error: {}", String::from_utf8_lossy(&out.stderr)));
        }
    }

    if let Some(ref wpy) = tools.whisper_py_exe {
        let mut cmd = silent_cmd(wpy);
        cmd.arg(wav_path)
            .args(["--model", model, "--output_format", "srt", "--output_dir"])
            .arg(out_dir);
        if source_lang != "auto" {
            cmd.args(["--language", source_lang]);
        }
        if translate_to_en {
            cmd.args(["--task", "translate"]);
        }
        let out = cmd.output().map_err(|e| format!("whisper CLI failed: {}", e))?;
        let expected = out_dir.join(format!(
            "{}.srt",
            wav_path.file_stem().unwrap_or_default().to_string_lossy()
        ));
        if out.status.success() && expected.exists() {
            return std::fs::read_to_string(expected).map_err(|e| e.to_string());
        }
        return Err(format!("whisper error: {}", String::from_utf8_lossy(&out.stderr)));
    }

    Err("No local Whisper engine found (whisper-cli, whisper, or Python faster-whisper). Switch Speech-to-Text to 'Cloud Whisper API' or 'Use Existing Subtitle File'.".to_string())
}

fn transcribe_cloud_whisper(
    endpoint: &str,
    api_key: &str,
    model: &str,
    wav_path: &Path,
    source_lang: &str,
    out_srt: &Path,
) -> Result<String, String> {
    if api_key.trim().is_empty() {
        return Err("API Key is required for Cloud Whisper API (Groq or OpenAI).".to_string());
    }

    let wav_bytes = std::fs::read(wav_path).map_err(|e| format!("Failed to read WAV for upload: {}", e))?;
    let boundary = format!("----VortexWhisperBoundary{}", std::process::id());
    let mut body: Vec<u8> = Vec::with_capacity(wav_bytes.len() + 1024);

    let mut push_field = |name: &str, val: &str| {
        body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        body.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{}\"\r\n\r\n{}\r\n", name, val).as_bytes(),
        );
    };
    push_field("model", model);
    push_field("response_format", "srt");
    if source_lang != "auto" {
        push_field("language", source_lang);
    }

    body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
    body.extend_from_slice(
        b"Content-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\n",
    );
    body.extend_from_slice(&wav_bytes);
    body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());

    let content_type = format!("multipart/form-data; boundary={}", boundary);
    let mut resp = ureq::post(endpoint)
        .header("Authorization", &format!("Bearer {}", api_key))
        .header("Content-Type", &content_type)
        .send(&body[..])
        .map_err(|e| format!("Cloud Whisper request failed: {}", e))?;

    let srt = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Failed to read Cloud Whisper response: {}", e))?;
    let _ = std::fs::write(out_srt, &srt);
    Ok(srt)
}

#[derive(Clone)]
struct TtsSynthOptions {
    voice: String,
    rate_pct: i32,
    kokoro_endpoint: String,
    kokoro_voice: String,
    chatterbox_endpoint: String,
    chatterbox_variant: ChatterboxVariant,
    chatterbox_ref_audio: Option<PathBuf>,
    chatterbox_exaggeration: f32,
    chatterbox_cfg_weight: f32,
    python_exe: Option<PathBuf>,
}

fn synthesize_speech_clip(
    text: &str,
    engine: TtsEngine,
    opts: &TtsSynthOptions,
    out_path: &Path,
) -> Result<(), String> {
    if engine == TtsEngine::EdgeNeural {
        let config = msedge_tts::tts::SpeechConfig {
            voice_name: opts.voice.clone(),
            audio_format: "audio-24khz-48kbitrate-mono-mp3".to_string(),
            pitch: 0,
            rate: opts.rate_pct,
            volume: 0,
        };
        let mut tts = msedge_tts::tts::client::connect()
            .map_err(|e| format!("Neural TTS connection failed: {}", e))?;
        let audio = tts
            .synthesize(text, &config)
            .map_err(|e| format!("Neural TTS synthesis failed: {}", e))?;
        std::fs::write(out_path, &audio.audio_bytes)
            .map_err(|e| format!("Failed to save TTS audio: {}", e))?;
        return Ok(());
    }

    if engine == TtsEngine::Kokoro82M {
        let speed = (1.0 + (opts.rate_pct as f32) / 100.0).clamp(0.5, 2.0);
        let payload = serde_json::json!({
            "model": "kokoro",
            "input": text,
            "voice": opts.kokoro_voice,
            "speed": speed,
            "response_format": "wav"
        });
        if !opts.kokoro_endpoint.is_empty() {
            if let Ok(mut resp) = ureq::post(&opts.kokoro_endpoint)
                .header("Content-Type", "application/json")
                .send_json(&payload)
            {
                let bytes = resp
                    .body_mut()
                    .read_to_vec()
                    .map_err(|e| format!("Kokoro-82M read error: {}", e))?;
                if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
                    return Err("Kokoro-82M server returned non-WAV response".to_string());
                }
                std::fs::write(out_path, &bytes).map_err(|e| format!("Write Kokoro WAV failed: {}", e))?;
                return Ok(());
            }
        }
        if let Some(ref py) = opts.python_exe {
            let kokoro_onnx = models_base_dir().join("kokoro").join("kokoro-v1.0.onnx");
            let kokoro_voices = models_base_dir().join("kokoro").join("voices-v1.0.bin");
            if kokoro_onnx.exists() && kokoro_voices.exists() {
                let onnx_script = r#"
import sys, wave, numpy as np
from kokoro_onnx import Kokoro
onnx_p, voices_p, text, voice, speed_s, out_wav = sys.argv[1:7]
k = Kokoro(onnx_p, voices_p)
samples, sr = k.create(text, voice=voice, speed=float(speed_s))
pcm = (np.clip(samples, -1.0, 1.0) * 32767.0).astype(np.int16)
with wave.open(out_wav, "wb") as wf:
    wf.setnchannels(1); wf.setsampwidth(2); wf.setframerate(sr); wf.writeframes(pcm.tobytes())
"#;
                let out = silent_cmd(py)
                    .args([
                        "-c",
                        onnx_script,
                        &kokoro_onnx.to_string_lossy(),
                        &kokoro_voices.to_string_lossy(),
                        text,
                        &opts.kokoro_voice,
                        &format!("{:.2}", speed),
                        &out_path.to_string_lossy(),
                    ])
                    .output()
                    .map_err(|e| format!("kokoro_onnx failed: {}", e))?;
                if out.status.success() && out_path.exists() {
                    return Ok(());
                }
            }

            let lang_code = opts.kokoro_voice.chars().next().unwrap_or('a').to_string();
            let script = r#"
import sys, wave, numpy as np
from kokoro import KPipeline
text, voice, speed_s, lang_code, out_wav = sys.argv[1:6]
pipe = KPipeline(lang_code=lang_code)
chunks = [audio for _, _, audio in pipe(text, voice=voice, speed=float(speed_s))]
if not chunks:
    raise RuntimeError("Kokoro-82M returned empty audio")
pcm = (np.clip(np.concatenate(chunks), -1.0, 1.0) * 32767.0).astype(np.int16)
with wave.open(out_wav, "wb") as wf:
    wf.setnchannels(1); wf.setsampwidth(2); wf.setframerate(24000); wf.writeframes(pcm.tobytes())
"#;
            let out = silent_cmd(py)
                .args([
                    "-c",
                    script,
                    text,
                    &opts.kokoro_voice,
                    &format!("{:.2}", speed),
                    &lang_code,
                    &out_path.to_string_lossy(),
                ])
                .output()
                .map_err(|e| format!("Kokoro-82M local Python failed: {}", e))?;
            if out.status.success() && out_path.exists() {
                return Ok(());
            }
        }
        return Err(format!(
            "Kokoro-82M server unreachable at '{}' and local Python 'kokoro' package not installed.",
            opts.kokoro_endpoint
        ));
    }

    if engine == TtsEngine::Chatterbox {
        let mut payload = serde_json::json!({
            "model": opts.chatterbox_variant.model_id(),
            "input": text,
            "voice": "default",
            "exaggeration": opts.chatterbox_exaggeration,
            "cfg_weight": opts.chatterbox_cfg_weight,
            "response_format": "wav"
        });
        if let Some(ref ref_p) = opts.chatterbox_ref_audio {
            payload["audio_prompt_path"] = serde_json::Value::String(ref_p.to_string_lossy().to_string());
        }
        if !opts.chatterbox_endpoint.is_empty() {
            if let Ok(mut resp) = ureq::post(&opts.chatterbox_endpoint)
                .header("Content-Type", "application/json")
                .send_json(&payload)
            {
                let bytes = resp
                    .body_mut()
                    .read_to_vec()
                    .map_err(|e| format!("Chatterbox read error: {}", e))?;
                if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
                    return Err("Chatterbox server returned non-WAV response".to_string());
                }
                std::fs::write(out_path, &bytes).map_err(|e| format!("Write Chatterbox WAV failed: {}", e))?;
                return Ok(());
            }
        }
        if let Some(ref py) = opts.python_exe {
            let ref_arg = opts
                .chatterbox_ref_audio
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let script = r#"
import sys, torch, torchaudio as ta
text, variant, exag, cfg, ref_p, out_wav = sys.argv[1:7]
dev = "cuda" if torch.cuda.is_available() else "cpu"
if variant == "chatterbox-turbo":
    try:
        from chatterbox.tts_turbo import ChatterboxTurboTTS
        m = ChatterboxTurboTTS.from_pretrained(device=dev)
    except Exception:
        from chatterbox.tts import ChatterboxTTS
        m = ChatterboxTTS.from_pretrained(device=dev)
elif variant == "chatterbox-nano":
    raise RuntimeError("Chatterbox-Nano requires a compatible HTTP server endpoint; local Python package only ships Standard/Turbo.")
else:
    from chatterbox.tts import ChatterboxTTS
    m = ChatterboxTTS.from_pretrained(device=dev)
kw = {"exaggeration": float(exag), "cfg_weight": float(cfg)}
if ref_p:
    kw["audio_prompt_path"] = ref_p
wav = m.generate(text, **kw)
ta.save(out_wav, wav, m.sr)
"#;
            let out = silent_cmd(py)
                .args([
                    "-c",
                    script,
                    text,
                    opts.chatterbox_variant.model_id(),
                    &format!("{:.2}", opts.chatterbox_exaggeration),
                    &format!("{:.2}", opts.chatterbox_cfg_weight),
                    &ref_arg,
                    &out_path.to_string_lossy(),
                ])
                .output()
                .map_err(|e| format!("Chatterbox local Python failed: {}", e))?;
            if out.status.success() && out_path.exists() {
                return Ok(());
            }
        }
        return Err(format!(
            "Chatterbox server unreachable at '{}' and local Python 'chatterbox-tts' package not installed.",
            opts.chatterbox_endpoint
        ));
    }

    #[cfg(windows)]
    {
        let sapi_rate = ((opts.rate_pct as f32) / 10.0).round().clamp(-10.0, 10.0) as i32;
        let ps = format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             $s.Rate = {}; \
             $s.SetOutputToWaveFile($env:VORTEX_TTS_OUT); \
             $s.Speak($env:VORTEX_TTS_TEXT); \
             $s.Dispose()",
            sapi_rate
        );
        let out = silent_cmd("powershell")
            .env("VORTEX_TTS_OUT", out_path)
            .env("VORTEX_TTS_TEXT", text)
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .output()
            .map_err(|e| format!("Windows SAPI TTS failed: {}", e))?;
        if out.status.success() && out_path.exists() {
            return Ok(());
        }
        return Err(format!("Windows SAPI error: {}", String::from_utf8_lossy(&out.stderr)));
    }

    #[cfg(not(windows))]
    {
        Err("Offline SAPI5 is only available on Windows; use Built-in Rust Neural AI Voices.".to_string())
    }
}

/// Resamples/upmixes interleaved 16-bit PCM to 48 kHz stereo (linear interpolation).
fn normalize_pcm_to_48k_stereo(sr: u32, ch: u16, samples: Vec<i16>) -> Vec<i16> {
    let ch_u = ch.max(1) as usize;
    let src_frames = samples.len() / ch_u;
    if src_frames == 0 {
        return Vec::new();
    }
    if sr == 48000 && ch_u == 2 {
        return samples;
    }
    let dst_frames = if sr > 0 && sr != 48000 {
        ((src_frames as f64) * 48000.0 / sr as f64).round().max(1.0) as usize
    } else {
        src_frames
    };
    let mut out = Vec::with_capacity(dst_frames * 2);
    for i in 0..dst_frames {
        let src_pos = if sr > 0 && sr != 48000 {
            (i as f64) * sr as f64 / 48000.0
        } else {
            i as f64
        };
        let i0 = (src_pos.floor() as usize).min(src_frames - 1);
        let i1 = (i0 + 1).min(src_frames - 1);
        let frac = (src_pos - i0 as f64) as f32;
        let l0 = samples[i0 * ch_u] as f32;
        let r0 = samples[i0 * ch_u + usize::from(ch_u > 1)] as f32;
        let l1 = samples[i1 * ch_u] as f32;
        let r1 = samples[i1 * ch_u + usize::from(ch_u > 1)] as f32;
        let l = (l0 + (l1 - l0) * frac).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        let r = (r0 + (r1 - r0) * frac).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        out.push(l);
        out.push(r);
    }
    out
}

/// Reads a 16-bit PCM WAV file into `(sample_rate, channels, samples)`.
pub fn read_wav_pcm16(path: &Path) -> Result<(u32, u16, Vec<i16>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Read WAV failed: {}", e))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Invalid WAV header".to_string());
    }
    let mut pos = 12usize;
    let mut audio_format = 1u16;
    let mut sample_rate = 48000u32;
    let mut channels = 2u16;
    let mut bits_per_sample = 16u16;
    let mut saw_fmt = false;
    let mut pcm_bytes: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]) as usize;
        pos += 8;
        let end = pos.saturating_add(size).min(bytes.len());
        if id == b"fmt " && end - pos >= 16 {
            audio_format = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
            channels = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]);
            sample_rate = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]);
            bits_per_sample = u16::from_le_bytes([bytes[pos + 14], bytes[pos + 15]]);
            saw_fmt = true;
        } else if id == b"data" && pcm_bytes.is_none() {
            pcm_bytes = Some(&bytes[pos..end]);
        }
        pos = end.saturating_add(size % 2);
    }

    if !saw_fmt {
        return Err("WAV fmt chunk missing".to_string());
    }
    if audio_format != 1 {
        return Err(format!("Unsupported WAV format tag: {} (expected PCM=1)", audio_format));
    }
    if bits_per_sample != 16 {
        return Err(format!("Unsupported WAV bit depth: {} (expected 16)", bits_per_sample));
    }
    let data = pcm_bytes.ok_or_else(|| "WAV data chunk missing".to_string())?;
    let mut samples = Vec::with_capacity(data.len() / 2);
    for chunk in data.chunks_exact(2) {
        samples.push(i16::from_le_bytes([chunk[0], chunk[1]]));
    }
    Ok((sample_rate, channels, samples))
}

/// Writes interleaved 16-bit PCM samples to a standard RIFF/WAVE file.
pub fn write_wav_pcm16(path: &Path, sample_rate: u32, channels: u16, samples: &[i16]) -> Result<(), String> {
    let data_len_usize = samples
        .len()
        .checked_mul(2)
        .ok_or_else(|| "WAV data exceeds addressable size".to_string())?;
    if data_len_usize > (u32::MAX - 36) as usize {
        return Err("WAV file exceeds 4 GiB RIFF limit".to_string());
    }
    let data_bytes = data_len_usize as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate * channels as u32 * 2;
    let block_align = channels * 2;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, out).map_err(|e| format!("Write WAV failed: {}", e))
}

/// Extracts `[start_s .. end_s]` from a 16-bit PCM WAV file into a standalone WAV clip.
pub fn extract_wav_segment_pcm16(src_wav: &Path, start_s: f64, end_s: f64, out_wav: &Path) -> Result<(), String> {
    let (sr, ch, samples) = read_wav_pcm16(src_wav)?;
    let ch_u = ch.max(1) as usize;
    let total_frames = samples.len() / ch_u;
    let start_f = (start_s.max(0.0) * sr as f64).round() as usize;
    let end_f = ((end_s.max(start_s + 0.5)) * sr as f64).round() as usize;
    let s_clamped = start_f.min(total_frames);
    let e_clamped = end_f.min(total_frames);
    if e_clamped <= s_clamped {
        return Err("Requested audio segment is empty.".to_string());
    }
    write_wav_pcm16(out_wav, sr, ch, &samples[s_clamped * ch_u..e_clamped * ch_u])
}

/// Mixes synthesized stereo cues at their timestamps over optional background stereo PCM with ducking.
#[allow(dead_code)]
pub fn mix_cues_into_stereo_wav(
    base_stereo: Option<Vec<i16>>,
    clips: &[(f64, f64, Vec<i16>)],
    sample_rate: u32,
    bg_duck_gain: f32,
    auto_fit_cue_timing: bool,
) -> Vec<i16> {
    mix_cues_into_stereo_wav_with_mode(base_stereo, clips, sample_rate, bg_duck_gain, auto_fit_cue_timing, false)
}

/// Mixes synthesized stereo cues over background stereo PCM with optional center-channel vocal cancellation.
pub fn mix_cues_into_stereo_wav_with_mode(
    base_stereo: Option<Vec<i16>>,
    clips: &[(f64, f64, Vec<i16>)],
    sample_rate: u32,
    bg_duck_gain: f32,
    auto_fit_cue_timing: bool,
    center_vocal_cancel: bool,
) -> Vec<i16> {
    let max_cue_end_frames = clips
        .iter()
        .map(|(s, e, smp)| {
            let start_f = (*s * sample_rate as f64).round() as usize;
            let clip_f = smp.len() / 2;
            let end_f = (*e * sample_rate as f64).round() as usize;
            start_f + clip_f.max(end_f.saturating_sub(start_f))
        })
        .max()
        .unwrap_or(0);

    let total_frames = base_stereo
        .as_ref()
        .map(|v| v.len() / 2)
        .unwrap_or(0)
        .max(max_cue_end_frames);

    let mut mix: Vec<i32> = if let Some(base) = base_stereo {
        let mut buf: Vec<i32> = base.into_iter().map(|s| s as i32).collect();
        buf.resize(total_frames * 2, 0);
        // Duck or center-vocal-reduce each background frame at most once even when cues overlap.
        let mut ducked = vec![false; total_frames];
        for (start_s, end_s, smp) in clips {
            let sf = (*start_s * sample_rate as f64).round() as usize;
            let ef = (*end_s * sample_rate as f64).round() as usize;
            let clip_end = sf + (smp.len() / 2);
            let duck_end = ef.max(clip_end).min(total_frames);
            for f in sf..duck_end {
                ducked[f] = true;
            }
        }
        for (f, &should_duck) in ducked.iter().enumerate() {
            if !should_duck {
                continue;
            }
            let l = buf[f * 2] as f32;
            let r = buf[f * 2 + 1] as f32;
            if center_vocal_cancel {
                let mid = (l + r) * 0.5 * 0.12;
                let side = (l - r) * 0.5;
                buf[f * 2] = ((mid + side) * bg_duck_gain) as i32;
                buf[f * 2 + 1] = ((mid - side) * bg_duck_gain) as i32;
            } else {
                buf[f * 2] = (l * bg_duck_gain) as i32;
                buf[f * 2 + 1] = (r * bg_duck_gain) as i32;
            }
        }
        buf
    } else {
        vec![0i32; total_frames * 2]
    };

    for (idx, (start_s, _end_s, smp)) in clips.iter().enumerate() {
        let sf = (*start_s * sample_rate as f64).round() as usize;
        let clip_frames = smp.len() / 2;
        if clip_frames == 0 {
            continue;
        }
        let max_avail_frames = if auto_fit_cue_timing {
            if let Some((next_start_s, _, _)) = clips.get(idx + 1) {
                let next_f = (*next_start_s * sample_rate as f64).round() as usize;
                next_f.saturating_sub(sf).max(clip_frames.min(sample_rate as usize / 2))
            } else {
                clip_frames
            }
        } else {
            clip_frames
        };

        let out_frames = if auto_fit_cue_timing && clip_frames > max_avail_frames {
            max_avail_frames
        } else {
            clip_frames
        };

        if out_frames == clip_frames {
            for of in 0..clip_frames {
                let dest_f = sf + of;
                if dest_f >= total_frames {
                    break;
                }
                mix[dest_f * 2] += smp[of * 2] as i32;
                mix[dest_f * 2 + 1] += smp[of * 2 + 1] as i32;
            }
        } else {
            // Pitch-preserving Hann-windowed overlap-add (OLA) time compression.
            let win_len = ((sample_rate as usize) / 40).clamp(256, 2048).min(out_frames.max(2));
            let hop_out = (win_len / 2).max(1);
            let mut acc_l = vec![0.0f32; out_frames];
            let mut acc_r = vec![0.0f32; out_frames];
            let mut w_sum = vec![0.0f32; out_frames];
            let ratio = clip_frames as f64 / out_frames as f64;
            let mut out_pos = 0usize;
            while out_pos < out_frames {
                let in_pos = ((out_pos as f64) * ratio).round() as usize;
                for k in 0..win_len {
                    let dp = out_pos + k;
                    if dp >= out_frames {
                        break;
                    }
                    let sp = (in_pos + k).min(clip_frames - 1);
                    let w = 0.5 - 0.5 * (2.0 * std::f32::consts::PI * k as f32 / win_len as f32).cos();
                    acc_l[dp] += smp[sp * 2] as f32 * w;
                    acc_r[dp] += smp[sp * 2 + 1] as f32 * w;
                    w_sum[dp] += w;
                }
                out_pos += hop_out;
            }
            for of in 0..out_frames {
                let dest_f = sf + of;
                if dest_f >= total_frames {
                    break;
                }
                let norm = w_sum[of].max(1e-4);
                mix[dest_f * 2] += (acc_l[of] / norm).round() as i32;
                mix[dest_f * 2 + 1] += (acc_r[of] / norm).round() as i32;
            }
        }
    }

    mix.into_iter()
        .map(|v| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_roundtrip_preserves_samples_and_format() {
        let tmp = std::env::temp_dir().join("vortex_test_wav_rt.wav");
        let samples = vec![0i16, 1200, -1200, 32000, -32000, 42];
        write_wav_pcm16(&tmp, 48000, 2, &samples).unwrap();
        let (sr, ch, decoded) = read_wav_pcm16(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(sr, 48000);
        assert_eq!(ch, 2);
        assert_eq!(decoded, samples);
    }

    #[test]
    fn mix_cues_ducks_background_and_places_speech_at_timestamp() {
        // 1 second of constant stereo background at 1000 Hz sample rate for test clarity
        let bg = vec![1000i16; 2000];
        let clip = vec![500i16; 200]; // 100 frames at 1000 Hz
        let mixed = mix_cues_into_stereo_wav(Some(bg), &[(0.5, 0.6, clip)], 1000, 0.2, true);
        assert_eq!(mixed[0], 1000); // untouched before 0.5s
        assert_eq!(mixed[500 * 2], 200 + 500); // ducked to 200 + 500 speech = 700
        assert_eq!(mixed[700 * 2], 1000); // untouched after 0.6s
    }

    #[test]
    fn center_vocal_cancel_strips_centered_dialogue_and_preserves_stereo_music() {
        // Centered mono vocal (L=1000, R=1000) vs wide stereo music (L=1000, R=-1000)
        let bg = vec![1000i16, 1000, 1000, -1000];
        let clip = vec![0i16; 4]; // 2 frames
        let mixed = mix_cues_into_stereo_wav_with_mode(Some(bg), &[(0.0, 0.002, clip)], 1000, 1.0, false, true);
        assert!(mixed[0].abs() <= 150); // centered vocal heavily attenuated
        assert_eq!(mixed[2], 1000); // stereo side signal preserved
        assert_eq!(mixed[3], -1000);
    }

    #[test]
    fn extract_wav_segment_and_speaker_tag_parsing_work() {
        assert_eq!(parse_speaker_tag("[SPEAKER_01] Hello there"), (1, "Hello there"));
        assert_eq!(parse_speaker_tag("SPEAKER_02: Hi"), (2, "Hi"));
        assert_eq!(parse_speaker_tag("Plain text"), (0, "Plain text"));

        let src = std::env::temp_dir().join("vortex_test_seg_src.wav");
        let dst = std::env::temp_dir().join("vortex_test_seg_dst.wav");
        let samples = vec![100i16; 2000]; // 1000 frames stereo @ 1000 Hz = 1.0s
        write_wav_pcm16(&src, 1000, 2, &samples).unwrap();
        extract_wav_segment_pcm16(&src, 0.2, 0.7, &dst).unwrap();
        let (sr, ch, seg) = read_wav_pcm16(&dst).unwrap();
        let _ = std::fs::remove_file(&src);
        let _ = std::fs::remove_file(&dst);
        assert_eq!((sr, ch), (1000, 2));
        assert_eq!(seg.len(), 1000); // 0.5s * 1000 Hz * 2 ch
    }
}
