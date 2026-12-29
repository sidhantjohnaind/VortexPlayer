use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StremioSubtitle {
    pub id: String,
    pub url: String,
    pub lang: String,
    pub addon_name: String,
}

pub const DEFAULT_STREMIO_SUBTITLE_ADDONS: &[(&str, &str)] = &[
    ("OpenSubtitles v3", "https://opensubtitlesv3-pro.dexter21767.com"),
    ("SubSource", "https://subsource.strem.top"),
    ("SubDL", "https://subdl.strem.top"),
    ("Podnapisi", "https://2ecbbd610840-podnapisi.baby-beamup.club"),
    ("YIFY Subtitles", "https://2ecbbd610840-yifysubtitles.baby-beamup.club"),
];

/// Computes the 64-bit OpenSubtitles file hash (file size + first 64KB + last 64KB little-endian sum).
pub fn compute_opensubtitles_hash(path: &Path) -> Result<(String, u64), String> {
    const CHUNK: usize = 65536;
    let mut file = File::open(path).map_err(|e| format!("Open failed: {}", e))?;
    let size = file.metadata().map_err(|e| format!("Metadata failed: {}", e))?.len();
    if size < (CHUNK * 2) as u64 {
        return Err("File smaller than 128 KiB".to_string());
    }

    let mut head = vec![0u8; CHUNK];
    file.read_exact(&mut head).map_err(|e| format!("Read head failed: {}", e))?;

    let mut tail = vec![0u8; CHUNK];
    file.seek(SeekFrom::End(-(CHUNK as i64))).map_err(|e| format!("Seek tail failed: {}", e))?;
    file.read_exact(&mut tail).map_err(|e| format!("Read tail failed: {}", e))?;

    let mut hash: u64 = size;
    for chunk in head.chunks_exact(8).chain(tail.chunks_exact(8)) {
        let word = u64::from_le_bytes(chunk.try_into().unwrap_or([0; 8]));
        hash = hash.wrapping_add(word);
    }

    Ok((format!("{:016x}", hash), size))
}

/// Queries configured Stremio subtitle addons for matching subtitles.
pub fn query_stremio_subtitles(
    addon_urls: &[String],
    imdb_id: &str,
    season: Option<u32>,
    episode: Option<u32>,
    video_hash: Option<&str>,
    video_size: Option<u64>,
) -> Vec<StremioSubtitle> {
    let (media_type, media_id) = if let (Some(s), Some(e)) = (season, episode) {
        ("series", format!("{}:{}:{}", imdb_id, s, e))
    } else {
        ("movie", imdb_id.to_string())
    };

    let extra = match (video_hash, video_size) {
        (Some(h), Some(sz)) => format!("/videoHash={}&videoSize={}", h, sz),
        _ => String::new(),
    };

    let mut addons: Vec<(String, String)> = DEFAULT_STREMIO_SUBTITLE_ADDONS
        .iter()
        .map(|(n, u)| ((*n).to_string(), (*u).to_string()))
        .collect();
    for custom in addon_urls {
        let trimmed = custom.trim().trim_end_matches("/manifest.json").trim_end_matches('/');
        if !trimmed.is_empty() && !addons.iter().any(|(_, u)| u == trimmed) {
            addons.push(("Custom Addon".to_string(), trimmed.to_string()));
        }
    }

    let mut results = Vec::new();
    for (name, base) in addons {
        let url = format!("{}/subtitles/{}/{}{}.json", base, media_type, media_id, extra);
        if let Ok(body) = super::http_get(&url, &[("Accept", "application/json")]) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) {
                if let Some(subs) = val.get("subtitles").and_then(|v| v.as_array()) {
                    for sub in subs.iter().take(15) {
                        if let Some(sub_url) = sub.get("url").and_then(|v| v.as_str()) {
                            let id = sub.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let lang = sub.get("lang").and_then(|v| v.as_str()).unwrap_or("und").to_string();
                            results.push(StremioSubtitle {
                                id,
                                url: sub_url.to_string(),
                                lang,
                                addon_name: name.clone(),
                            });
                        }
                    }
                }
            }
        }
    }
    results
}

/// Downloads a subtitle URL to a temporary `.srt`/`.vtt`/`.ass` file for `libmpv` loading.
pub fn download_subtitle_to_temp(url: &str, lang: &str) -> Result<PathBuf, String> {
    let trimmed_url = url.trim();
    let lower_url = trimmed_url.to_ascii_lowercase();
    if !(lower_url.starts_with("http://") || lower_url.starts_with("https://")) {
        return Err("Unsupported subtitle URL scheme (only http/https allowed)".to_string());
    }
    let body = super::http_get(trimmed_url, &[])?;
    let ext = if lower_url.contains(".ass") {
        "ass"
    } else if lower_url.contains(".vtt") {
        "vtt"
    } else {
        "srt"
    };
    let safe_lang: String = lang
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(16)
        .collect();
    let safe_lang = if safe_lang.is_empty() { "und" } else { safe_lang.as_str() };
    let dir = std::env::temp_dir().join("vortex_stremio_subs");
    let _ = std::fs::create_dir_all(&dir);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let out_path = dir.join(format!("sub_{}_{}.{}", safe_lang, ts, ext));
    if !out_path.starts_with(&dir) {
        return Err("Invalid subtitle output path".to_string());
    }
    std::fs::write(&out_path, body.as_bytes()).map_err(|e| format!("Write failed: {}", e))?;
    Ok(out_path)
}
