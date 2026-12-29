//! disc_navigation_dialog.rs — DVD / Blu-ray Title Browser, Angle Switcher & Disc Navigation Studio

#![allow(dead_code)]

use eframe::egui::{self, Color32, RichText, ScrollArea, Vec2};
#[cfg(windows)]
use std::os::windows::process::CommandExt;


#[derive(Debug, Clone)]
pub struct DiscTitleInfo {
    pub title_number: u32,
    pub duration_seconds: f64,
    pub chapters_count: usize,
    pub audio_languages: Vec<String>,
    pub subtitle_languages: Vec<String>,
}

pub struct DiscNavigationDialog {
    pub is_open: bool,
    pub disc_path: String,
    pub titles: Vec<DiscTitleInfo>,
    pub selected_title: u32,
    pub current_angle: u32,
    pub total_angles: u32,
}

impl Default for DiscNavigationDialog {
    fn default() -> Self {
        Self {
            is_open: false,
            disc_path: "D:\\".to_string(),
            titles: Vec::new(),
            selected_title: 1,
            current_angle: 1,
            total_angles: 3,
        }
    }
}

impl DiscNavigationDialog {
    pub fn new() -> Self {
        Self::default()
    }

    fn scan_disc_titles(dir: &std::path::Path) -> Vec<DiscTitleInfo> {
        let mut found = Vec::new();
        // Check DVD VIDEO_TS structure
        let video_ts = if dir.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("VIDEO_TS")) {
            dir.to_path_buf()
        } else {
            dir.join("VIDEO_TS")
        };
        if video_ts.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&video_ts) {
                let mut nums: Vec<u32> = entries
                    .flatten()
                    .filter_map(|e| {
                        let name = e.file_name().to_string_lossy().to_ascii_uppercase();
                        if name.starts_with("VTS_") && name.ends_with("_0.IFO") && name.len() >= 12 {
                            name[4..6].parse::<u32>().ok()
                        } else {
                            None
                        }
                    })
                    .collect();
                nums.sort();
                nums.dedup();
                for n in nums {
                    found.push(DiscTitleInfo {
                        title_number: n,
                        duration_seconds: 0.0,
                        chapters_count: 0,
                        audio_languages: Vec::new(),
                        subtitle_languages: Vec::new(),
                    });
                }
            }
        }
        // Check Blu-ray BDMV/PLAYLIST structure
        if found.is_empty() {
            let playlist_dir = if dir.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("BDMV")) {
                dir.join("PLAYLIST")
            } else {
                dir.join("BDMV").join("PLAYLIST")
            };
            if playlist_dir.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&playlist_dir) {
                    let mut nums: Vec<u32> = entries
                        .flatten()
                        .filter_map(|e| {
                            let path = e.path();
                            if path.extension().is_some_and(|x| x.to_string_lossy().eq_ignore_ascii_case("mpls")) {
                                path.file_stem()?.to_string_lossy().parse::<u32>().ok()
                            } else {
                                None
                            }
                        })
                        .collect();
                    nums.sort();
                    for n in nums.into_iter().take(50) {
                        found.push(DiscTitleInfo {
                            title_number: n,
                            duration_seconds: 0.0,
                            chapters_count: 0,
                            audio_languages: Vec::new(),
                            subtitle_languages: Vec::new(),
                        });
                    }
                }
            }
        }
        found
    }

    pub fn format_duration(seconds: f64) -> String {
        let h = (seconds / 3600.0).floor() as u32;
        let m = ((seconds % 3600.0) / 60.0).floor() as u32;
        let s = (seconds % 60.0).round() as u32;
        if h > 0 {
            format!("{:02}:{:02}:{:02}", h, m, s)
        } else {
            format!("{:02}:{:02}", m, s)
        }
    }

    pub fn render(&mut self, ctx: &egui::Context, player: &crate::engine::Player) {
        if !self.is_open {
            return;
        }

        let mut open = self.is_open;
        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_disc_navigation_dialog_window",
            "📀 DVD & Blu-ray Title Browser / Navigation",
            eframe::egui::Vec2::new(700.0, 480.0),
            true,
            &mut open,
            |ui| {
                ui.vertical(|ui| {
                    // Header Bar
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Disc Title Navigation & Angle Control")
                                .strong()
                                .size(15.0)
                                .color(Color32::from_rgb(100, 200, 255)),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("📂 Open VIDEO_TS / BDMV / ISO...").clicked() {
                                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                    self.disc_path = dir.to_string_lossy().to_string();
                                    self.titles = Self::scan_disc_titles(&dir);
                                    if let Some(first) = self.titles.first() {
                                        self.selected_title = first.title_number;
                                    }
                                }
                            }
                        });
                    });

                    ui.separator();

                    ui.horizontal(|ui| {
                        ui.label(format!("Disc Location: {}", self.disc_path));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("⏏ Eject Drive Tray").clicked() {
                                Self::eject_drive(&self.disc_path);
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // Multi-Angle Selector
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📹 Camera Angle Switcher:").strong());
                            for a in 1..=self.total_angles {
                                if ui.selectable_label(self.current_angle == a, format!("Angle {}", a)).clicked() {
                                    self.current_angle = a;
                                    player.set_property_string("angle", &a.to_string());
                                }
                            }
                        });
                    });

                    ui.add_space(6.0);
                    ui.label(RichText::new("Available Disc Titles / Features:").strong());

                    // Titles List
                    ScrollArea::vertical()
                        .max_height(240.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.titles.is_empty() {
                                ui.label(RichText::new("Select a VIDEO_TS / BDMV folder or optical drive above, then click \"Play Main Feature (Title 1)\".").color(Color32::GRAY));
                            }
                            for title in &self.titles {
                                let is_selected = self.selected_title == title.title_number;
                                let bg = if is_selected {
                                    Color32::from_rgb(35, 55, 75)
                                } else if title.title_number % 2 == 0 {
                                    crate::ui::theme::VortexTheme::current_skin().bg_panel
                                } else {
                                    Color32::from_rgb(20, 21, 26)
                                };

                                egui::Frame::new()
                                    .fill(bg)
                                    .inner_margin(egui::Margin::symmetric(8, 6))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if ui.button(format!("▶ Title {}", title.title_number)).clicked() {
                                                self.selected_title = title.title_number;
                                                player.set_property_string("dvd-device", &self.disc_path);
                                                let disc_url = format!("dvd://{}", title.title_number);
                                                player.load_file(&disc_url);
                                                player.play();
                                            }

                                            ui.label(RichText::new(Self::format_duration(title.duration_seconds)).strong().color(Color32::from_rgb(255, 220, 120)));
                                            ui.label(format!("• {} Chapters", title.chapters_count));

                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.label(RichText::new(title.audio_languages.join(" | ")).small().color(Color32::GRAY));
                                            });
                                        });
                                    });
                                ui.add_space(2.0);
                            }
                        });

                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("▶ Play Main Feature (Title 1)").clicked() {
                            player.set_property_string("dvd-device", &self.disc_path);
                            player.load_file("dvd://1");
                            player.play();
                            self.is_open = false;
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

    pub fn eject_drive(_drive_str: &str) {
        #[cfg(windows)]
        {
            let letter = _drive_str
                .chars()
                .next()
                .filter(|c| c.is_ascii_alphabetic())
                .map(|c| c.to_ascii_uppercase())
                .unwrap_or('D');
            let script = format!(
                "(New-Object -com 'Shell.Application').Namespace(17).ParseName('{}:').InvokeVerb('Eject')",
                letter
            );
            std::thread::spawn(move || {
                let _ = std::process::Command::new("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                    .creation_flags(0x08000000)
                    .output();
            });
        }
        #[cfg(target_os = "macos")]
        {
            std::thread::spawn(move || {
                let _ = std::process::Command::new("drutil").arg("eject").output();
            });
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            std::thread::spawn(move || {
                let _ = std::process::Command::new("eject").output();
            });
        }
    }
}
