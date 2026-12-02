use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedMedia {
    pub title: String,
    pub year: Option<u32>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub is_series: bool,
    pub is_anime: bool,
    pub imdb_id: Option<String>,
    pub mal_id: Option<u32>,
}

/// Parses a media file path into clean title, year, season, episode, and anime/series flags.
pub fn parse_media_filename(path_str: &str) -> ParsedMedia {
    let path = Path::new(path_str);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path_str.to_string());

    let mut cleaned = stem.clone();

    // Strip leading/embedded bracketed release groups like [Trix], [SubsPlease], (1080p)
    let is_anime_hint = cleaned.starts_with('[');
    cleaned = strip_brackets(&cleaned, '[', ']');
    cleaned = strip_brackets(&cleaned, '(', ')');
    cleaned = cleaned.replace('.', " ").replace('_', " ");

    let tokens: Vec<&str> = cleaned.split_whitespace().collect();
    let mut title_tokens: Vec<String> = Vec::new();
    let mut season: Option<u32> = None;
    let mut episode: Option<u32> = None;
    let mut year: Option<u32> = None;

    for (idx, tok) in tokens.iter().enumerate() {
        let lower = tok.to_lowercase();

        // Check S01E02 or S1E2
        if let Some((s, e)) = parse_sxe(&lower) {
            season = Some(s);
            episode = Some(e);
            break;
        }

        // Check 1x02
        if let Some((s, e)) = parse_nxn(&lower) {
            season = Some(s);
            episode = Some(e);
            break;
        }

        // Check anime "- 01" or "E01" / "EP01"
        if (*tok == "-" || lower == "ep" || lower == "e") && idx + 1 < tokens.len() {
            if let Ok(ep) = tokens[idx + 1].trim_end_matches("v2").trim_end_matches("v3").parse::<u32>() {
                if ep > 0 && ep < 2000 {
                    season = Some(1);
                    episode = Some(ep);
                    break;
                }
            }
        }

        // Check standalone 4-digit year (1920..2035)
        if tok.len() == 4 {
            if let Ok(y) = tok.parse::<u32>() {
                if (1920..=2035).contains(&y) && idx > 0 {
                    year = Some(y);
                    break;
                }
            }
        }

        // Stop at common release tags
        if matches!(
            lower.as_str(),
            "1080p" | "720p" | "2160p" | "4k" | "uhd" | "hdr" | "web-dl" | "webrip" | "bluray"
                | "bdrip" | "h264" | "h265" | "x264" | "x265" | "hevc" | "av1" | "aac" | "flac"
                | "dts" | "multi" | "dual" | "remux"
        ) {
            break;
        }

        title_tokens.push((*tok).to_string());
    }

    let title = title_tokens
        .join(" ")
        .trim_matches(|c: char| c == '-' || c.is_whitespace())
        .to_string();

    let is_series = season.is_some() || episode.is_some();
    let is_anime = is_anime_hint || stem.to_lowercase().contains("subsplease") || stem.to_lowercase().contains("erai-raws");

    ParsedMedia {
        title: if title.is_empty() { stem } else { title },
        year,
        season,
        episode,
        is_series,
        is_anime,
        imdb_id: None,
        mal_id: None,
    }
}

fn strip_brackets(input: &str, open: char, close: char) -> String {
    let mut out = String::with_capacity(input.len());
    let mut depth = 0usize;
    for ch in input.chars() {
        if ch == open {
            depth += 1;
        } else if ch == close && depth > 0 {
            depth -= 1;
        } else if depth == 0 {
            out.push(ch);
        }
    }
    out
}

fn parse_sxe(s: &str) -> Option<(u32, u32)> {
    let rest = s.strip_prefix('s')?;
    let e_pos = rest.find('e')?;
    let s_num: u32 = rest[..e_pos].parse().ok()?;
    let ep_part = &rest[e_pos + 1..];
    let digits: String = ep_part.chars().take_while(|c| c.is_ascii_digit()).collect();
    let e_num: u32 = digits.parse().ok()?;
    Some((s_num, e_num))
}

fn parse_nxn(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.split_once('x')?;
    let s_num: u32 = a.parse().ok()?;
    let e_num: u32 = b.parse().ok()?;
    if s_num < 100 && e_num < 2000 {
        Some((s_num, e_num))
    } else {
        None
    }
}

/// Resolves an IMDB ID (e.g., `tt0903747`) via Stremio's Cinemeta catalog API.
pub fn resolve_imdb_id(title: &str, year: Option<u32>, is_series: bool) -> Option<String> {
    if title.trim().is_empty() {
        return None;
    }
    let kind = if is_series { "series" } else { "movie" };
    let url = format!(
        "https://v3-cinemeta.strem.io/catalog/{}/top/search={}.json",
        kind,
        super::url_encode(title)
    );
    let body = super::http_get(&url, &[]).ok()?;
    let val: serde_json::Value = serde_json::from_str(&body).ok()?;
    let metas = val.get("metas")?.as_array()?;
    if let Some(y) = year {
        let y_str = y.to_string();
        for m in metas {
            let release = m.get("releaseInfo").and_then(|v| v.as_str()).unwrap_or("");
            if release.contains(&y_str) {
                if let Some(id) = m.get("imdb_id").or_else(|| m.get("id")).and_then(|v| v.as_str()) {
                    if id.starts_with("tt") {
                        return Some(id.to_string());
                    }
                }
            }
        }
    }
    metas
        .first()
        .and_then(|m| m.get("imdb_id").or_else(|| m.get("id")).and_then(|v| v.as_str()))
        .filter(|id| id.starts_with("tt"))
        .map(|s| s.to_string())
}

/// Resolves a MyAnimeList ID via Jikan v4 API.
pub fn resolve_mal_id(title: &str) -> Option<u32> {
    if title.trim().is_empty() {
        return None;
    }
    let url = format!(
        "https://api.jikan.moe/v4/anime?q={}&limit=3",
        super::url_encode(title)
    );
    let body = super::http_get(&url, &[]).ok()?;
    let val: serde_json::Value = serde_json::from_str(&body).ok()?;
    let data = val.get("data")?.as_array()?;
    data.first()?.get("mal_id")?.as_u64().map(|v| v as u32)
}
