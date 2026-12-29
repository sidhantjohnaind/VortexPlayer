//! iptv_guide_dialog.rs — IPTV Channel Manager & EPG (Electronic Program Guide) Schedule Browser Dialog

#![allow(dead_code)]

use eframe::egui::{self, Color32, ProgressBar, RichText, ScrollArea, Vec2};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct EpgProgram {
    pub title: String,
    pub description: String,
    pub start_time: String,
    pub end_time: String,
    pub progress: f32,
}

#[derive(Debug, Clone)]
pub struct ChannelItem {
    pub name: String,
    pub group: String,
    pub url: String,
    pub logo: Option<String>,
    pub epg_now: EpgProgram,
    pub epg_next: EpgProgram,
}

pub struct IptvGuideDialog {
    pub is_open: bool,
    pub channels: Vec<ChannelItem>,
    pub selected_channel_idx: Option<usize>,
    pub search_query: String,
    pub selected_group: String,
    pub m3u_url_input: String,
    pub status_message: String,
}

impl Default for IptvGuideDialog {
    fn default() -> Self {
        let sample_channels = vec![
            ChannelItem {
                name: "NASA TV Public / ISS Live".to_string(),
                group: "Documentary".to_string(),
                url: "https://ntv1.akamaized.net/hls/live/2014075/NASA-NTV1-HLS/master.m3u8".to_string(),
                logo: None,
                epg_now: EpgProgram {
                    title: "Live HLS Feed".to_string(),
                    description: "NASA Television live HLS stream.".to_string(),
                    start_time: "--:--".to_string(),
                    end_time: "--:--".to_string(),
                    progress: 0.0,
                },
                epg_next: EpgProgram {
                    title: "Scheduled Broadcast".to_string(),
                    description: "Load an XMLTV/M3U playlist for extended program info.".to_string(),
                    start_time: "--:--".to_string(),
                    end_time: "--:--".to_string(),
                    progress: 0.0,
                },
            },
            ChannelItem {
                name: "Red Bull TV Action Sports".to_string(),
                group: "Sports".to_string(),
                url: "https://rbmn-live.akamaized.net/hls/live/590964/BoRB-AT/master.m3u8".to_string(),
                logo: None,
                epg_now: EpgProgram {
                    title: "Live HLS Feed".to_string(),
                    description: "Red Bull TV live global sports stream.".to_string(),
                    start_time: "--:--".to_string(),
                    end_time: "--:--".to_string(),
                    progress: 0.0,
                },
                epg_next: EpgProgram {
                    title: "Scheduled Broadcast".to_string(),
                    description: "Load an M3U playlist for additional channels.".to_string(),
                    start_time: "--:--".to_string(),
                    end_time: "--:--".to_string(),
                    progress: 0.0,
                },
            },
            ChannelItem {
                name: "Bloomberg Financial TV".to_string(),
                group: "News".to_string(),
                url: "https://liveproduseast.global.ssl.fastly.net/us/Channel-USTV-AWS-virginia-1/live.m3u8".to_string(),
                logo: None,
                epg_now: EpgProgram {
                    title: "Live HLS Feed".to_string(),
                    description: "Bloomberg Television live financial news stream.".to_string(),
                    start_time: "--:--".to_string(),
                    end_time: "--:--".to_string(),
                    progress: 0.0,
                },
                epg_next: EpgProgram {
                    title: "Scheduled Broadcast".to_string(),
                    description: "Load an M3U playlist for additional channels.".to_string(),
                    start_time: "--:--".to_string(),
                    end_time: "--:--".to_string(),
                    progress: 0.0,
                },
            },
        ];

        Self {
            is_open: false,
            channels: sample_channels,
            selected_channel_idx: Some(0),
            search_query: String::new(),
            selected_group: "All".to_string(),
            m3u_url_input: String::new(),
            status_message: String::new(),
        }
    }
}

impl IptvGuideDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn render(&mut self, ctx: &egui::Context, player: &crate::engine::Player) {
        if !self.is_open {
            return;
        }

        let mut open = self.is_open;
        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_iptv_guide_dialog_window",
            "📺 IPTV Channel Guide & EPG Browser (Ctrl+I)",
            eframe::egui::Vec2::new(820.0, 540.0),
            true,
            &mut open,
            |ui| {
                ui.vertical(|ui| {
                    // Header Bar
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("IPTV Digital Broadcast & EPG Program Guide")
                                .strong()
                                .size(15.0)
                                .color(Color32::from_rgb(120, 220, 180)),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("📂 Load M3U Playlist").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("M3U Playlist", &["m3u", "m3u8"])
                                    .pick_file()
                                {
                                    self.load_m3u_file(&path);
                                }
                            }
                        });
                    });

                    ui.separator();

                    // Search & Category Bar
                    ui.horizontal(|ui| {
                        ui.label("🔍 Search:");
                        ui.add(egui::TextEdit::singleline(&mut self.search_query).desired_width(180.0));

                        ui.add_space(8.0);
                        ui.label("Category:");
                        egui::ComboBox::from_id_salt("iptv_category_combo")
                            .selected_text(&self.selected_group)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.selected_group, "All".to_string(), "All Channels");
                                ui.selectable_value(&mut self.selected_group, "News".to_string(), "News");
                                ui.selectable_value(&mut self.selected_group, "Sports".to_string(), "Sports");
                                ui.selectable_value(&mut self.selected_group, "Documentary".to_string(), "Documentary");
                                ui.selectable_value(&mut self.selected_group, "Movies".to_string(), "Movies");
                                ui.selectable_value(&mut self.selected_group, "Entertainment".to_string(), "Entertainment");
                            });
                    });

                    ui.add_space(6.0);

                    // Main split area: Channel list (left) & EPG details (right)
                    ui.columns(2, |cols| {
                        // Left Column: Channel List
                        cols[0].vertical(|ui| {
                            ui.label(RichText::new("Channels").strong());
                            ui.add_space(2.0);

                            ScrollArea::vertical()
                                .max_height(380.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let query = self.search_query.to_lowercase();
                                    for (idx, ch) in self.channels.iter().enumerate() {
                                        if self.selected_group != "All" && ch.group != self.selected_group {
                                            continue;
                                        }
                                        if !query.is_empty() && !ch.name.to_lowercase().contains(&query) {
                                            continue;
                                        }

                                        let is_selected = self.selected_channel_idx == Some(idx);
                                        let bg = if is_selected {
                                            Color32::from_rgb(40, 70, 60)
                                        } else if idx % 2 == 0 {
                                            Color32::from_rgb(25, 27, 30)
                                        } else {
                                            Color32::from_rgb(20, 22, 25)
                                        };

                                        egui::Frame::new()
                                            .fill(bg)
                                            .inner_margin(egui::Margin::symmetric(8, 6))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(format!("{:02}.", idx + 1)).color(Color32::GRAY).small());
                                                    if ui.selectable_label(is_selected, &ch.name).clicked() {
                                                        self.selected_channel_idx = Some(idx);
                                                    }
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        ui.label(RichText::new(&ch.group).small().color(Color32::from_rgb(140, 180, 160)));
                                                    });
                                                });
                                            });
                                        ui.add_space(2.0);
                                    }
                                });
                        });

                        // Right Column: EPG Schedule Viewer
                        cols[1].vertical(|ui| {
                            ui.label(RichText::new("EPG Electronic Program Schedule").strong());
                            ui.add_space(4.0);

                            if let Some(idx) = self.selected_channel_idx {
                                if let Some(ch) = self.channels.get(idx) {
                                    // Channel Banner
                                    ui.group(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(&ch.name).strong().size(15.0).color(Color32::WHITE));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if ui.add(egui::Button::new(RichText::new("▶ Tune Channel").strong().color(Color32::WHITE)).fill(Color32::from_rgb(30, 130, 80))).clicked() {
                                                    player.load_file(&ch.url);
                                                    player.play();
                                                }
                                            });
                                        });
                                        ui.label(RichText::new(&ch.url).small().color(Color32::GRAY));
                                    });


                                    ui.add_space(8.0);

                                    // Stream Details
                                    ui.group(|ui| {
                                        ui.label(RichText::new("🔴 LIVE STREAM").strong().color(Color32::from_rgb(255, 90, 90)));
                                        ui.label(RichText::new(&ch.epg_now.title).strong().size(13.0).color(Color32::from_rgb(255, 230, 120)));
                                        ui.label(RichText::new(&ch.epg_now.description).small().color(Color32::from_rgb(180, 180, 190)));
                                    });
                                }
                            } else {
                                ui.label("Select a channel to view its program guide.");
                            }
                        });
                    });

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(format!("Total IPTV Channels: {}", self.channels.len()));
                        if !self.status_message.is_empty() {
                            ui.label(RichText::new(&self.status_message).small().color(Color32::from_rgb(255, 160, 120)));
                        }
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

    fn load_m3u_file(&mut self, path: &PathBuf) {
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                self.status_message = format!("Failed to read M3U playlist: {}", e);
                return;
            }
        };
        {
            let mut new_channels = Vec::new();
            let mut current_name = String::new();
            let mut current_group = "General".to_string();

            for line in content.strip_prefix('\u{feff}').unwrap_or(&content).lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("#EXTINF:") {
                    if let Some(comma) = trimmed.rfind(',') {
                        current_name = trimmed[comma + 1..].trim().to_string();
                    }
                    if let Some(grp) = trimmed.find("group-title=\"") {
                        let rem = &trimmed[grp + 13..];
                        if let Some(end) = rem.find('\"') {
                            current_group = rem[..end].to_string();
                        }
                    }
                } else if !trimmed.is_empty() && !trimmed.starts_with('#') {
                    new_channels.push(ChannelItem {
                        name: if current_name.is_empty() { "IPTV Stream".to_string() } else { current_name.clone() },
                        group: current_group.clone(),
                        url: trimmed.to_string(),
                        logo: None,
                        epg_now: EpgProgram {
                            title: "Live Stream".to_string(),
                            description: "No XMLTV EPG schedule loaded for this channel.".to_string(),
                            start_time: "--:--".to_string(),
                            end_time: "--:--".to_string(),
                            progress: 0.0,
                        },
                        epg_next: EpgProgram {
                            title: "No schedule".to_string(),
                            description: "Load an EPG source for upcoming programs.".to_string(),
                            start_time: "--:--".to_string(),
                            end_time: "--:--".to_string(),
                            progress: 0.0,
                        },
                    });
                    current_name.clear();
                    current_group = "General".to_string();
                }
            }

            if !new_channels.is_empty() {
                self.status_message = format!("Loaded {} channels.", new_channels.len());
                self.channels = new_channels;
                self.selected_channel_idx = Some(0);
            } else {
                self.status_message = "No playable channels found in M3U file.".to_string();
            }
        }
    }
}
