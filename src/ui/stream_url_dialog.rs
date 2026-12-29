use super::theme::VortexTheme;
use crate::config::AppConfig;
use crate::engine::Player;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Rect, RichText, Stroke, Vec2};
use std::sync::mpsc::{channel, Receiver};

#[derive(Debug, Clone)]
pub struct FetchedFormat {
    pub format_id: String,
    pub label: String,
    pub selector: String,
}

pub enum FormatProbeResult {
    Success { title: String, formats: Vec<FetchedFormat> },
    Error(String),
}

pub struct StreamUrlDialog {
    pub url: String,
    pub user_agent: String,
    pub referer: String,
    pub ytdl_format: String,
    pub is_probing: bool,
    pub probed_title: String,
    pub fetched_formats: Vec<FetchedFormat>,
    pub probe_error: Option<String>,
    probe_rx: Option<Receiver<FormatProbeResult>>,
}

impl Default for StreamUrlDialog {
    fn default() -> Self {
        Self {
            url: String::new(),
            user_agent: String::new(),
            referer: String::new(),
            ytdl_format: "bestvideo+bestaudio/best".to_string(),
            is_probing: false,
            probed_title: String::new(),
            fetched_formats: Vec::new(),
            probe_error: None,
            probe_rx: None,
        }
    }
}

impl StreamUrlDialog {
    pub fn new() -> Self {
        Self::default()
    }

    fn start_format_probe(&mut self, url: &str, cookies_file: &str) {
        let target_url = url.trim().to_string();
        if target_url.is_empty() {
            return;
        }
        let lower_url = target_url.to_ascii_lowercase();
        let allowed_scheme = [
            "http://", "https://", "rtsp://", "rtsps://", "rtmp://", "rtmps://", "mms://",
            "mmsh://", "udp://",
        ]
        .iter()
        .any(|s| lower_url.starts_with(s));
        if !allowed_scheme || target_url.chars().any(|c| c.is_control()) {
            self.probe_error = Some("Unsupported URL scheme (use http/https/rtsp/rtmp/mms/udp).".to_string());
            return;
        }
        let cookies = cookies_file.trim().to_string();
        let (tx, rx) = channel();
        self.probe_rx = Some(rx);
        self.is_probing = true;
        self.probe_error = None;
        self.fetched_formats.clear();
        self.probed_title.clear();

        std::thread::spawn(move || {
            let mut cmd = crate::platform::silent_command("yt-dlp");
            cmd.args([
                "-J",
                "--no-playlist",
                "--no-warnings",
                "--skip-download",
                "--socket-timeout",
                "15",
            ]);
            if !cookies.is_empty() {
                cmd.args(["--cookies", &cookies]);
            }
            cmd.arg("--").arg(&target_url);
            cmd.stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(_) => {
                    let _ = tx.send(FormatProbeResult::Error("yt-dlp executable was not found in PATH".to_string()));
                    return;
                }
            };
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(25);
            let out_result = loop {
                match child.try_wait() {
                    Ok(Some(_)) => break child.wait_with_output(),
                    Ok(None) => {
                        if std::time::Instant::now() >= deadline {
                            let _ = child.kill();
                            let _ = child.wait();
                            let _ = tx.send(FormatProbeResult::Error("yt-dlp timed out after 25s".to_string()));
                            return;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(80));
                    }
                    Err(e) => break Err(e),
                }
            };

            match out_result {
                Ok(out) if out.status.success() => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    match serde_json::from_str::<serde_json::Value>(&stdout) {
                        Ok(json) => {
                            let title = json["title"].as_str().unwrap_or("Stream Ready").to_string();
                            let mut seen_heights = std::collections::HashSet::new();
                            let mut options: Vec<(i64, FetchedFormat)> = Vec::new();
                            if let Some(arr) = json["formats"].as_array() {
                                for f in arr {
                                    let vcodec = f["vcodec"].as_str().unwrap_or("none");
                                    let acodec = f["acodec"].as_str().unwrap_or("none");
                                    let fmt_id = f["format_id"].as_str().unwrap_or("");
                                    let ext = f["ext"].as_str().unwrap_or("mp4");
                                    if fmt_id.is_empty() || vcodec == "none" {
                                        continue;
                                    }
                                    let height = f["height"].as_i64().unwrap_or(0);
                                    if height <= 0 || !seen_heights.insert(height) {
                                        continue;
                                    }
                                    let fps = f["fps"].as_f64().unwrap_or(0.0);
                                    let fps_str = if fps >= 50.0 { format!("{}fps", fps.round() as i32) } else { String::new() };
                                    let sel = if acodec == "none" {
                                        format!("{}+bestaudio/best[height<={}]", fmt_id, height)
                                    } else {
                                        fmt_id.to_string()
                                    };
                                    let label = format!("{}p {} ({})", height, fps_str, ext).replace("  ", " ");
                                    options.push((
                                        height,
                                        FetchedFormat {
                                            format_id: fmt_id.to_string(),
                                            label,
                                            selector: sel,
                                        },
                                    ));
                                }
                            }
                            options.sort_by(|a, b| b.0.cmp(&a.0));
                            let mut formats: Vec<FetchedFormat> = options.into_iter().map(|(_, f)| f).collect();
                            formats.push(FetchedFormat {
                                format_id: "bestaudio".to_string(),
                                label: "Audio Only (Best)".to_string(),
                                selector: "bestaudio/best".to_string(),
                            });
                            let _ = tx.send(FormatProbeResult::Success { title, formats });
                        }
                        Err(e) => {
                            let _ = tx.send(FormatProbeResult::Error(format!("JSON parse failed: {}", e)));
                        }
                    }
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("yt-dlp failed").to_string();
                    let _ = tx.send(FormatProbeResult::Error(err));
                }
                Err(_) => {
                    let _ = tx.send(FormatProbeResult::Error("yt-dlp executable was not found in PATH".to_string()));
                }
            }
        });
    }

    pub fn render(
        &mut self,
        ctx: &egui::Context,
        is_open: &mut bool,
        player: &Player,
        config: &mut AppConfig,
    ) -> Option<Rect> {
        if !*is_open {
            return None;
        }

        if let Some(ref rx) = self.probe_rx {
            match rx.try_recv() {
                Ok(res) => {
                    self.is_probing = false;
                    self.probe_rx = None;
                    match res {
                        FormatProbeResult::Success { title, formats } => {
                            self.probed_title = title;
                            self.fetched_formats = formats;
                        }
                        FormatProbeResult::Error(e) => {
                            self.probe_error = Some(e);
                        }
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.is_probing = false;
                    self.probe_rx = None;
                    self.probe_error = Some("Format probe terminated unexpectedly.".to_string());
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    if self.is_probing {
                        ctx.request_repaint_after(std::time::Duration::from_millis(120));
                    }
                }
            }
        }

        let mut should_close = false;
        let skin = VortexTheme::current_skin();

        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_stream_url_dialog_window",
            "Open Network Stream / URL (Ctrl+U)",
            eframe::egui::Vec2::new(500.0, 440.0),
            false,
            is_open,
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);

                ui.label(RichText::new("Enter direct URL, HLS, DASH, RTSP, or Online Stream (YouTube / Twitch):").color(skin.text_secondary));

                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.url)
                            .desired_width(355.0)
                            .hint_text("https://... or rtsp://... or m3u8 stream"),
                    );
                    let probe_btn = ui.add_enabled(
                        !self.is_probing && !self.url.trim().is_empty(),
                        egui::Button::new(if self.is_probing { "Fetching..." } else { "🔍 Formats" }),
                    );
                    if probe_btn.on_hover_text("Query available resolutions & codecs via yt-dlp").clicked() {
                        let url_copy = self.url.clone();
                        let cookies_copy = config.ytdl_cookies_file.clone();
                        self.start_format_probe(&url_copy, &cookies_copy);
                    }
                });

                if !self.probed_title.is_empty() {
                    ui.label(RichText::new(format!("Title: {}", self.probed_title)).size(11.5).strong().color(skin.accent_primary));
                }
                if let Some(ref err) = self.probe_error {
                    ui.label(RichText::new(format!("⚠ {}", err)).size(11.0).color(Color32::from_rgb(245, 110, 110)));
                }

                // Quick Quality Pills (populated live from yt-dlp or presets)
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                    ui.label(RichText::new("Quality:").size(11.0).color(skin.text_muted));
                    if !self.fetched_formats.is_empty() {
                        for fmt in &self.fetched_formats {
                            let is_sel = self.ytdl_format == fmt.selector;
                            if ui
                                .selectable_label(is_sel, &fmt.label)
                                .on_hover_text(format!("yt-dlp format ID: {} | {}", fmt.format_id, fmt.selector))
                                .clicked()
                            {
                                self.ytdl_format = fmt.selector.clone();
                            }
                        }
                    } else {
                        for &(label, sel) in &[
                            ("Best", "bestvideo+bestaudio/best"),
                            ("2160p", "bestvideo[height<=2160]+bestaudio/best[height<=2160]"),
                            ("1080p", "bestvideo[height<=1080]+bestaudio/best[height<=1080]"),
                            ("720p", "bestvideo[height<=720]+bestaudio/best[height<=720]"),
                            ("Audio Only", "bestaudio/best"),
                        ] {
                            let is_sel = self.ytdl_format == sel;
                            if ui.selectable_label(is_sel, label).clicked() {
                                self.ytdl_format = sel.to_string();
                            }
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.checkbox(&mut config.ytdl_sponsorblock_enabled, "SponsorBlock markers (yt-dlp)");
                    if !config.ytdl_cookies_file.trim().is_empty() {
                        ui.label(RichText::new("• Cookies active").size(10.5).color(Color32::from_rgb(90, 220, 140)));
                    }
                });

                ui.collapsing("Advanced Network, Auth & Stream Settings", |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Stream Quality / Format:");
                        ui.add(egui::TextEdit::singleline(&mut self.ytdl_format).desired_width(260.0));
                    });

                    ui.horizontal(|ui| {
                        ui.label("yt-dlp Cookies (.txt): ");
                        ui.add(egui::TextEdit::singleline(&mut config.ytdl_cookies_file).desired_width(200.0).hint_text("Optional cookies.txt"));
                        if ui.button("Browse").clicked() {
                            if let Some(p) = rfd::FileDialog::new().add_filter("Cookies", &["txt"]).pick_file() {
                                config.ytdl_cookies_file = p.to_string_lossy().to_string();
                            }
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Custom User-Agent:");
                        ui.add(egui::TextEdit::singleline(&mut self.user_agent).desired_width(260.0));
                    });

                    ui.horizontal(|ui| {
                        ui.label("HTTP Referer:");
                        ui.add(egui::TextEdit::singleline(&mut self.referer).desired_width(260.0));
                    });
                });

                ui.separator();

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Cancel").clicked() {
                        should_close = true;
                    }

                    let play_btn = egui::Button::new(RichText::new("▶ Play Stream").strong().color(skin.bg_panel))
                        .fill(skin.accent_primary)
                        .corner_radius(CornerRadius::same(5))
                        .stroke(Stroke::NONE);
                    if ui.add(play_btn).clicked() {
                        let trimmed = self.url.trim();
                        if !trimmed.is_empty() && !trimmed.chars().any(|c| c.is_control()) {
                            let lower = trimmed.to_ascii_lowercase();
                            let allowed = lower.starts_with("http://")
                                || lower.starts_with("https://")
                                || lower.starts_with("rtmp://")
                                || lower.starts_with("rtmps://")
                                || lower.starts_with("rtsp://")
                                || lower.starts_with("rtsps://")
                                || lower.starts_with("mms://")
                                || lower.starts_with("udp://");
                            if allowed {
                                let fmt = self.ytdl_format.trim();
                                if !fmt.is_empty() && fmt != config.ytdl_format {
                                    config.ytdl_format = fmt.to_string();
                                    let _ = config.save();
                                }
                                player.apply_ytdl_options(config);
                                if !self.user_agent.trim().is_empty() {
                                    player.set_property_string("user-agent", self.user_agent.trim());
                                }
                                if !self.referer.trim().is_empty() {
                                    player.set_property_string("referrer", self.referer.trim());
                                }
                                player.load_file(trimmed);
                                should_close = true;
                            } else {
                                self.probe_error = Some("Unsupported URL scheme (use http, https, rtsp, rtmp, mms, or udp).".to_string());
                            }
                        }
                    }
                });
            },
        );

        if should_close {
            *is_open = false;
        }

        None
    }
}
