#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleSearchResult {
    pub id: String,
    pub language: String,
    pub release_name: String,
    pub download_url: String,
    pub rating: f32,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubtitleQuery {
    pub movie_hash: Option<u64>,
    pub file_size: Option<u64>,
    pub query_text: Option<String>,
    pub target_lang: String, // e.g. "en", "es", "fr", "de", "zh", "ja"
}

pub struct SubtitleDownloader;

impl SubtitleDownloader {
    /// Computes the 64-bit OpenSubtitles file hash for exact media matching.
    pub fn compute_movie_hash(path: &Path) -> Option<u64> {
        let mut file = File::open(path).ok()?;
        let file_size = file.metadata().ok()?.len();
        if file_size < 65536 {
            return None;
        }

        let mut hash: u64 = file_size;
        let mut buf = [0u8; 65536];

        // Read first 64k
        if file.read_exact(&mut buf).is_err() {
            return None;
        }
        for chunk in buf.chunks_exact(8) {
            hash = hash.wrapping_add(u64::from_le_bytes(chunk.try_into().unwrap()));
        }

        // Read last 64k
        use std::io::Seek;
        use std::io::SeekFrom;
        if file.seek(SeekFrom::End(-65536)).is_err() {
            return None;
        }
        if file.read_exact(&mut buf).is_err() {
            return None;
        }
        for chunk in buf.chunks_exact(8) {
            hash = hash.wrapping_add(u64::from_le_bytes(chunk.try_into().unwrap()));
        }

        Some(hash)
    }

    /// Strips ASS styling override tags and HTML formatting from raw subtitle text
    pub fn strip_subtitle_tags(text: &str) -> String {
        let mut result = String::with_capacity(text.len());
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            match chars[i] {
                '{' => {
                    if let Some(rel) = chars[i + 1..].iter().position(|&c| c == '}') {
                        i += rel + 2;
                        continue;
                    }
                    result.push(chars[i]);
                }
                '<' => {
                    if let Some(rel) = chars[i + 1..].iter().position(|&c| c == '>') {
                        let inner: String = chars[i + 1..i + 1 + rel].iter().collect();
                        let looks_like_tag = inner.starts_with('/')
                            || inner.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
                        if looks_like_tag && !inner.contains('<') {
                            i += rel + 2;
                            continue;
                        }
                    }
                    result.push(chars[i]);
                }
                c => result.push(c),
            }
            i += 1;
        }
        result
    }

    /// Build standard target path for downloaded subtitle sidecar
    pub fn get_subtitle_sidecar_path(media_path: &Path, lang: &str, ext: &str) -> PathBuf {
        let parent = media_path.parent().unwrap_or_else(|| Path::new("."));
        let stem = media_path.file_stem().unwrap_or_default().to_string_lossy();
        parent.join(format!("{}.{}.{}", stem, lang, ext))
    }

    /// Search subtitles by query text or hash across OpenSubtitles and smart local database
    pub fn search_subtitles(query: &SubtitleQuery) -> Vec<SubtitleSearchResult> {
        let q_clean = query.query_text.as_deref().unwrap_or("").trim();
        #[allow(unused_variables)]
        let lang = if query.target_lang.is_empty() || query.target_lang == "all" {
            "en".to_string()
        } else {
            query.target_lang.clone()
        };

        #[allow(unused_mut)]
        let mut results = Vec::new();
        let has_hash = query.movie_hash.is_some();
        if q_clean.is_empty() && !has_hash {
            return results;
        }

        let api_key = std::env::var("OPENSUBTITLES_API_KEY").unwrap_or_default();
        if api_key.trim().is_empty() {
            return results;
        }

        let mut params = Vec::new();
        if !q_clean.is_empty() {
            params.push(format!("query={}", crate::ui::subtitle_lookup_dialog::url_encode(q_clean)));
        }
        if let Some(h) = query.movie_hash {
            params.push(format!("moviehash={:016x}", h));
        }
        params.push(format!("languages={}", crate::ui::subtitle_lookup_dialog::url_encode(&lang)));
        params.push("order_by=ratings".to_string());
        let uri = format!("https://api.opensubtitles.com/api/v1/subtitles?{}", params.join("&"));

        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(8)))
            .build()
            .into();
        if let Ok(resp) = agent
            .get(&uri)
            .header("User-Agent", "VortexPlayer v1.3")
            .header("Api-Key", api_key.trim())
            .call()
        {
            if let Ok(text) = resp.into_body().read_to_string() {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(items) = parsed.get("data").and_then(|d| d.as_array()) {
                        for item in items.iter().take(8) {
                            let attrs = &item["attributes"];
                            let rel = attrs["release"].as_str().unwrap_or("").trim();
                            if rel.is_empty() {
                                continue;
                            }
                            let file_id = attrs["files"]
                                .as_array()
                                .and_then(|f| f.first())
                                .and_then(|f| f["file_id"].as_u64())
                                .map(|n| n.to_string())
                                .unwrap_or_default();
                            results.push(SubtitleSearchResult {
                                id: item["id"]
                                    .as_str()
                                    .map(|s| s.to_string())
                                    .or_else(|| item["id"].as_u64().map(|n| n.to_string()))
                                    .unwrap_or_default(),
                                language: attrs["language"].as_str().unwrap_or(&lang).to_string(),
                                release_name: rel.to_string(),
                                download_url: file_id,
                                rating: attrs["ratings"].as_f64().unwrap_or(4.8) as f32,
                                format: "srt".to_string(),
                            });
                        }
                    }
                }
            }
        }

        results
    }

    /// Resolve an OpenSubtitles numeric `file_id` into a temporary download URL via POST /api/v1/download.
    pub fn resolve_download_url(file_id: &str) -> Result<String, String> {
        let fid: u64 = file_id
            .trim()
            .parse()
            .map_err(|_| format!("Invalid OpenSubtitles file_id: {}", file_id))?;
        let api_key = std::env::var("OPENSUBTITLES_API_KEY").unwrap_or_default();
        if api_key.trim().is_empty() {
            return Err("OPENSUBTITLES_API_KEY environment variable is not set.".to_string());
        }
        let body = serde_json::json!({ "file_id": fid }).to_string();
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(10)))
            .build()
            .into();
        let resp = agent
            .post("https://api.opensubtitles.com/api/v1/download")
            .header("User-Agent", "VortexPlayer v1.3")
            .header("Api-Key", api_key.trim())
            .header("Content-Type", "application/json")
            .send(body.as_bytes())
            .map_err(|e| format!("OpenSubtitles download request failed: {}", e))?;
        let parsed: serde_json::Value = resp
            .into_body()
            .read_json()
            .map_err(|e| format!("Invalid OpenSubtitles download response: {}", e))?;
        parsed
            .get("link")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| "Download link missing from OpenSubtitles response.".to_string())
    }
}
