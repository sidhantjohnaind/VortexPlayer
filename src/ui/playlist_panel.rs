#![allow(dead_code)]

//! playlist_panel.rs — Vortex Multi-Tab Right Sidebar Drawer:
//! 1. Playlist Studio (Default, Albums, Favorites, History, Search, Bottom Action Bar)
//! 2. File Explorer (Drives, Quick Folders, Directory Tree, Double-Click Play, Enqueue)
//! 3. Chapters & Bookmarks (Embedded Chapters, PBF Bookmarks, Instant Jump, Add/Remove)
//! 4. Subtitle Transcript (Dialogue Search, Timestamps, Jump-to-Speech)

use super::theme::VortexTheme;
use crate::bookmark::{format_time, BookmarkManager};
use crate::engine::MediaStats;
use crate::playlist::scanner::is_media_file;
use crate::playlist::{Playlist, PlaylistTab};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerTab {
    #[default]
    Playlist,
    FileBrowser,
    ChaptersBookmarks,
    Subtitles,
}

pub struct PlaylistPanel;

#[derive(Default)]
pub struct PlaylistActions {
    pub play_path: Option<PathBuf>,
    pub enqueue_path: Option<PathBuf>,
    pub play_next_path: Option<PathBuf>,
    pub seek_to: Option<f64>,
    pub add_files: bool,
    pub add_folder: bool,
    pub add_url: bool,
    pub save_playlist: bool,
    pub clear_playlist: bool,
    pub cycle_repeat: bool,
    pub toggle_shuffle: bool,
    pub toggle_detach: bool,
    pub toggle_pin: bool,
    pub close_playlist: bool,
    pub add_bookmark: bool,
    pub delete_bookmark_idx: Option<usize>,
    pub toggle_restore_prev: bool,
    pub order_changed: bool,
}

fn safe_truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() > max_chars {
        let truncated: String = s.chars().take(max_chars.saturating_sub(3)).collect();
        format!("{}...", truncated)
    } else {
        s.to_string()
    }
}

/// Truncate in the middle instead of at the end.
///
/// Episode files usually differ only in their tail ("... - 07.mkv"), so
/// cutting the end off made every row look like the same file.
fn safe_truncate_middle(s: &str, max_chars: usize) -> String {
    crate::ui::safe_truncate_middle(s, max_chars)
}

fn format_duration_vortex(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "--:--".to_string();
    }
    let total_s = secs.round() as u64;
    let h = total_s / 3600;
    let m = (total_s % 3600) / 60;
    let s = total_s % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("00:{:02}:{:02}", m, s)
    }
}

fn get_format_badge_style(ext: &str) -> (Color32, Color32, Color32, &'static str) {
    match ext.to_lowercase().as_str() {
        "flac" => (Color32::from_rgb(18, 48, 28), Color32::from_rgb(38, 105, 58), Color32::from_rgb(90, 220, 130), "FLAC"),
        "mp3" => (Color32::from_rgb(52, 34, 14), Color32::from_rgb(110, 72, 28), Color32::from_rgb(255, 180, 80), "MP3"),
        "wav" => (Color32::from_rgb(18, 38, 56), Color32::from_rgb(35, 78, 115), Color32::from_rgb(100, 180, 255), "WAV"),
        "m4a" | "aac" => (Color32::from_rgb(16, 44, 44), Color32::from_rgb(32, 92, 90), Color32::from_rgb(70, 225, 215), "AAC"),
        "ogg" | "opus" => (Color32::from_rgb(40, 20, 48), Color32::from_rgb(85, 40, 100), Color32::from_rgb(210, 120, 245), "OGG"),
        "mp4" | "mkv" | "avi" | "mov" | "webm" => (Color32::from_rgb(20, 28, 48), Color32::from_rgb(45, 65, 110), Color32::from_rgb(130, 170, 255), "VID"),
        _ => (crate::ui::theme::VortexTheme::current_skin().bg_panel, Color32::from_rgb(48, 52, 64), crate::ui::theme::VortexTheme::current_skin().text_secondary, "AUD"),
    }
}

fn render_search_input(ui: &mut egui::Ui, query: &mut String, hint: &str) {
    let search_avail_w = ui.available_width();
    let has_query = !query.is_empty();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let box_w = if has_query { (search_avail_w - 24.0).max(60.0) } else { search_avail_w };
        egui::Frame::new()
            .fill(Color32::from_rgb(12, 13, 17))
            .stroke(Stroke::new(1.0, Color32::from_rgb(28, 32, 42)))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(6, 3))
            .show(ui, |ui| {
                ui.set_width(box_w - 12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                    ui.label(egui::RichText::new("🔍").size(9.5).color(Color32::from_rgb(110, 115, 130)));
                    ui.add_sized(
                        Vec2::new(ui.available_width(), 18.0),
                        egui::TextEdit::singleline(query)
                            .hint_text(hint)
                            .font(FontId::proportional(11.5))
                            .frame(egui::Frame::NONE),
                    );
                });
            });
        if has_query {
            let clr_btn = egui::Button::new(egui::RichText::new("✕").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_secondary))
                .min_size(Vec2::new(20.0, 24.0));
            if ui.add(clr_btn).on_hover_text("Clear filter").clicked() {
                query.clear();
            }
        }
    });
}

impl PlaylistPanel {
    pub const WIDTH: f32 = 330.0;

    pub fn render(
        ui: &mut egui::Ui,
        playlist: &mut Playlist,
        active_video_path: Option<&str>,
        is_detached: bool,
        is_pinned: bool,
        active_drawer_tab: &mut DrawerTab,
        stats: &MediaStats,
        bookmark_mgr: &BookmarkManager,
        sub_lines: &[(f64, f64, String)],
        browser_dir: &mut PathBuf,
        browser_search: &mut String,
        sub_search: &mut String,
        restore_prev: bool,
    ) -> PlaylistActions {
        let mut actions = PlaylistActions::default();

        if browser_dir.as_os_str().is_empty() {
            *browser_dir = dirs::video_dir()
                .or_else(dirs::download_dir)
                .or_else(dirs::home_dir)
                .unwrap_or_else(|| {
                    if cfg!(windows) {
                        PathBuf::from("C:\\")
                    } else {
                        PathBuf::from("/")
                    }
                });
        }

        if is_detached && *active_drawer_tab != DrawerTab::Playlist {
            *active_drawer_tab = DrawerTab::Playlist;
        }

        ui.vertical(|ui| {
            ui.set_min_height(ui.available_height());
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);

            if is_detached {
                // ── Vortex Standalone Playlist Window Header Tabs ──────────────
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);

                    // Default Tab (Pill Style)
                    let is_default = playlist.active_tab == PlaylistTab::DefaultPlaylist;
                    let tab_txt = format!("Default ({})", playlist.items.len());
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(95.0, 22.0), Sense::click());
                    let bg = if is_default { Color32::from_rgb(26, 28, 35) } else { Color32::from_rgb(8, 9, 12) };
                    ui.painter().rect_filled(r, CornerRadius::same(3), bg);
                    ui.painter().rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, if is_default { Color32::from_rgb(55, 60, 75) } else { crate::ui::theme::VortexTheme::current_skin().bg_panel }), StrokeKind::Inside);
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, tab_txt, FontId::proportional(11.5), if is_default { Color32::WHITE } else { crate::ui::theme::VortexTheme::current_skin().text_secondary });
                    if resp.clicked() {
                        playlist.active_tab = PlaylistTab::DefaultPlaylist;
                    }

                    // "+" Add Tab / Add Files Button
                    let (plus_r, plus_resp) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::click());
                    let plus_bg = if plus_resp.hovered() { crate::ui::theme::VortexTheme::current_skin().bg_panel } else { Color32::from_rgb(8, 9, 12) };
                    ui.painter().rect_filled(plus_r, CornerRadius::same(3), plus_bg);
                    ui.painter().rect_stroke(plus_r, CornerRadius::same(3), Stroke::new(1.0, crate::ui::theme::VortexTheme::current_skin().bg_panel), StrokeKind::Inside);
                    ui.painter().text(plus_r.center(), Align2::CENTER_CENTER, "+", FontId::proportional(13.0), Color32::from_rgb(180, 185, 200));
                    if plus_resp.clicked() {
                        actions.add_files = true;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Close button (✕)
                        let close_btn = egui::Button::new(egui::RichText::new("✕").size(11.5).color(crate::ui::theme::VortexTheme::current_skin().text_secondary))
                            .frame(false);
                        if ui.add(close_btn).on_hover_text("Close Playlist").clicked() {
                            actions.close_playlist = true;
                        }

                        // Dock button
                        let detach_btn = egui::Button::new(egui::RichText::new("Dock").size(10.5));
                        if ui.add(detach_btn).on_hover_text("Dock back into player sidebar").clicked() {
                            actions.toggle_detach = true;
                        }

                        // Pin on Top Button
                        let pin_btn = egui::Button::new(
                            egui::RichText::new(if is_pinned { "★ PIN" } else { "☆ PIN" })
                                .size(10.5)
                                .color(if is_pinned { VortexTheme::current_skin().accent_primary } else { Color32::from_rgb(140, 145, 160) })
                        );
                        if ui.add(pin_btn).on_hover_text(if is_pinned { "Pinned Always on Top" } else { "Pin window always on top" }).clicked() {
                            actions.toggle_pin = true;
                        }
                    });
                });
            } else {
                // ── Docked Sidebar Top Header Bar: 4-Tab Switcher + Refined Window Actions ──────────────
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                    let total_w = ui.available_width();
                    let btn_w = 22.0;
                    let btn_h = 24.0;
                    let action_space = (btn_w * 2.0) + 6.0; // 50px
                    let tab_w = ((total_w - action_space - 6.0) / 4.0).max(42.0);

                    let main_tabs = [
                        (DrawerTab::Playlist, "List"),
                        (DrawerTab::FileBrowser, "Files"),
                        (DrawerTab::ChaptersBookmarks, "Mark"),
                        (DrawerTab::Subtitles, "Subs"),
                    ];

                    for (tab, label) in main_tabs {
                        let is_active = *active_drawer_tab == tab;
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(tab_w, btn_h), Sense::click());
                        let painter = ui.painter();

                        let bg = if is_active {
                            Color32::from_rgb(30, 34, 46)
                        } else if resp.hovered() {
                            Color32::from_rgb(22, 24, 32)
                        } else {
                            Color32::from_rgb(13, 14, 18)
                        };

                        let border_color = if is_active {
                            Color32::from_rgb(56, 64, 86)
                        } else if resp.hovered() {
                            Color32::from_rgb(36, 40, 52)
                        } else {
                            Color32::from_rgb(24, 26, 34)
                        };

                        painter.rect_filled(r, CornerRadius::same(4), bg);
                        painter.rect_stroke(r, CornerRadius::same(4), Stroke::new(1.0, border_color), StrokeKind::Inside);

                        // Elegant active tab indicator: clean gold accent bar at the bottom
                        if is_active {
                            let indicator_r = Rect::from_min_size(
                                Pos2::new(r.min.x + 6.0, r.max.y - 2.0),
                                Vec2::new(r.width() - 12.0, 2.0),
                            );
                            painter.rect_filled(indicator_r, CornerRadius::same(1), VortexTheme::current_skin().accent_primary);
                        }

                        let text_color = if is_active {
                            Color32::WHITE
                        } else if resp.hovered() {
                            Color32::from_rgb(220, 225, 240)
                        } else {
                            Color32::from_rgb(135, 140, 155)
                        };

                        painter.text(
                            Pos2::new(r.center().x, r.center().y - if is_active { 1.0 } else { 0.0 }),
                            Align2::CENTER_CENTER,
                            label,
                            FontId::proportional(11.5),
                            text_color,
                        );

                        if resp.clicked() {
                            *active_drawer_tab = tab;
                        }
                    }

                    ui.add_space(2.0);

                    // Refined Pop Out / Detach (⤢) Button
                    let (det_r, det_resp) = ui.allocate_exact_size(Vec2::new(btn_w, btn_h), Sense::click());
                    let det_bg = if det_resp.hovered() { Color32::from_rgb(34, 38, 50) } else { crate::ui::theme::VortexTheme::current_skin().bg_panel };
                    let det_stroke = if det_resp.hovered() { Color32::from_rgb(60, 68, 88) } else { Color32::from_rgb(28, 31, 40) };
                    ui.painter().rect_filled(det_r, CornerRadius::same(4), det_bg);
                    ui.painter().rect_stroke(det_r, CornerRadius::same(4), Stroke::new(1.0, det_stroke), StrokeKind::Inside);
                    ui.painter().text(
                        det_r.center(),
                        Align2::CENTER_CENTER,
                        "⤢",
                        FontId::proportional(11.5),
                        if det_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(165, 172, 190) },
                    );
                    if det_resp.on_hover_text("Pop out into floating window").clicked() {
                        actions.toggle_detach = true;
                    }

                    // Refined Close (✕) Button
                    let (cls_r, cls_resp) = ui.allocate_exact_size(Vec2::new(btn_w, btn_h), Sense::click());
                    let cls_bg = if cls_resp.hovered() { Color32::from_rgb(130, 32, 32) } else { crate::ui::theme::VortexTheme::current_skin().bg_panel };
                    let cls_stroke = if cls_resp.hovered() { Color32::from_rgb(190, 48, 48) } else { Color32::from_rgb(28, 31, 40) };
                    ui.painter().rect_filled(cls_r, CornerRadius::same(4), cls_bg);
                    ui.painter().rect_stroke(cls_r, CornerRadius::same(4), Stroke::new(1.0, cls_stroke), StrokeKind::Inside);
                    ui.painter().text(
                        cls_r.center(),
                        Align2::CENTER_CENTER,
                        "✕",
                        FontId::proportional(11.5),
                        if cls_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(165, 172, 190) },
                    );
                    if cls_resp.on_hover_text("Close Drawer (F8)").clicked() {
                        actions.close_playlist = true;
                    }
                });
            }

            ui.add_space(2.0);

            match *active_drawer_tab {
                // =========================================================================
                // TAB 1: PLAYLIST STUDIO
                // =========================================================================
                DrawerTab::Playlist => {
                    // Segmented Sub-Tabs
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                        let sub_tabs = [
                            (PlaylistTab::DefaultPlaylist, format!("List ({})", playlist.items.len())),
                            (PlaylistTab::Favorites, format!("★ ({})", playlist.favorites.len())),
                            (PlaylistTab::History, format!("Hist ({})", playlist.history.len())),
                            (PlaylistTab::Smart, "Smart".to_string()),
                        ];

                        let tab_w = ((ui.available_width() - 9.0) / 4.0).max(46.0);
                        let tab_h = 22.0;

                        for (tab, label) in sub_tabs {
                            let is_active = playlist.active_tab == tab;
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(tab_w, tab_h), Sense::click());
                            let painter = ui.painter();

                            let bg = if is_active {
                                Color32::from_rgb(28, 32, 44)
                            } else if resp.hovered() {
                                crate::ui::theme::VortexTheme::current_skin().bg_panel
                            } else {
                                Color32::from_rgb(12, 13, 17)
                            };

                            let border = if is_active {
                                Color32::from_rgb(52, 60, 80)
                            } else if resp.hovered() {
                                Color32::from_rgb(34, 38, 48)
                            } else {
                                crate::ui::theme::VortexTheme::current_skin().bg_panel
                            };

                            painter.rect_filled(r, CornerRadius::same(3), bg);
                            painter.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, border), StrokeKind::Inside);

                            let text_color = if is_active {
                                VortexTheme::current_skin().accent_primary
                            } else if resp.hovered() {
                                Color32::from_rgb(200, 205, 220)
                            } else {
                                crate::ui::theme::VortexTheme::current_skin().text_muted
                            };

                            painter.text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                label,
                                FontId::proportional(10.5),
                                text_color,
                            );

                            if resp.clicked() {
                                playlist.active_tab = tab;
                            }
                        }
                    });

                    // Search & Filter Bar
                    render_search_input(ui, &mut playlist.search_query, "Filter playlist...");

                    if playlist.active_tab == PlaylistTab::Smart {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);
                            for preset in crate::playlist::SmartPreset::ALL {
                                let is_sel = playlist.smart_preset == preset;
                                let btn = egui::Button::new(
                                    egui::RichText::new(preset.label())
                                        .size(9.5)
                                        .color(if is_sel { VortexTheme::current_skin().bg_panel } else { VortexTheme::current_skin().text_secondary }),
                                )
                                .fill(if is_sel { VortexTheme::current_skin().accent_primary } else { Color32::from_rgb(20, 22, 30) })
                                .corner_radius(CornerRadius::same(4));
                                if ui.add(btn).clicked() {
                                    playlist.smart_preset = preset;
                                }
                            }
                        });
                    }

                    if !playlist.play_next_queue.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("⏭ Up Next Queue: {} track(s)", playlist.play_next_queue.queue.len()))
                                    .size(10.0)
                                    .color(VortexTheme::current_skin().accent_primary)
                                    .strong(),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Clear Queue").clicked() {
                                    playlist.play_next_queue.queue.clear();
                                }
                            });
                        });
                    }

                    ui.separator();

                    // Virtualized Track List
                    let queue_offset_h = if !playlist.play_next_queue.is_empty() { 22.0 } else { 0.0 }
                        + if playlist.active_tab == PlaylistTab::Smart { 26.0 } else { 0.0 };
                    let available_h = (ui.available_height() - 62.0 - queue_offset_h).max(80.0);
                    let mut to_remove_idx: Option<usize> = None;
                    let mut to_move_up: Option<usize> = None;
                    let mut to_move_down: Option<usize> = None;
                    let mut drag_move: Option<(usize, usize)> = None;
                    let mut toggle_fav_path: Option<PathBuf> = None;
                    let item_h = 22.0;

                    let can_drag_reorder = playlist.active_tab == PlaylistTab::DefaultPlaylist && playlist.search_query.trim().is_empty();
                    let drag_id = egui::Id::new("vortex_playlist_drag_src");
                    let drag_src_idx: Option<usize> = ui.ctx().data(|d| d.get_temp(drag_id)).flatten();

                    let query = playlist.search_query.trim().to_lowercase();
                    let filtered_indices: Vec<usize> = match playlist.active_tab {
                        PlaylistTab::Favorites => {
                            playlist.favorites.iter().enumerate()
                                .filter(|(_, p)| query.is_empty() || p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase().contains(&query))
                                .map(|(i, _)| i)
                                .collect()
                        }
                        PlaylistTab::History => {
                            playlist.history.iter().enumerate()
                                .filter(|(_, p)| query.is_empty() || p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase().contains(&query))
                                .map(|(i, _)| i)
                                .collect()
                        }
                        PlaylistTab::Smart => {
                            playlist.items.iter().enumerate()
                                .filter(|(_, it)| {
                                    (query.is_empty() || it.title.to_lowercase().contains(&query))
                                        && playlist.smart_preset.matches_item(&it.path, &it.title, it.duration_secs, &playlist.history)
                                })
                                .map(|(i, _)| i)
                                .collect()
                        }
                        _ => {
                            playlist.items.iter().enumerate()
                                .filter(|(_, it)| query.is_empty() || it.title.to_lowercase().contains(&query))
                                .map(|(i, _)| i)
                                .collect()
                        }
                    };

                    let total_rows = filtered_indices.len();

                    egui::ScrollArea::vertical()
                        .max_height(available_h)
                        .auto_shrink([false, false])
                        .show_rows(ui, item_h, total_rows, |ui, row_range| {
                            if total_rows == 0 {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(30.0);
                                    ui.label(egui::RichText::new("Playlist is empty").color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                    ui.label(egui::RichText::new("Drag & drop files or click + ADD").size(10.5).color(Color32::from_rgb(90, 95, 110)));
                                });
                                return;
                            }

                            for row_idx in row_range {
                                let orig_idx = filtered_indices[row_idx];
                                let (item_path, item_title, item_duration_str, is_current) = match playlist.active_tab {
                                    PlaylistTab::Favorites => {
                                        let p = &playlist.favorites[orig_idx];
                                        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("Unknown").to_string();
                                        let is_cur = active_video_path.map(|av| av == p.to_string_lossy()).unwrap_or(false);
                                        let dur_str = if is_cur && stats.duration > 0.0 {
                                            format_duration_vortex(stats.duration)
                                        } else {
                                            "--:--".to_string()
                                        };
                                        (p.clone(), name, dur_str, is_cur)
                                    }
                                    PlaylistTab::History => {
                                        let p = &playlist.history[orig_idx];
                                        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("Unknown").to_string();
                                        let is_cur = active_video_path.map(|av| av == p.to_string_lossy()).unwrap_or(false);
                                        let dur_str = if is_cur && stats.duration > 0.0 {
                                            format_duration_vortex(stats.duration)
                                        } else {
                                            "--:--".to_string()
                                        };
                                        (p.clone(), name, dur_str, is_cur)
                                    }
                                    _ => {
                                        let it = &playlist.items[orig_idx];
                                        let is_cur = playlist.current_index == Some(orig_idx);
                                        let dur_val = if is_cur && stats.duration > 0.0 {
                                            Some(stats.duration)
                                        } else {
                                            it.duration_secs.filter(|s| *s > 0.0)
                                        };
                                        let dur_str = dur_val.map(format_duration_vortex).unwrap_or_else(|| "--:--".to_string());
                                        (it.path.clone(), it.title.clone(), dur_str, is_cur)
                                    }
                                };

                                let sense = if can_drag_reorder { Sense::click_and_drag() } else { Sense::click() };
                                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), item_h), sense);
                                let painter = ui.painter();

                                if can_drag_reorder && resp.drag_started() {
                                    ui.ctx().data_mut(|d| d.insert_temp(drag_id, Some(orig_idx)));
                                }

                                let bg = if Some(orig_idx) == drag_src_idx {
                                    Color32::from_rgb(34, 42, 62)
                                } else if is_current {
                                    Color32::from_rgb(24, 27, 35)
                                } else if resp.hovered() {
                                    crate::ui::theme::VortexTheme::current_skin().bg_panel
                                } else if row_idx % 2 == 1 {
                                    Color32::from_rgb(6, 7, 10)
                                } else {
                                    crate::ui::theme::VortexTheme::current_skin().bg_canvas
                                };

                                painter.rect_filled(rect, CornerRadius::same(2), bg);

                                if can_drag_reorder {
                                    if let Some(src_i) = drag_src_idx {
                                        if resp.hovered() && src_i != orig_idx {
                                            let accent = VortexTheme::current_skin().accent_primary;
                                            let line_y = if src_i < orig_idx { rect.bottom() } else { rect.top() };
                                            painter.line_segment(
                                                [Pos2::new(rect.left() + 2.0, line_y), Pos2::new(rect.right() - 2.0, line_y)],
                                                Stroke::new(2.0, accent),
                                            );
                                            if ui.input(|i| i.pointer.any_released()) {
                                                drag_move = Some((src_i, orig_idx));
                                            }
                                        }
                                    }
                                }

                                if is_current {
                                    painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, Color32::from_rgb(50, 58, 72)), StrokeKind::Inside);
                                }

                                // Format badge icon on the left (e.g. green FLAC badge)
                                let ext = item_path.extension().and_then(|e| e.to_str()).unwrap_or("");
                                let (badge_bg, badge_stroke, badge_text_col, badge_label) = get_format_badge_style(ext);
                                let badge_r = Rect::from_min_size(Pos2::new(rect.left() + 4.0, rect.center().y - 6.0), Vec2::new(22.0, 12.0));
                                painter.rect_filled(badge_r, CornerRadius::same(2), badge_bg);
                                painter.rect_stroke(badge_r, CornerRadius::same(2), Stroke::new(1.0, badge_stroke), StrokeKind::Inside);
                                painter.text(badge_r.center(), Align2::CENTER_CENTER, badge_label, FontId::monospace(7.5), badge_text_col);

                                // Track label with track number prefix matching Vortex: "01. 01 - Title.flac"
                                let display_title = format!("{:02}. {}", orig_idx + 1, item_title);
                                let text_col = if is_current {
                                    Color32::WHITE
                                } else if resp.hovered() {
                                    Color32::from_rgb(240, 242, 248)
                                } else {
                                    Color32::from_rgb(175, 180, 192)
                                };

                                let queued_pos = playlist.play_next_queue.queue.iter().position(|q| q == &item_path);
                                let title_w = rect.width() - if queued_pos.is_some() { 116.0 } else { 80.0 };
                                let truncated = safe_truncate_middle(&display_title, (title_w / 5.2).max(18.0) as usize);
                                painter.text(
                                    Pos2::new(rect.left() + 30.0, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    truncated,
                                    FontId::proportional(11.5),
                                    text_col,
                                );

                                if let Some(qp) = queued_pos {
                                    let q_rect = Rect::from_min_size(Pos2::new(rect.right() - 78.0, rect.center().y - 6.0), Vec2::new(34.0, 12.0));
                                    painter.rect_filled(q_rect, CornerRadius::same(2), Color32::from_rgb(44, 34, 14));
                                    painter.text(q_rect.center(), Align2::CENTER_CENTER, format!("Q#{}", qp + 1), FontId::monospace(7.5), VortexTheme::current_skin().accent_primary);
                                }

                                painter.text(
                                    Pos2::new(rect.right() - 8.0, rect.center().y),
                                    Align2::RIGHT_CENTER,
                                    item_duration_str,
                                    FontId::monospace(10.5),
                                    if is_current { Color32::WHITE } else { crate::ui::theme::VortexTheme::current_skin().text_muted },
                                );

                                if resp.double_clicked() || (resp.clicked() && !resp.dragged() && !ui.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary))) {
                                    if matches!(playlist.active_tab, PlaylistTab::DefaultPlaylist | PlaylistTab::Smart) {
                                        playlist.current_index = Some(orig_idx);
                                    }
                                    actions.play_path = Some(item_path.clone());
                                }

                                resp.context_menu(|ui| {
                                    if ui.button("Play Now").clicked() {
                                        actions.play_path = Some(item_path.clone());
                                        ui.close();
                                    }
                                    if ui.button("⏭ Play Next (Queue)").clicked() {
                                        actions.play_next_path = Some(item_path.clone());
                                        ui.close();
                                    }
                                    let is_fav = playlist.favorites.contains(&item_path);
                                    let fav_text = if is_fav { "Remove from Favorites" } else { "Add to Favorites" };
                                    if ui.button(fav_text).clicked() {
                                        toggle_fav_path = Some(item_path.clone());
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui.button("Reveal in File Explorer").clicked() {
                                        #[cfg(windows)]
                                        {
                                            use std::os::windows::process::CommandExt;
                                            let _ = std::process::Command::new("explorer")
                                                .raw_arg(format!("/select,\"{}\"", item_path.display()))
                                                .spawn();
                                        }
                                        #[cfg(target_os = "macos")]
                                        {
                                            let _ = std::process::Command::new("open")
                                                .arg("-R")
                                                .arg(&item_path)
                                                .spawn();
                                        }
                                        #[cfg(all(unix, not(target_os = "macos")))]
                                        {
                                            if let Some(parent) = item_path.parent() {
                                                let mut cmd = std::process::Command::new("xdg-open");
                                                crate::platform::strip_appimage_env(&mut cmd);
                                                let _ = cmd.arg(parent).spawn();
                                            }
                                        }
                                        ui.close();
                                    }
                                    if ui.button("Copy File Path").clicked() {
                                        ui.ctx().copy_text(item_path.display().to_string());
                                        ui.close();
                                    }
                                    ui.separator();
                                    let is_main_list = matches!(playlist.active_tab, PlaylistTab::DefaultPlaylist | PlaylistTab::Smart);
                                    if is_main_list {
                                        if ui.button("Move Up").clicked() {
                                            to_move_up = Some(orig_idx);
                                            ui.close();
                                        }
                                        if ui.button("Move Down").clicked() {
                                            to_move_down = Some(orig_idx);
                                            ui.close();
                                        }
                                        if ui.button("Remove from List").clicked() {
                                            to_remove_idx = Some(orig_idx);
                                            ui.close();
                                        }
                                    } else if ui.button("Remove from Tab").clicked() {
                                        match playlist.active_tab {
                                            PlaylistTab::Favorites => {
                                                toggle_fav_path = Some(item_path.clone());
                                            }
                                            PlaylistTab::History => {
                                                playlist.history.retain(|p| p != &item_path);
                                            }
                                            _ => {}
                                        }
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui.button("Clear Playlist").clicked() {
                                        actions.clear_playlist = true;
                                        ui.close();
                                    }
                                });
                            }
                        });

                    if ui.input(|i| i.pointer.any_released()) {
                        ui.ctx().data_mut(|d| d.insert_temp(drag_id, Option::<usize>::None));
                    }
                    if let Some((from_i, to_i)) = drag_move {
                        playlist.move_item(from_i, to_i);
                        actions.order_changed = true;
                    }
                    if let Some(idx) = to_remove_idx {
                        if idx < playlist.items.len() {
                            playlist.remove_at(idx);
                            actions.order_changed = true;
                        }
                    }
                    if let Some(idx) = to_move_up {
                        if idx > 0 && idx < playlist.items.len() {
                            playlist.move_item(idx, idx - 1);
                            actions.order_changed = true;
                        }
                    }
                    if let Some(idx) = to_move_down {
                        if idx + 1 < playlist.items.len() {
                            playlist.move_item(idx, idx + 1);
                            actions.order_changed = true;
                        }
                    }
                    if let Some(path) = toggle_fav_path {
                        if let Some(pos) = playlist.favorites.iter().position(|p| p == &path) {
                            playlist.favorites.remove(pos);
                        } else {
                            playlist.favorites.push(path);
                        }
                    }

                    // Bottom Toolbar Group aligned with bottom control bar (height ~48px)
                    egui::Frame::new()
                        .fill(Color32::from_rgb(20, 21, 26))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(34, 38, 48)))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(egui::Margin::symmetric(6, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);
                                // Row 1: Add & Edit operations
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                                    if ui.button(egui::RichText::new("+ ADD").size(10.5)).on_hover_text("Add files to playlist").clicked() {
                                        actions.add_files = true;
                                    }
                                    if ui.button(egui::RichText::new("DIR").size(10.5)).on_hover_text("Add whole folder").clicked() {
                                        actions.add_folder = true;
                                    }
                                    if ui.button(egui::RichText::new("URL").size(10.5)).on_hover_text("Open network stream URL").clicked() {
                                        actions.add_url = true;
                                    }
                                    if ui.button(egui::RichText::new("SAVE").size(10.5)).on_hover_text("Save / Export playlist (M3U8 / DPL)").clicked() {
                                        actions.save_playlist = true;
                                    }
                                    if ui.button(egui::RichText::new("- DEL").size(10.5)).on_hover_text("Clear all tracks").clicked() {
                                        actions.clear_playlist = true;
                                    }
                                    if ui.button(egui::RichText::new("⇅ SORT").size(10.5)).on_hover_text("Sort tracks naturally").clicked() {
                                        playlist.sort_natural();
                                        actions.order_changed = true;
                                    }
                                });
                                // Row 2: Playback mode pills & management
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                                    let rep_label = match playlist.repeat_mode {
                                        crate::playlist::RepeatMode::RepeatAll => "All",
                                        crate::playlist::RepeatMode::RepeatTrack => "One",
                                        crate::playlist::RepeatMode::Off => "Off",
                                    };
                                    let is_rep_active = playlist.repeat_mode != crate::playlist::RepeatMode::Off;
                                    let rep_btn = egui::Button::new(
                                        egui::RichText::new(rep_label)
                                            .size(10.5)
                                            .color(if is_rep_active { VortexTheme::current_skin().accent_primary } else { Color32::from_rgb(160, 165, 175) })
                                    );
                                    if ui.add(rep_btn).on_hover_text("Cycle Repeat Mode").clicked() {
                                        playlist.cycle_repeat_mode();
                                        actions.cycle_repeat = true;
                                    }

                                    let is_shuf_active = playlist.is_shuffle();
                                    let shuf_btn = egui::Button::new(
                                        egui::RichText::new("Shuf")
                                            .size(10.5)
                                            .color(if is_shuf_active { VortexTheme::current_skin().accent_primary } else { Color32::from_rgb(160, 165, 175) })
                                    );
                                    if ui.add(shuf_btn).on_hover_text("Toggle Shuffle Playback").clicked() {
                                        playlist.toggle_shuffle();
                                        actions.toggle_shuffle = true;
                                    }

                                    let restore_btn = egui::Button::new(
                                        egui::RichText::new(if restore_prev { "Prev: ON" } else { "Prev: OFF" })
                                            .size(10.5)
                                            .color(if restore_prev { VortexTheme::current_skin().accent_primary } else { Color32::from_rgb(140, 145, 155) })
                                    );
                                    if ui.add(restore_btn).on_hover_text("Toggle restoring previous playlist on direct launch (switched OFF by default)").clicked() {
                                        actions.toggle_restore_prev = true;
                                    }

                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.button(egui::RichText::new("Clear").size(10.5)).on_hover_text("Remove missing files").clicked() {
                                            playlist.remove_missing_files();
                                            actions.order_changed = true;
                                        }
                                    });
                                });
                            });
                        });
                }

                // =========================================================================
                // TAB 2: BUILT-IN FILE EXPLORER
                // =========================================================================
                DrawerTab::FileBrowser => {
                    // Quick Drive Selector Bar
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                        let fallback_root = if cfg!(windows) {
                            PathBuf::from("C:\\")
                        } else {
                            PathBuf::from("/")
                        };
                        let mut quick_locations: Vec<(&str, PathBuf)> = Vec::new();
                        if cfg!(windows) {
                            quick_locations.push(("C:", PathBuf::from("C:\\")));
                            quick_locations.push(("D:", PathBuf::from("D:\\")));
                        } else {
                            if let Some(home) = dirs::home_dir() {
                                quick_locations.push(("Home", home));
                            }
                            quick_locations.push(("/", PathBuf::from("/")));
                        }
                        quick_locations.push(("Videos", dirs::video_dir().unwrap_or_else(|| fallback_root.clone())));
                        quick_locations.push(("Downloads", dirs::download_dir().unwrap_or(fallback_root)));

                        for (name, path) in quick_locations {
                            if path.exists() {
                                if ui.button(egui::RichText::new(name).size(10.5)).clicked() {
                                    *browser_dir = path;
                                }
                            }
                        }
                    });

                    // Current Path & Up Navigation
                    ui.horizontal(|ui| {
                        if ui.button("⬆ Up").on_hover_text("Go to parent directory").clicked() {
                            if let Some(parent) = browser_dir.parent() {
                                *browser_dir = parent.to_path_buf();
                            }
                        }

                        let folder_name = browser_dir.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or_else(|| browser_dir.to_str().unwrap_or("Root"));
                        ui.label(egui::RichText::new(folder_name).strong().color(VortexTheme::current_skin().accent_primary));
                    });

                    // Search box in current folder
                    render_search_input(ui, browser_search, "Filter files in folder...");

                    ui.separator();

                    // Read Directory Entries (Cached to avoid per-frame disk I/O)
                    let cache_id = ui.id().with("cached_browser_dir_items");
                    let (cached_dir, mut dir_items): (PathBuf, Vec<(PathBuf, bool, String)>) = ui.ctx().data(|d| {
                        d.get_temp(cache_id).unwrap_or_else(|| (PathBuf::new(), Vec::new()))
                    });

                    if cached_dir != *browser_dir {
                        dir_items.clear();
                        if let Ok(entries) = std::fs::read_dir(&*browser_dir) {
                            for entry in entries.flatten() {
                                let p = entry.path();
                                let is_dir = p.is_dir();
                                if is_dir || is_media_file(&p) {
                                    let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                                    dir_items.push((p, is_dir, name));
                                }
                            }
                        }

                        // Sort folders first, then natural sort for files
                        dir_items.sort_by(|a, b| {
                            if a.1 && !b.1 {
                                std::cmp::Ordering::Less
                            } else if !a.1 && b.1 {
                                std::cmp::Ordering::Greater
                            } else {
                                natord::compare(&a.2, &b.2)
                            }
                        });

                        ui.ctx().data_mut(|d| d.insert_temp(cache_id, (browser_dir.clone(), dir_items.clone())));
                    }

                    let filtered_items: Vec<&(PathBuf, bool, String)> = dir_items.iter().filter(|(_, _, name)| {
                        browser_search.is_empty() || name.to_lowercase().contains(&browser_search.to_lowercase())
                    }).collect();

                    let scroll_h = (ui.available_height() - 35.0).max(100.0);
                    let mut next_nav_dir: Option<PathBuf> = None;

                    egui::ScrollArea::vertical()
                        .max_height(scroll_h)
                        .min_scrolled_height(scroll_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if filtered_items.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(30.0);
                                    ui.label(egui::RichText::new("No media files or folders found").color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                });
                                return;
                            }

                            for (item_path, is_dir, name) in filtered_items {
                                ui.horizontal(|ui| {
                                    let icon = if *is_dir { "[DIR]" } else { "▶" };
                                    let text = format!("{} {}", icon, name);
                                    let resp = ui.selectable_label(false, text);

                                    if *is_dir {
                                        if resp.double_clicked() || resp.clicked() {
                                            next_nav_dir = Some(item_path.clone());
                                        }
                                    } else {
                                        if resp.double_clicked() || resp.clicked() {
                                            actions.play_path = Some(item_path.clone());
                                        }
                                        if ui.small_button("+ List").on_hover_text("Enqueue to playlist").clicked() {
                                            actions.enqueue_path = Some(item_path.clone());
                                        }
                                    }
                                });
                            }
                        });

                    if let Some(new_dir) = next_nav_dir {
                        *browser_dir = new_dir;
                    }

                    // Bottom Directory Actions
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("▶ Play All in Folder").clicked() {
                            actions.play_path = Some(browser_dir.clone());
                        }
                        if ui.button("+ Add Folder to List").clicked() {
                            actions.enqueue_path = Some(browser_dir.clone());
                        }
                    });
                }

                // =========================================================================
                // TAB 3: CHAPTERS & BOOKMARKS
                // =========================================================================
                DrawerTab::ChaptersBookmarks => {
                    ui.horizontal(|ui| {
                        if ui.button(egui::RichText::new("➕ Add Bookmark (P)").color(VortexTheme::current_skin().accent_primary).strong()).clicked() {
                            actions.add_bookmark = true;
                        }
                    });

                    ui.separator();

                    let scroll_h = ui.available_height().max(100.0);
                    egui::ScrollArea::vertical()
                        .max_height(scroll_h)
                        .min_scrolled_height(scroll_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // 1. Embedded Video Chapters
                            if !stats.chapters.is_empty() {
                                ui.label(egui::RichText::new("EMBEDDED CHAPTERS").strong().color(Color32::from_rgb(140, 190, 255)));
                                for (idx, ch) in stats.chapters.iter().enumerate() {
                                    let time_str = format_time(ch.time_pos);
                                    let title = if ch.title.is_empty() { format!("Chapter {}", idx + 1) } else { ch.title.clone() };
                                    ui.horizontal(|ui| {
                                        if ui.button(egui::RichText::new(&time_str).monospace().color(VortexTheme::current_skin().accent_primary)).clicked() {
                                            actions.seek_to = Some(ch.time_pos);
                                        }
                                        if ui.selectable_label(false, &title).clicked() {
                                            actions.seek_to = Some(ch.time_pos);
                                        }
                                    });
                                }
                                ui.add_space(8.0);
                                ui.separator();
                            }

                            // 2. User PBF Bookmarks
                            ui.label(egui::RichText::new(format!("USER BOOKMARKS ({})", bookmark_mgr.bookmarks.len())).strong().color(VortexTheme::current_skin().accent_primary));
                            if bookmark_mgr.bookmarks.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(20.0);
                                    ui.label(egui::RichText::new("No bookmarks saved for this media.").color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                    ui.label(egui::RichText::new("Press P or click '+ Add Bookmark'").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                });
                            } else {
                                for (b_idx, bm) in bookmark_mgr.bookmarks.iter().enumerate() {
                                    let time_str = format_time(bm.time_pos);
                                    ui.horizontal(|ui| {
                                        if ui.button(egui::RichText::new(&time_str).monospace().color(VortexTheme::current_skin().accent_primary)).clicked() {
                                            actions.seek_to = Some(bm.time_pos);
                                        }
                                        if ui.selectable_label(false, &bm.title).clicked() {
                                            actions.seek_to = Some(bm.time_pos);
                                        }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.small_button("✕").on_hover_text("Delete bookmark").clicked() {
                                                actions.delete_bookmark_idx = Some(b_idx);
                                            }
                                        });
                                    });
                                }
                            }
                        });
                }

                // =========================================================================
                // TAB 4: SUBTITLE TRANSCRIPT EXPLORER
                // =========================================================================
                DrawerTab::Subtitles => {
                    // Search bar across subtitle dialogue
                    render_search_input(ui, sub_search, "Search dialogue text...");

                    ui.separator();

                    let scroll_h = ui.available_height().max(100.0);
                    egui::ScrollArea::vertical()
                        .max_height(scroll_h)
                        .min_scrolled_height(scroll_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if sub_lines.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(30.0);
                                    ui.label(egui::RichText::new("No subtitle lines loaded").color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                    ui.label(egui::RichText::new("Load an external .srt/.vtt or select a text subtitle track").size(10.5).color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                });
                            } else {
                                let filter_query = sub_search.trim().to_lowercase();
                                let mut count = 0;
                                for (start, _end, text) in sub_lines {
                                    if filter_query.is_empty() || text.to_lowercase().contains(&filter_query) {
                                        count += 1;
                                        let time_str = format_time(*start);
                                        ui.horizontal(|ui| {
                                            if ui.button(egui::RichText::new(&time_str).monospace().size(10.5).color(VortexTheme::current_skin().accent_primary)).clicked() {
                                                actions.seek_to = Some(*start);
                                            }
                                            if ui.selectable_label(false, text).clicked() {
                                                actions.seek_to = Some(*start);
                                            }
                                        });
                                    }
                                }
                                if count == 0 {
                                    ui.label(egui::RichText::new("No dialogue matches your query").color(crate::ui::theme::VortexTheme::current_skin().text_muted));
                                }
                            }
                        });
                }
            }
        });

        actions
    }
}
