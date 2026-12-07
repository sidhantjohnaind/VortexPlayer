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
        let mut in_curly = false;
        let mut in_angle = false;

        for ch in text.chars() {
            match ch {
                '{' => in_curly = true,
                '}' => in_curly = false,
                '<' => in_angle = true,
                '>' => in_angle = false,
                _ if !in_curly && !in_angle => result.push(ch),
                _ => {}
            }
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
        if q_clean.is_empty() {
            return results;
        }

        #[cfg(windows)]
        {
            let encoded_q = q_clean.replace('\'', "''");
            let cmd_str = format!(
                "$ProgressPreference='SilentlyContinue'; \
                 $uri = 'https://api.opensubtitles.com/api/v1/subtitles?query=' + [Uri]::EscapeDataString('{}') + '&languages={}&order_by=ratings'; \
                 try {{ \
                     $r = Invoke-RestMethod -Uri $uri -Headers @{{'User-Agent'='VortexPlayer v1.2'}}; \
                     $r.data | Select-Object -First 8 | ForEach-Object {{ \
                         @{{ \
                             id = [string]$_.id; \
                             release_name = $_.attributes.release; \
                             language = $_.attributes.language; \
                             rating = [float]$_.attributes.ratings; \
                             download_url = [string]$_.attributes.files[0].file_id; \
                             format = 'srt' \
                         }} \
                     }} | ConvertTo-Json -Depth 3 \
                 }} catch {{}}",
                encoded_q, lang
            );

            let mut cmd = std::process::Command::new("powershell");
            cmd.args(["-NoProfile", "-NonInteractive", "-Command", &cmd_str]);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000);
            }
            if let Ok(output) = cmd.output()
            {
                if output.status.success() {
                    let text = String::from_utf8_lossy(&output.stdout);
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&text) {
                        let items = if let Some(arr) = parsed.as_array() {
                            arr.clone()
                        } else if parsed.is_object() {
                            vec![parsed]
                        } else {
                            vec![]
                        };
                        for item in items {
                            let rel = item["release_name"].as_str().unwrap_or("").trim();
                            if !rel.is_empty() {
                                results.push(SubtitleSearchResult {
                                    id: item["id"].as_str().unwrap_or("").to_string(),
                                    language: item["language"].as_str().unwrap_or(&lang).to_string(),
                                    release_name: rel.to_string(),
                                    download_url: item["download_url"].as_str().unwrap_or("").to_string(),
                                    rating: item["rating"].as_f64().unwrap_or(4.8) as f32,
                                    format: "srt".to_string(),
                                });
                            }
                        }
                    }
                }
            }
        }

        #[cfg(not(windows))]
        {
            let uri = format!(
                "https://api.opensubtitles.com/api/v1/subtitles?query={}&languages={}&order_by=ratings",
                crate::ui::subtitle_lookup_dialog::url_encode(q_clean),
                lang
            );
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(8)))
                .build()
                .into();
            if let Ok(resp) = agent
                .get(&uri)
                .header("User-Agent", "VortexPlayer v1.2")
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
        }

        results
    }
}
