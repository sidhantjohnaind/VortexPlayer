use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

#[derive(Clone, Copy)]
enum IconKind {
    App,
    Video,
    Audio,
    Playlist,
}

fn main() {
    let assets_dir = Path::new("assets");
    if !assets_dir.exists() {
        std::fs::create_dir_all(assets_dir).unwrap();
    }

    build_ico(IconKind::App, "assets/icon.ico", Some("assets/icon.png"));
    build_ico(IconKind::Video, "assets/icon_video.ico", None);
    build_ico(IconKind::Audio, "assets/icon_audio.ico", None);
    build_ico(IconKind::Playlist, "assets/icon_playlist.ico", None);

    println!("Successfully generated assets/icon.ico, icon.png, icon_video.ico, icon_audio.ico, icon_playlist.ico");
}

fn build_ico(kind: IconKind, ico_path: &str, png_256_path: Option<&str>) {
    let sizes = [16, 24, 32, 48, 64, 128, 256];
    let mut png_blobs: Vec<(u32, Vec<u8>)> = Vec::new();

    for &size in &sizes {
        let img = render_icon(kind, size);
        let mut png_bytes = Vec::new();
        {
            let mut cursor = std::io::Cursor::new(&mut png_bytes);
            img.write_to(&mut cursor, image::ImageFormat::Png).unwrap();
        }
        if size == 256 {
            if let Some(p) = png_256_path {
                img.save(p).unwrap();
            }
        }
        png_blobs.push((size, png_bytes));
    }

    let ico_file = File::create(ico_path).unwrap();
    let mut writer = BufWriter::new(ico_file);

    let count = png_blobs.len() as u16;
    writer.write_all(&0u16.to_le_bytes()).unwrap();
    writer.write_all(&1u16.to_le_bytes()).unwrap();
    writer.write_all(&count.to_le_bytes()).unwrap();

    let mut offset = 6 + (count as u32) * 16;
    for (size, data) in &png_blobs {
        let w = if *size >= 256 { 0u8 } else { *size as u8 };
        let h = if *size >= 256 { 0u8 } else { *size as u8 };
        writer.write_all(&[w, h, 0u8, 0u8]).unwrap();
        writer.write_all(&1u16.to_le_bytes()).unwrap();
        writer.write_all(&32u16.to_le_bytes()).unwrap();
        writer.write_all(&(data.len() as u32).to_le_bytes()).unwrap();
        writer.write_all(&offset.to_le_bytes()).unwrap();
        offset += data.len() as u32;
    }

    for (_, data) in &png_blobs {
        writer.write_all(data).unwrap();
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

#[inline]
fn sdf_rounded_rect(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - hw + r;
    let qy = (py - cy).abs() - hh + r;
    let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let inn = qx.max(qy).min(0.0);
    out + inn - r
}

#[inline]
fn point_in_play_triangle(px: f32, py: f32, cx: f32, cy: f32, tri_size: f32) -> Option<(f32, f32)> {
    let p_x = px - cx;
    let p_y = py - cy;
    let half_h = tri_size * 0.50;
    let left_x = -tri_size * 0.36;
    let right_x = tri_size * 0.56;
    if p_x >= left_x && p_x <= right_x {
        let slope = half_h / (right_x - left_x);
        let max_y = (right_x - p_x) * slope;
        if p_y.abs() <= max_y {
            let nx = (p_x - left_x) / (right_x - left_x);
            let ny = p_y.abs() / max_y.max(0.001);
            return Some((nx, ny));
        }
    }
    None
}

fn sample_app_icon(px: f32, py: f32, s: f32) -> (f32, f32, f32, f32) {
    let center = s * 0.5;
    let dx = px - center;
    let dy = py - center;
    let dist = (dx * dx + dy * dy).sqrt();
    let r_outer = s * 0.46;
    if dist > r_outer {
        return (0.0, 0.0, 0.0, 0.0);
    }

    let rel = dist / r_outer;
    let angle = dy.atan2(dx); // -PI..PI
    let diag = ((px + py) / (2.0 * s)).clamp(0.0, 1.0);

    // Outer electric cyan -> indigo vortex ring + inner obsidian core
    let (mut r, mut g, mut b) = if rel > 0.80 {
        let swirl = 0.5 + 0.5 * (angle * 2.0 + rel * 4.0).sin();
        (
            lerp(20.0, 110.0, diag * 0.7 + swirl * 0.3),
            lerp(205.0, 115.0, diag),
            lerp(255.0, 250.0, 1.0 - diag * 0.2),
        )
    } else if rel > 0.74 {
        // Dark separation ring
        (10.0, 14.0, 24.0)
    } else {
        // Deep obsidian core with subtle radial depth
        let core_t = 1.0 - (rel / 0.74);
        (14.0 + core_t * 16.0, 18.0 + core_t * 22.0, 32.0 + core_t * 36.0)
    };

    // Subtle vortex arc accents inside core
    if rel > 0.48 && rel < 0.70 {
        let wave = ((angle * 3.0 - rel * 10.0).sin() * 0.5 + 0.5).powf(4.0);
        r += wave * 18.0;
        g += wave * 42.0;
        b += wave * 65.0;
    }

    // Crisp luminous cyan-white play triangle
    if let Some((nx, ny)) = point_in_play_triangle(px, py, center + s * 0.025, center, s * 0.38) {
        r = lerp(235.0, 95.0, nx * 0.65 + ny * 0.2);
        g = lerp(252.0, 220.0, nx * 0.4);
        b = 255.0;
    }

    let a = (r_outer - dist).clamp(0.0, 1.0);
    (r, g, b, a)
}

fn sample_file_badge(
    px: f32,
    py: f32,
    s: f32,
    accent_top: (f32, f32, f32),
    accent_bot: (f32, f32, f32),
    kind: IconKind,
) -> (f32, f32, f32, f32) {
    let cx = s * 0.5;
    let cy = s * 0.5;
    let hw = s * 0.40;
    let hh = s * 0.44;
    let corner = s * 0.11;
    let d = sdf_rounded_rect(px, py, cx, cy, hw, hh, corner);
    if d > 1.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }

    let norm_y = ((py - (cy - hh)) / (2.0 * hh)).clamp(0.0, 1.0);
    let mut r = lerp(22.0, 14.0, norm_y);
    let mut g = lerp(26.0, 17.0, norm_y);
    let mut b = lerp(38.0, 26.0, norm_y);

    // Colored border rim
    if d > -s * 0.045 {
        r = lerp(accent_top.0, accent_bot.0, norm_y);
        g = lerp(accent_top.1, accent_bot.1, norm_y);
        b = lerp(accent_top.2, accent_bot.2, norm_y);
    } else if py < cy - hh + s * 0.14 {
        // Top accent header bar
        r = lerp(accent_top.0, accent_bot.0, 0.3) * 0.85;
        g = lerp(accent_top.1, accent_bot.1, 0.3) * 0.85;
        b = lerp(accent_top.2, accent_bot.2, 0.3) * 0.85;
    }

    match kind {
        IconKind::Video => {
            // Left and right filmstrip sprocket holes
            let in_sprocket_x = (px > cx - hw + s * 0.075 && px < cx - hw + s * 0.135)
                || (px > cx + hw - s * 0.135 && px < cx + hw - s * 0.075);
            if in_sprocket_x && py > cy - hh + s * 0.18 && py < cy + hh - s * 0.08 {
                let slot = ((py - (cy - hh + s * 0.18)) / (s * 0.11)).fract();
                if slot < 0.58 {
                    r = accent_top.0;
                    g = accent_top.1;
                    b = accent_top.2;
                }
            }
            // Center play triangle
            if let Some((nx, _)) = point_in_play_triangle(px, py, cx + s * 0.02, cy + s * 0.05, s * 0.34) {
                r = lerp(255.0, accent_top.0, nx * 0.35);
                g = lerp(255.0, accent_top.1, nx * 0.25);
                b = 255.0;
            }
        }
        IconKind::Audio => {
            // 5-bar equalizer waveform in center
            let bar_heights = [0.16, 0.30, 0.42, 0.26, 0.18];
            let bar_w = s * 0.055;
            let bar_gap = s * 0.088;
            let start_x = cx - 2.0 * bar_gap;
            let base_y = cy + s * 0.06;
            for (i, &bh) in bar_heights.iter().enumerate() {
                let bx = start_x + (i as f32) * bar_gap;
                let bd = sdf_rounded_rect(px, py, bx, base_y, bar_w * 0.5, s * bh * 0.5, bar_w * 0.45);
                if bd <= 0.0 {
                    let t = (i as f32) / 4.0;
                    r = lerp(accent_top.0, 230.0, 0.35);
                    g = lerp(accent_top.1, accent_bot.1, t);
                    b = lerp(accent_top.2, 255.0, t * 0.5);
                }
            }
        }
        IconKind::Playlist => {
            // 3 stacked queue bars + small play marker
            let bar_ys = [cy - s * 0.06, cy + s * 0.07, cy + s * 0.20];
            for (idx, &by) in bar_ys.iter().enumerate() {
                let bw = if idx == 2 { s * 0.22 } else { s * 0.30 };
                let bd = sdf_rounded_rect(px, py, cx + s * 0.04, by, bw * 0.5, s * 0.028, s * 0.02);
                if bd <= 0.0 {
                    r = lerp(accent_top.0, 255.0, 0.45);
                    g = lerp(accent_top.1, 235.0, 0.35);
                    b = lerp(accent_top.2, 180.0, 0.3);
                }
            }
            if point_in_play_triangle(px, py, cx - s * 0.18, cy - s * 0.06, s * 0.11).is_some() {
                r = 255.0;
                g = 235.0;
                b = 140.0;
            }
        }
        IconKind::App => {}
    }

    let a = (1.0 - d).clamp(0.0, 1.0);
    (r, g, b, a)
}

fn render_icon(kind: IconKind, size: u32) -> image::RgbaImage {
    let mut img = image::RgbaImage::new(size, size);
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let mut r_acc = 0.0;
            let mut g_acc = 0.0;
            let mut b_acc = 0.0;
            let mut a_acc = 0.0;

            for sy in 0..4 {
                for sx in 0..4 {
                    let px = (x as f32) + (sx as f32 + 0.5) / 4.0;
                    let py = (y as f32) + (sy as f32 + 0.5) / 4.0;
                    let (r, g, b, a) = match kind {
                        IconKind::App => sample_app_icon(px, py, s),
                        IconKind::Video => sample_file_badge(px, py, s, (60.0, 185.0, 255.0), (110.0, 90.0, 255.0), IconKind::Video),
                        IconKind::Audio => sample_file_badge(px, py, s, (40.0, 235.0, 175.0), (20.0, 170.0, 230.0), IconKind::Audio),
                        IconKind::Playlist => sample_file_badge(px, py, s, (255.0, 185.0, 50.0), (245.0, 110.0, 45.0), IconKind::Playlist),
                    };
                    r_acc += r * a;
                    g_acc += g * a;
                    b_acc += b * a;
                    a_acc += a;
                }
            }

            let samples = 16.0;
            let final_a = (a_acc / samples).clamp(0.0, 1.0);
            if final_a > 0.001 {
                let final_r = (r_acc / a_acc).clamp(0.0, 255.0) as u8;
                let final_g = (g_acc / a_acc).clamp(0.0, 255.0) as u8;
                let final_b = (b_acc / a_acc).clamp(0.0, 255.0) as u8;
                let final_a_u8 = (final_a * 255.0) as u8;
                img.put_pixel(x, y, image::Rgba([final_r, final_g, final_b, final_a_u8]));
            }
        }
    }

    img
}
