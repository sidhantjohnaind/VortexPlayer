use super::theme::VortexTheme;
use crate::capture::{BurstCaptureEngine, CaptureConfig, CaptureFormat};
use crate::engine::Player;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};

pub struct CaptureDialog {
    pub active_tab: String,
    pub is_recording: bool,
    pub open_contact_sheet: bool,
}

impl Default for CaptureDialog {
    fn default() -> Self {
        Self {
            active_tab: "Burst Snapshot".to_string(),
            is_recording: false,
            open_contact_sheet: false,
        }
    }
}

impl CaptureDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn render(
        &mut self,
        ctx: &egui::Context,
        is_open: &mut bool,
        config: &mut CaptureConfig,
        burst: &mut BurstCaptureEngine,
        player: &Player,
    ) -> Option<Rect> {
        if !*is_open {
            return None;
        }

        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_capture_dialog_window",
            "Capture & Recording Studio (Ctrl+S)",
            eframe::egui::Vec2::new(520.0, 380.0),
            false,
            is_open,
            |ui| {
                ui.horizontal(|ui| {
                    let tabs = ["Burst Snapshot", "Contact Sheet", "Video & Stream Recording"];
                    for t in tabs {
                        let is_sel = self.active_tab == t;
                        let color = if is_sel { VortexTheme::current_skin().accent_primary } else { VortexTheme::current_skin().text_secondary };
                        let bg = if is_sel { VortexTheme::current_skin().bg_btn_active } else { Color32::TRANSPARENT };
                        if ui.add(egui::Button::new(RichText::new(t).strong().color(color)).fill(bg)).clicked() {
                            self.active_tab = t.to_string();
                        }
                    }
                });

                ui.separator();

                match self.active_tab.as_str() {
                    "Burst Snapshot" => {
                        ui.label(RichText::new("Continuous Burst Capture").strong().color(VortexTheme::current_skin().accent_primary));
                        ui.horizontal(|ui| {
                            ui.label("Format:");
                            for fmt in CaptureFormat::ALL {
                                ui.radio_value(&mut config.format, fmt, format!("{:?}", fmt));
                            }
                        });

                        ui.horizontal(|ui| {
                            ui.label("Capture Interval (Seconds):");
                            ui.add(egui::Slider::new(&mut config.burst_interval_secs, 0.5..=10.0).suffix("s"));
                        });

                        ui.horizontal(|ui| {
                            ui.label("Save Directory:");
                            ui.label(RichText::new(config.output_dir.to_string_lossy()).monospace().size(10.5));
                            if ui.button("Browse...").clicked() {
                                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                    config.output_dir = dir;
                                }
                            }
                        });

                        ui.separator();
                        let btn_text = if burst.is_running { "⏹ Stop Burst Capture" } else { "▶ Start Burst Capture" };
                        let btn_col = if burst.is_running { Color32::from_rgb(200, 40, 40) } else { VortexTheme::current_skin().accent_primary };
                        if ui.add(egui::Button::new(RichText::new(btn_text).color(btn_col).strong()).min_size(Vec2::new(180.0, 28.0))).clicked() {
                            burst.interval_sec = config.burst_interval_secs;
                            burst.output_dir = config.output_dir.clone();
                            let _ = std::fs::create_dir_all(&config.output_dir);
                            burst.toggle();
                        }
                        if burst.is_running {
                            ui.label(RichText::new(format!("Burst Active — Captured {} frames", burst.frame_counter)).color(VortexTheme::VORTEX_LIME_OSD));
                        }
                    }
                    "Contact Sheet" => {
                        ui.label(RichText::new("Thumbnail Sheet / Contact Sheet").strong().color(VortexTheme::current_skin().accent_primary));
                        ui.label("Generates a structured grid of preview frames across the video duration using FFmpeg.");
                        ui.horizontal(|ui| {
                            ui.label("Grid Columns:");
                            ui.add(egui::DragValue::new(&mut config.contact_sheet_cols).range(2..=8));
                            ui.label("Rows:");
                            ui.add(egui::DragValue::new(&mut config.contact_sheet_rows).range(2..=8));
                        });

                        if ui.button("📸 Open Contact Sheet Generator...").clicked() {
                            self.open_contact_sheet = true;
                        }
                    }
                    "Video & Stream Recording" => {
                        ui.label(RichText::new("Direct Playback & Stream Recorder").strong().color(VortexTheme::current_skin().accent_primary));
                        ui.label(RichText::new("Records the active stream directly into MP4/MKV without re-encoding (lossless container remux via mpv stream-record).").small().color(VortexTheme::current_skin().text_secondary));

                        ui.separator();
                        let rec_text = if self.is_recording { "⏹ Stop Recording" } else { "⏺ Start Video Recording" };
                        let rec_col = if self.is_recording { Color32::from_rgb(200, 40, 40) } else { Color32::from_rgb(40, 180, 80) };
                        if ui.add(egui::Button::new(RichText::new(rec_text).color(rec_col).strong()).min_size(Vec2::new(200.0, 30.0))).clicked() {
                            self.is_recording = !self.is_recording;
                            if self.is_recording {
                                let _ = std::fs::create_dir_all(&config.output_dir);
                                let out_path = config.output_dir.join(format!("Record_{}.mp4", chrono::Utc::now().format("%Y%m%d_%H%M%S")));
                                player.set_property_string("stream-record", &out_path.to_string_lossy());
                            } else {
                                player.set_property_string("stream-record", "");
                            }
                        }
                    }
                    _ => {}
                }
        },
        );
        None
    }
}
