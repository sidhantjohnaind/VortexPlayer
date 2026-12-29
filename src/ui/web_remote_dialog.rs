//! web_remote_dialog.rs — Local Wi-Fi Mobile Phone Web Remote Control Info & Preview

#![allow(dead_code)]

use crate::engine::web_remote::{current_auth_token, current_bound_port, detect_local_ip};
use eframe::egui::{self, Color32, ProgressBar, RichText};

pub struct WebRemoteDialog {
    pub is_open: bool,
    pub cached_lan_ip: Option<String>,
}

impl Default for WebRemoteDialog {
    fn default() -> Self {
        Self {
            is_open: false,
            cached_lan_ip: None,
        }
    }
}

impl WebRemoteDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_remote_url(&mut self) -> Option<String> {
        let port = current_bound_port()?;
        let ip = self.cached_lan_ip.get_or_insert_with(|| {
            detect_local_ip().unwrap_or_else(|| "127.0.0.1".to_string())
        });
        Some(format!("http://{}:{}/?token={}", ip, port, current_auth_token()))
    }

    pub fn render(&mut self, ctx: &egui::Context, player: &crate::engine::Player, stats: &crate::engine::MediaStats) {
        if !self.is_open {
            return;
        }

        let mut open = self.is_open;
        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_web_remote_dialog_window",
            "📱 Mobile Web Remote Control",
            eframe::egui::Vec2::new(660.0, 440.0),
            true,
            &mut open,
            |ui| {
                ui.vertical(|ui| {
                    let bound_port = current_bound_port();
                    let remote_url = self.get_remote_url();

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Built-In LAN HTTP Web Remote")
                                .strong()
                                .size(15.0)
                                .color(Color32::from_rgb(60, 220, 160)),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(port) = bound_port {
                                ui.label(
                                    RichText::new(format!("● LISTENING ON PORT {}", port))
                                        .color(Color32::from_rgb(60, 220, 100))
                                        .strong(),
                                );
                            } else {
                                ui.label(RichText::new("● UNAVAILABLE").color(Color32::GRAY).strong());
                            }
                        });
                    });

                    ui.separator();

                    ui.group(|ui| {
                        if let (Some(port), Some(lan_url)) = (bound_port, remote_url) {
                            let local_url = format!("http://localhost:{}/?token={}", port, current_auth_token());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("📱 Phone / Tablet URL (Same Wi-Fi):").strong());
                                ui.label(RichText::new(&lan_url).strong().size(12.5).color(Color32::from_rgb(255, 210, 90)));
                                if ui.button("📋 Copy").clicked() {
                                    ui.ctx().copy_text(lan_url.clone());
                                }
                                if ui.button("🌐 Open in Browser").clicked() {
                                    crate::ui::subtitle_lookup_dialog::SubtitleLookupDialog::open_url(&local_url);
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Token-authenticated • POST commands • Strict origin validation enabled").small().color(Color32::GRAY));
                            });
                        } else {
                            ui.label(RichText::new("Web Remote HTTP listener could not bind a local TCP port.").color(Color32::from_rgb(255, 160, 100)));
                        }
                    });

                    ui.add_space(8.0);

                    ui.group(|ui| {
                        ui.label(RichText::new("Quick Remote Controller:").strong());
                        egui::Frame::new()
                            .fill(crate::ui::theme::VortexTheme::current_skin().bg_panel)
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.vertical_centered(|ui| {
                                    let filename = if stats.file_path.is_empty() {
                                        "No Media Loaded".to_string()
                                    } else {
                                        std::path::Path::new(&stats.file_path)
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or(&stats.file_path)
                                            .to_string()
                                    };
                                    ui.label(RichText::new(filename).strong().color(Color32::WHITE));

                                    let pos_str = crate::bookmark::format_time(stats.time_pos);
                                    let dur_str = crate::bookmark::format_time(stats.duration);
                                    ui.label(RichText::new(format!("{} / {}", pos_str, dur_str)).small().color(Color32::GRAY));

                                    let pct = if stats.duration > 0.0 {
                                        (stats.time_pos / stats.duration) as f32
                                    } else {
                                        0.0
                                    };
                                    ui.add(ProgressBar::new(pct));

                                    ui.add_space(6.0);

                                    ui.horizontal(|ui| {
                                        if ui.button("⏪ -10s").clicked() {
                                            player.seek_relative(-10.0);
                                        }
                                        let play_label = if stats.is_paused { "▶ PLAY" } else { "⏸ PAUSE" };
                                        if ui.add(egui::Button::new(RichText::new(play_label).strong().color(Color32::WHITE)).fill(Color32::from_rgb(40, 120, 80))).clicked() {
                                            player.toggle_pause();
                                        }
                                        if ui.button("+10s ⏩").clicked() {
                                            player.seek_relative(10.0);
                                        }

                                        ui.add_space(10.0);

                                        if ui.button("🔇 Mute").clicked() {
                                            player.toggle_mute();
                                        }
                                        if ui.button("💬 Subtitles").clicked() {
                                            player.toggle_subtitles();
                                        }
                                        if ui.button("🔊 Audio Track").clicked() {
                                            player.cycle_audio_track();
                                        }
                                    });
                                });
                            });
                    });

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Close").clicked() {
                                self.is_open = false;
                            }
                        });
                    });
                });
            },
        );

        self.is_open = open;
    }
}
