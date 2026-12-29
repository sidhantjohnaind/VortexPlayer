use super::theme::VortexTheme;
use crate::engine::MediaStats;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

const DB_FLOOR: f32 = -60.0;
const HISTORY_LEN: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualizerMode {
    FftSpectrum,
    Oscilloscope,
    Vectorscope,
    LufsMeter,
}

impl VisualizerMode {
    pub const ALL: [VisualizerMode; 4] = [
        VisualizerMode::FftSpectrum,
        VisualizerMode::Oscilloscope,
        VisualizerMode::Vectorscope,
        VisualizerMode::LufsMeter,
    ];

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::FftSpectrum => "FFT Spectrum Analyzer",
            Self::Oscilloscope => "Audio Oscilloscope",
            Self::Vectorscope => "Stereo Vectorscope",
            Self::LufsMeter => "Multi-Channel Level Meter",
        }
    }

    pub fn short_name(&self) -> &'static str {
        match self {
            Self::FftSpectrum => "CH BAR",
            Self::Oscilloscope => "SCOPE",
            Self::Vectorscope => "BALANCE",
            Self::LufsMeter => "dBFS",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::FftSpectrum => Self::Oscilloscope,
            Self::Oscilloscope => Self::Vectorscope,
            Self::Vectorscope => Self::LufsMeter,
            Self::LufsMeter => Self::FftSpectrum,
        }
    }
}

pub struct VisualizerSuite {
    pub mode: VisualizerMode,
    pub is_visible: bool,
    pub bands: [f32; 8],
    pub peaks: [f32; 8],
    pub history_l: [f32; HISTORY_LEN],
    pub history_r: [f32; HISTORY_LEN],
    history_cursor: usize,
    pub momentary_db: f32,
    pub short_term_db: f32,
    pub peak_hold_db: f32,
}

impl Default for VisualizerSuite {
    fn default() -> Self {
        Self {
            mode: VisualizerMode::FftSpectrum,
            is_visible: false,
            bands: [0.0; 8],
            peaks: [0.0; 8],
            history_l: [0.0; HISTORY_LEN],
            history_r: [0.0; HISTORY_LEN],
            history_cursor: 0,
            momentary_db: -90.0,
            short_term_db: -90.0,
            peak_hold_db: -90.0,
        }
    }
}

impl VisualizerSuite {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toggle(&mut self) {
        self.is_visible = !self.is_visible;
    }

    pub fn cycle_mode(&mut self) -> VisualizerMode {
        self.mode = self.mode.next();
        self.mode
    }

    fn db_to_norm(db: f32) -> f32 {
        ((db - DB_FLOOR) / -DB_FLOOR).clamp(0.0, 1.0)
    }

    pub fn render(&mut self, ui: &mut egui::Ui, rect: Rect, stats: &MediaStats) {
        if !self.is_visible {
            return;
        }

        let painter = ui.painter();
        let is_playing = !stats.is_paused && !stats.is_idle && !stats.is_muted;
        let skin = VortexTheme::current_skin();
        let accent = skin.accent_primary;
        let ch_count = (stats.audio_channels as usize).clamp(2, 8);

        // Update real channel meters from live MediaStats audio levels
        let mut max_db = -90.0_f32;
        for i in 0..8 {
            let db = if is_playing && i < ch_count {
                stats.audio_channel_levels[i]
            } else {
                -90.0
            };
            if is_playing && i < ch_count && db > max_db {
                max_db = db;
            }
            let target = Self::db_to_norm(db);
            self.bands[i] = self.bands[i] * 0.6 + target * 0.4;
            if self.bands[i] > self.peaks[i] {
                self.peaks[i] = self.bands[i];
            } else {
                self.peaks[i] = (self.peaks[i] - 0.015).max(0.0);
            }
        }

        let l_norm = Self::db_to_norm(if is_playing { stats.audio_channel_levels[0] } else { -90.0 });
        let r_norm = Self::db_to_norm(if is_playing {
            stats.audio_channel_levels[1.min(ch_count.saturating_sub(1))]
        } else {
            -90.0
        });

        self.history_l[self.history_cursor] = l_norm;
        self.history_r[self.history_cursor] = r_norm;
        self.history_cursor = (self.history_cursor + 1) % HISTORY_LEN;

        if is_playing {
            self.momentary_db = max_db.clamp(-90.0, 0.0);
            self.short_term_db = if self.short_term_db <= -89.0 {
                self.momentary_db
            } else {
                self.short_term_db * 0.92 + self.momentary_db * 0.08
            };
            self.peak_hold_db = self.peak_hold_db.max(self.momentary_db);
        } else {
            self.momentary_db = -90.0;
            self.short_term_db = (self.short_term_db - 1.5).max(-90.0);
            self.peak_hold_db = (self.peak_hold_db - 0.25).max(-90.0);
        }

        let vis_h = 110.0;
        let vis_w = (rect.width() - 40.0).clamp(320.0, 960.0);
        let vis_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - vis_h / 2.0 - 24.0),
            Vec2::new(vis_w, vis_h),
        );

        painter.rect_filled(
            vis_rect,
            CornerRadius::same(8),
            Color32::from_rgba_unmultiplied(12, 14, 20, 230),
        );
        painter.rect_stroke(
            vis_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(55, 65, 85, 180)),
            StrokeKind::Inside,
        );

        let header_rect = Rect::from_min_size(vis_rect.min, Vec2::new(vis_rect.width(), 26.0));
        painter.rect_filled(
            header_rect,
            CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 },
            Color32::from_rgba_unmultiplied(20, 24, 34, 200),
        );

        let mut x_tab = header_rect.left() + 10.0;
        for m in VisualizerMode::ALL {
            let active = self.mode == m;
            let tab_w = 58.0;
            let tab_rect = Rect::from_min_size(Pos2::new(x_tab, header_rect.top() + 3.0), Vec2::new(tab_w, 20.0));
            let tab_resp = ui.interact(tab_rect, ui.id().with(("vis_tab", m as usize)), Sense::click());
            if tab_resp.clicked() {
                self.mode = m;
            }

            let bg = if active {
                accent
            } else if tab_resp.hovered() {
                Color32::from_rgba_unmultiplied(50, 60, 80, 180)
            } else {
                Color32::TRANSPARENT
            };
            if bg != Color32::TRANSPARENT {
                painter.rect_filled(tab_rect, CornerRadius::same(4), bg);
            }

            painter.text(
                tab_rect.center(),
                Align2::CENTER_CENTER,
                m.short_name(),
                FontId::proportional(11.0),
                if active { Color32::WHITE } else { Color32::from_rgb(170, 180, 200) },
            );
            x_tab += tab_w + 6.0;
        }

        if header_rect.right() - x_tab > 170.0 {
            painter.text(
                Pos2::new(x_tab + (header_rect.right() - 28.0 - x_tab) * 0.5, header_rect.center().y),
                Align2::CENTER_CENTER,
                self.mode.display_name(),
                FontId::proportional(11.5),
                Color32::from_rgb(180, 190, 210),
            );
        }

        let close_rect = Rect::from_center_size(
            Pos2::new(header_rect.right() - 14.0, header_rect.center().y),
            Vec2::new(18.0, 18.0),
        );
        let close_resp = ui.interact(close_rect, ui.id().with("vis_close"), Sense::click());
        if close_resp.clicked() {
            self.is_visible = false;
        }
        let close_color = if close_resp.hovered() {
            Color32::from_rgb(255, 90, 90)
        } else {
            Color32::from_rgb(140, 150, 170)
        };
        painter.text(close_rect.center(), Align2::CENTER_CENTER, "✕", FontId::proportional(11.5), close_color);

        let content_rect = Rect::from_min_max(
            Pos2::new(vis_rect.left() + 10.0, header_rect.bottom() + 6.0),
            Pos2::new(vis_rect.right() - 10.0, vis_rect.bottom() - 8.0),
        );

        let ch_names = ["FL", "FR", "FC", "LFE", "BL", "BR", "SL", "SR"];

        match self.mode {
            VisualizerMode::FftSpectrum => {
                // Real Per-Channel Input vs Output Meter Bars (driven by stats.audio_input_levels / audio_channel_levels)
                let shown = ch_count.max(2);
                let gap = 8.0;
                let slot_w = ((content_rect.width() - gap * (shown as f32 - 1.0)) / shown as f32).max(20.0);
                let max_h = (content_rect.height() - 14.0).max(10.0);

                for i in 0..shown {
                    let x = content_rect.left() + i as f32 * (slot_w + gap);
                    let in_db = if is_playing { stats.audio_input_levels[i] } else { -90.0 };
                    let in_norm = Self::db_to_norm(in_db);
                    let out_norm = self.bands[i];

                    let half_w = ((slot_w - 4.0) * 0.5).max(4.0);
                    // Pre-DSP input bar
                    let in_h = (in_norm * max_h).clamp(2.0, max_h);
                    let in_rect = Rect::from_min_size(Pos2::new(x, content_rect.bottom() - 14.0 - in_h), Vec2::new(half_w, in_h));
                    painter.rect_filled(in_rect, CornerRadius::same(2), Color32::from_rgb(80, 170, 255));

                    // Post-DSP output bar
                    let out_h = (out_norm * max_h).clamp(2.0, max_h);
                    let out_x = x + half_w + 3.0;
                    let out_rect = Rect::from_min_size(Pos2::new(out_x, content_rect.bottom() - 14.0 - out_h), Vec2::new(half_w, out_h));
                    let out_col = if out_norm > 0.90 {
                        Color32::from_rgb(255, 85, 85)
                    } else if out_norm > 0.72 {
                        Color32::from_rgb(255, 190, 60)
                    } else {
                        accent
                    };
                    painter.rect_filled(out_rect, CornerRadius::same(2), out_col);

                    let peak_y = content_rect.bottom() - 14.0 - (self.peaks[i] * max_h).clamp(2.0, max_h);
                    painter.line_segment(
                        [Pos2::new(out_x, peak_y), Pos2::new(out_x + half_w, peak_y)],
                        Stroke::new(1.5, Color32::from_rgb(230, 240, 255)),
                    );

                    painter.text(
                        Pos2::new(x + slot_w * 0.5, content_rect.bottom() - 5.0),
                        Align2::CENTER_CENTER,
                        ch_names[i],
                        FontId::monospace(9.5),
                        Color32::from_rgb(165, 175, 195),
                    );
                }
            }

            VisualizerMode::Oscilloscope => {
                // Live Rolling L/R Envelope Trace
                let base_y = content_rect.bottom() - 4.0;
                let span_h = (content_rect.height() - 8.0).max(10.0);
                painter.line_segment(
                    [Pos2::new(content_rect.left(), base_y), Pos2::new(content_rect.right(), base_y)],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(60, 70, 90, 100)),
                );

                let pts_l: Vec<Pos2> = (0..HISTORY_LEN)
                    .map(|step| {
                        let idx = (self.history_cursor + step) % HISTORY_LEN;
                        let frac = step as f32 / (HISTORY_LEN - 1) as f32;
                        let x = content_rect.left() + frac * content_rect.width();
                        let y = base_y - self.history_l[idx] * span_h;
                        Pos2::new(x, y)
                    })
                    .collect();

                let pts_r: Vec<Pos2> = (0..HISTORY_LEN)
                    .map(|step| {
                        let idx = (self.history_cursor + step) % HISTORY_LEN;
                        let frac = step as f32 / (HISTORY_LEN - 1) as f32;
                        let x = content_rect.left() + frac * content_rect.width();
                        let y = base_y - self.history_r[idx] * span_h;
                        Pos2::new(x, y)
                    })
                    .collect();

                for w in pts_r.windows(2) {
                    painter.line_segment([w[0], w[1]], Stroke::new(1.4, Color32::from_rgb(90, 180, 255)));
                }
                for w in pts_l.windows(2) {
                    painter.line_segment([w[0], w[1]], Stroke::new(1.8, accent));
                }
            }

            VisualizerMode::Vectorscope => {
                // Live Stereo L vs R Balance & History Plot
                let center = content_rect.center();
                let radius = (content_rect.height() * 0.45).min(content_rect.width() * 0.35);

                painter.circle_stroke(center, radius, Stroke::new(1.0, Color32::from_rgba_unmultiplied(60, 70, 90, 120)));
                painter.line_segment([Pos2::new(center.x - radius, center.y), Pos2::new(center.x + radius, center.y)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(50, 60, 80, 80)));
                painter.line_segment([Pos2::new(center.x, center.y - radius), Pos2::new(center.x, center.y + radius)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(50, 60, 80, 80)));

                painter.text(Pos2::new(center.x - radius - 8.0, center.y), Align2::RIGHT_CENTER, "L", FontId::proportional(10.5), Color32::from_rgb(140, 160, 190));
                painter.text(Pos2::new(center.x + radius + 8.0, center.y), Align2::LEFT_CENTER, "R", FontId::proportional(10.5), Color32::from_rgb(140, 160, 190));

                if is_playing {
                    for step in 0..HISTORY_LEN {
                        let idx = (self.history_cursor + step) % HISTORY_LEN;
                        let l = self.history_l[idx];
                        let r = self.history_r[idx];
                        let x = center.x + (r - l) * radius;
                        let y = center.y - ((l + r) * 0.5 - 0.5) * radius * 1.4;
                        let alpha = ((step + 1) as f32 / HISTORY_LEN as f32 * 210.0) as u8;
                        painter.circle_filled(
                            Pos2::new(x, y),
                            1.8,
                            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha),
                        );
                    }

                    let delta_db = stats.audio_channel_levels[1.min(ch_count.saturating_sub(1))] - stats.audio_channel_levels[0];
                    painter.text(
                        Pos2::new(content_rect.right() - 12.0, center.y),
                        Align2::RIGHT_CENTER,
                        format!("L/R Balance: {:+.1} dB", delta_db),
                        FontId::monospace(11.0),
                        Color32::from_rgb(160, 210, 255),
                    );
                } else {
                    painter.circle_filled(center, 2.5, Color32::from_rgb(120, 130, 150));
                }
            }

            VisualizerMode::LufsMeter => {
                // Real Multi-Channel Telemetry Bars (Momentary Peak, Rolling Average, Peak Hold, Left/Right Avg)
                let lr_avg_db = if is_playing {
                    let l_db = stats.audio_channel_levels[0];
                    let r_db = stats.audio_channel_levels[1.min(ch_count.saturating_sub(1))];
                    let p_l = if l_db <= -89.5 { 0.0 } else { 10.0f32.powf(l_db / 10.0) };
                    let p_r = if r_db <= -89.5 { 0.0 } else { 10.0f32.powf(r_db / 10.0) };
                    let avg_p = 0.5 * (p_l + p_r);
                    if avg_p <= 1e-9 { -90.0 } else { (10.0 * avg_p.log10()).clamp(-90.0, 6.0) }
                } else {
                    -90.0
                };
                let bar_labels = ["MOMENTARY", "SMOOTH AVG", "PEAK HOLD", "STEREO L/R"];
                let values = [self.momentary_db, self.short_term_db, self.peak_hold_db, lr_avg_db];
                let bar_w = ((content_rect.width() - 36.0) / 4.0).max(60.0);

                for (idx, (label, val)) in bar_labels.iter().zip(values.iter()).enumerate() {
                    let x = content_rect.left() + idx as f32 * (bar_w + 10.0);
                    let bar_rect = Rect::from_min_size(Pos2::new(x, content_rect.top() + 16.0), Vec2::new(bar_w, content_rect.height() - 20.0));
                    painter.rect_filled(bar_rect, CornerRadius::same(3), Color32::from_rgb(22, 26, 36));

                    let norm = Self::db_to_norm(*val);
                    let fill_h = norm * bar_rect.height();
                    let fill_rect = Rect::from_min_max(
                        Pos2::new(bar_rect.left(), bar_rect.bottom() - fill_h),
                        bar_rect.max,
                    );

                    let bar_color = if *val > -1.0 {
                        Color32::from_rgb(255, 70, 70)
                    } else if *val > -12.0 {
                        Color32::from_rgb(255, 180, 50)
                    } else {
                        accent
                    };
                    painter.rect_filled(fill_rect, CornerRadius::same(3), bar_color);

                    painter.text(Pos2::new(bar_rect.center().x, content_rect.top() + 4.0), Align2::CENTER_TOP, *label, FontId::proportional(9.5), Color32::from_rgb(150, 160, 180));
                    let reading = if *val <= -89.5 { "-∞ dBFS".to_string() } else { format!("{:.1} dBFS", val) };
                    painter.text(Pos2::new(bar_rect.center().x, bar_rect.center().y), Align2::CENTER_CENTER, reading, FontId::monospace(10.5), Color32::WHITE);
                }
            }
        }
    }
}
