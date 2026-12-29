use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JumpScare {
    pub time_sec: f64,
    pub description: String,
}

/// Fetches jump scare timestamps for a movie or series from `notscare.me`.
pub fn fetch_jump_scares(title: &str, year: Option<u32>, is_series: bool) -> Vec<JumpScare> {
    if title.trim().is_empty() {
        return Vec::new();
    }
    let slug: String = title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    let mut candidates = Vec::new();
    if is_series {
        if let Some(y) = year {
            candidates.push(format!("https://notscare.me/series/jump-scares-in-{}-{}", slug, y));
        }
        candidates.push(format!("https://notscare.me/series/jump-scares-in-{}", slug));
    } else {
        if let Some(y) = year {
            candidates.push(format!("https://notscare.me/movies/jump-scares-in-{}-{}", slug, y));
        }
        candidates.push(format!("https://notscare.me/movies/jump-scares-in-{}", slug));
    }

    for url in candidates {
        if let Ok(html) = super::http_get(&url, &[("User-Agent", "Mozilla/5.0 VortexPlayer/1.3")]) {
            let parsed = parse_notscare_html(&html);
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }
    Vec::new()
}

fn parse_notscare_html(html: &str) -> Vec<JumpScare> {
    let mut scares = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i + 5 <= bytes.len() {
        // Match HH:MM:SS or MM:SS patterns inside HTML text
        if bytes[i].is_ascii_digit() && html.is_char_boundary(i) {
            let mut end = html.len().min(i + 10);
            while end > i && !html.is_char_boundary(end) {
                end -= 1;
            }
            let slice = &html[i..end];
            if let Some((sec, consumed)) = parse_timestamp_prefix(slice) {
                // Ensure not part of a larger number or date
                let prev_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
                let next_ok = i + consumed >= bytes.len() || !bytes[i + consumed].is_ascii_digit();
                if prev_ok && next_ok && sec > 5.0 && sec < 18000.0 {
                    if !scares.iter().any(|s: &JumpScare| (s.time_sec - sec).abs() < 2.0) {
                        scares.push(JumpScare {
                            time_sec: sec,
                            description: "Jump Scare".to_string(),
                        });
                    }
                    i += consumed;
                    continue;
                }
            }
        }
        i += 1;
    }
    scares.sort_by(|a, b| a.time_sec.partial_cmp(&b.time_sec).unwrap_or(std::cmp::Ordering::Equal));
    scares
}

fn parse_timestamp_prefix(s: &str) -> Option<(f64, usize)> {
    let parts: Vec<&str> = s.split(|c: char| !c.is_ascii_digit() && c != ':').next()?.split(':').collect();
    if parts.len() == 3 {
        let h: u64 = parts[0].parse().ok()?;
        let m: u64 = parts[1].parse().ok()?;
        let sec: u64 = parts[2].parse().ok()?;
        if h < 10 && m < 60 && sec < 60 && parts[1].len() == 2 && parts[2].len() == 2 {
            let len = parts[0].len() + 1 + 2 + 1 + 2;
            return Some(((h * 3600 + m * 60 + sec) as f64, len));
        }
    } else if parts.len() == 2 {
        let m: u64 = parts[0].parse().ok()?;
        let sec: u64 = parts[1].parse().ok()?;
        if m < 240 && sec < 60 && parts[1].len() == 2 {
            let len = parts[0].len() + 1 + 2;
            return Some(((m * 60 + sec) as f64, len));
        }
    }
    None
}
