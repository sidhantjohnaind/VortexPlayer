//! video_crop_dialog.rs — Custom Video Crop & Pan-Scan Region Tool (Vortex/VLC style)

#![allow(dead_code)]

use eframe::egui::{self, Color32, RichText, Slider, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CropPreset {
    None,
    Crop16x9From4x3,
    Crop4x3From16x9,
    Crop21x9From16x9,
    Crop1x1Square,
    CropLetterbox,
    Custom,
}

impl CropPreset {
    pub fn display_name(&self) -> &'static str {
        match self {
            CropPreset::None => "No Crop (Original)",
            CropPreset::Crop16x9From4x3 => "16:9 from 4:3 (Pillarbox Crop)",
            CropPreset::Crop4x3From16x9 => "4:3 from 16:9 (Letterbox Crop)",
            CropPreset::Crop21x9From16x9 => "21:9 UltraWide from 16:9",
            CropPreset::Crop1x1Square => "1:1 Square (Instagram)",
            CropPreset::CropLetterbox => "Remove Black Bars (Auto Detect)",
            CropPreset::Custom => "Custom Region",
        }
    }
}

pub struct VideoCropDialog {
    pub is_open: bool,
    pub is_active: bool,
    pub preset: CropPreset,
    pub crop_left: u32,
    pub crop_right: u32,
    pub crop_top: u32,
    pub crop_bottom: u32,
    pub status_message: String,
}

impl Default for VideoCropDialog {
    fn default() -> Self {
        Self {
            is_open: false,
            is_active: false,
            preset: CropPreset::None,
            crop_left: 0, crop_right: 0, crop_top: 0, crop_bottom: 0,
            status_message: "Video crop & pan-scan tool ready.".to_string(),
        }
    }
}

impl VideoCropDialog {
    pub fn new() -> Self { Self::default() }

    pub fn compute_crop_region(&self, video_w: u32, video_h: u32) -> Option<String> {
        if !self.is_active || self.preset == CropPreset::None || video_w == 0 || video_h == 0 {
            return None;
        }
        let crop_w = video_w.saturating_sub(self.crop_left + self.crop_right).max(16);
        let crop_h = video_h.saturating_sub(self.crop_top + self.crop_bottom).max(16);
        Some(format!("{}x{}+{}+{}", crop_w, crop_h, self.crop_left, self.crop_top))
    }

    pub fn apply_to_player(&mut self, player: &crate::engine::Player, video_w: u32, video_h: u32) {
        if !self.is_active || self.preset == CropPreset::None {
            player.set_property_string("video-crop", "");
            self.status_message = "Crop bypassed (original frame).".to_string();
        } else if let Some(crop) = self.compute_crop_region(video_w, video_h) {
            player.set_property_string("video-crop", &crop);
            self.status_message = format!("Applied crop region: {} (source {}x{})", crop, video_w, video_h);
        } else {
            self.status_message = "Open a video first so dimensions are known.".to_string();
        }
    }

    pub fn render(&mut self, ctx: &egui::Context, player: &crate::engine::Player, video_w: u32, video_h: u32) {
        if !self.is_open { return; }
        let mut open = self.is_open;
        crate::ui::native_window::show_native_window(
            ctx,
            "vortex_video_crop_dialog_window",
            "✂️ Video Crop & Pan-Scan Tool",
            eframe::egui::Vec2::new(560.0, 380.0),
            true,
            &mut open,
            |ui| {
                let mut changed = false;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Custom Video Region Crop & Pan-Scan").strong().size(15.0).color(Color32::from_rgb(140, 200, 255)));
                });
                ui.separator();
                ui.group(|ui| {
                    if ui.checkbox(&mut self.is_active, "✂️ Enable Video Crop").changed() { changed = true; }
                    ui.horizontal(|ui| {
                        ui.label("Crop Preset:");
                        egui::ComboBox::from_id_salt("crop_preset")
                            .selected_text(self.preset.display_name())
                            .show_ui(ui, |ui| {
                                for p in [CropPreset::None, CropPreset::Crop16x9From4x3, CropPreset::Crop4x3From16x9, CropPreset::Crop21x9From16x9, CropPreset::Crop1x1Square, CropPreset::CropLetterbox, CropPreset::Custom] {
                                    if ui.selectable_value(&mut self.preset, p, p.display_name()).clicked() {
                                        let vw = if video_w > 0 { video_w } else { 1920 };
                                        let vh = if video_h > 0 { video_h } else { 1080 };
                                        let crop_to_ar = |target_ar: f64| -> (u32, u32, u32, u32) {
                                            let src_ar = vw as f64 / vh as f64;
                                            if src_ar > target_ar {
                                                let keep_w = ((vh as f64 * target_ar).round() as u32).min(vw);
                                                let margin = vw.saturating_sub(keep_w) / 2;
                                                (margin, margin, 0, 0)
                                            } else {
                                                let keep_h = ((vw as f64 / target_ar).round() as u32).min(vh);
                                                let margin = vh.saturating_sub(keep_h) / 2;
                                                (0, 0, margin, margin)
                                            }
                                        };
                                        let (l, r, t, b) = match p {
                                            CropPreset::Crop4x3From16x9 => crop_to_ar(4.0 / 3.0),
                                            CropPreset::Crop16x9From4x3 => crop_to_ar(16.0 / 9.0),
                                            CropPreset::Crop21x9From16x9 => crop_to_ar(21.0 / 9.0),
                                            CropPreset::Crop1x1Square => crop_to_ar(1.0),
                                            CropPreset::CropLetterbox => (0, 0, (vh as f64 * 0.13).round() as u32, (vh as f64 * 0.13).round() as u32),
                                            _ => (0, 0, 0, 0),
                                        };
                                        self.crop_left = l;
                                        self.crop_right = r;
                                        self.crop_top = t;
                                        self.crop_bottom = b;
                                        changed = true;
                                    }
                                }
                            });
                    });
                });
                ui.add_space(4.0);
                ui.group(|ui| {
                    ui.label(RichText::new("Crop Region (pixels)").strong());
                    if ui.add(Slider::new(&mut self.crop_left, 0..=500).text("Left")).changed() { self.preset = CropPreset::Custom; changed = true; }
                    if ui.add(Slider::new(&mut self.crop_right, 0..=500).text("Right")).changed() { self.preset = CropPreset::Custom; changed = true; }
                    if ui.add(Slider::new(&mut self.crop_top, 0..=500).text("Top")).changed() { self.preset = CropPreset::Custom; changed = true; }
                    if ui.add(Slider::new(&mut self.crop_bottom, 0..=500).text("Bottom")).changed() { self.preset = CropPreset::Custom; changed = true; }
                });
                if changed { self.apply_to_player(player, video_w, video_h); }
                ui.add_space(2.0);
                ui.label(RichText::new(&self.status_message).small().color(Color32::from_rgb(140, 190, 220)));
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("↺ Reset Crop").clicked() {
                        *self = Self { is_open: true, ..Self::default() };
                        self.apply_to_player(player, video_w, video_h);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { if ui.button("Close").clicked() { self.is_open = false; } });
                });
        },
        );
        self.is_open = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_crop_region_subtracts_opposite_margins_from_dimensions() {
        let mut dlg = VideoCropDialog::new();
        dlg.is_active = true;
        dlg.preset = CropPreset::Crop4x3From16x9;
        dlg.crop_left = 240;
        dlg.crop_right = 240;
        dlg.crop_top = 0;
        dlg.crop_bottom = 0;
        assert_eq!(dlg.compute_crop_region(1920, 1080).as_deref(), Some("1440x1080+240+0"));

        dlg.preset = CropPreset::CropLetterbox;
        dlg.crop_left = 0;
        dlg.crop_right = 0;
        dlg.crop_top = 140;
        dlg.crop_bottom = 140;
        assert_eq!(dlg.compute_crop_region(1920, 1080).as_deref(), Some("1920x800+0+140"));
        assert_eq!(dlg.compute_crop_region(0, 0), None);
    }
}
