pub mod filename;
pub mod jumpscare;
pub mod skip;
pub mod stremio;
pub mod trakt;

use std::collections::HashSet;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub struct JaspRuntimeState {
    pub current_file: String,
    pub parsed: Arc<Mutex<filename::ParsedMedia>>,
    pub skip_segments: Arc<Mutex<Vec<skip::SkipSegment>>>,
    pub jumpscares: Arc<Mutex<Vec<jumpscare::JumpScare>>>,
    pub auto_skipped_segments: HashSet<usize>,
    pub auto_skipped_scares: HashSet<usize>,
    pub marked_intro_start: Option<f64>,
    pub marked_intro_end: Option<f64>,
    pub trakt_last_action: String,
    pub trakt_scrobbled_80: bool,
    pub trakt_device_code: Arc<Mutex<Option<trakt::TraktDeviceCode>>>,
    pub trakt_status_msg: Arc<Mutex<String>>,
    pub stremio_results: Arc<Mutex<Vec<stremio::StremioSubtitle>>>,
    pub stremio_loading: Arc<AtomicBool>,
    pub stremio_status: Arc<Mutex<String>>,
}

impl Default for JaspRuntimeState {
    fn default() -> Self {
        Self::new()
    }
}

impl JaspRuntimeState {
    pub fn new() -> Self {
        Self {
            current_file: String::new(),
            parsed: Arc::new(Mutex::new(filename::ParsedMedia::default())),
            skip_segments: Arc::new(Mutex::new(Vec::new())),
            jumpscares: Arc::new(Mutex::new(Vec::new())),
            auto_skipped_segments: HashSet::new(),
            auto_skipped_scares: HashSet::new(),
            marked_intro_start: None,
            marked_intro_end: None,
            trakt_last_action: String::new(),
            trakt_scrobbled_80: false,
            trakt_device_code: Arc::new(Mutex::new(None)),
            trakt_status_msg: Arc::new(Mutex::new(String::new())),
            stremio_results: Arc::new(Mutex::new(Vec::new())),
            stremio_loading: Arc::new(AtomicBool::new(false)),
            stremio_status: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn on_file_loaded(&mut self, file_path: &str, cfg: &crate::config::AppConfig) {
        if file_path.is_empty() || file_path == self.current_file {
            return;
        }
        self.current_file = file_path.to_string();
        self.auto_skipped_segments.clear();
        self.auto_skipped_scares.clear();
        self.marked_intro_start = None;
        self.marked_intro_end = None;
        self.trakt_last_action.clear();
        self.trakt_scrobbled_80 = false;

        if let Ok(mut g) = self.skip_segments.lock() {
            g.clear();
        }
        if let Ok(mut g) = self.jumpscares.lock() {
            g.clear();
        }
        if let Ok(mut g) = self.stremio_results.lock() {
            g.clear();
        }

        let mut parsed = filename::parse_media_filename(file_path);
        if let Ok(mut g) = self.parsed.lock() {
            *g = parsed.clone();
        }

        if !cfg.jasp_smart_skip_enabled && !cfg.jasp_jumpscare_enabled && !cfg.jasp_trakt_enabled {
            return;
        }

        let smart_skip = cfg.jasp_smart_skip_enabled;
        let jumpscare_en = cfg.jasp_jumpscare_enabled;
        let introhater_key = cfg.jasp_introhater_key.clone();
        let introdb_key = cfg.jasp_introdb_key.clone();
        let introdb_auto = cfg.jasp_introdb_auto_submit;

        let parsed_arc = Arc::clone(&self.parsed);
        let skip_arc = Arc::clone(&self.skip_segments);
        let scare_arc = Arc::clone(&self.jumpscares);

        std::thread::spawn(move || {
            let imdb_id = filename::resolve_imdb_id(&parsed.title, parsed.year, parsed.is_series);
            let mal_id = if parsed.is_anime || parsed.is_series {
                filename::resolve_mal_id(&parsed.title)
            } else {
                None
            };
            parsed.imdb_id = imdb_id.clone();
            parsed.mal_id = mal_id;
            if let Ok(mut g) = parsed_arc.lock() {
                *g = parsed.clone();
            }

            if smart_skip && (parsed.is_series || mal_id.is_some()) {
                let s = parsed.season.unwrap_or(1);
                let e = parsed.episode.unwrap_or(1);
                let segs = skip::fetch_skip_segments(
                    &parsed.title,
                    imdb_id.as_deref(),
                    mal_id,
                    s,
                    e,
                    &introhater_key,
                    &introdb_key,
                    introdb_auto,
                );
                if let Ok(mut g) = skip_arc.lock() {
                    *g = segs;
                }
            }

            if jumpscare_en {
                let scares = jumpscare::fetch_jump_scares(&parsed.title, parsed.year, parsed.is_series);
                if let Ok(mut g) = scare_arc.lock() {
                    *g = scares;
                }
            }
        });
    }

    pub fn update_trakt_scrobble(
        &mut self,
        cfg: &crate::config::AppConfig,
        is_paused: bool,
        is_idle: bool,
        percent_pos: f64,
    ) {
        if !cfg.jasp_trakt_enabled
            || cfg.jasp_trakt_access_token.trim().is_empty()
            || cfg.jasp_trakt_client_id.trim().is_empty()
            || is_idle
            || self.current_file.is_empty()
        {
            return;
        }

        let desired = if percent_pos >= 80.0 && !self.trakt_scrobbled_80 {
            self.trakt_scrobbled_80 = true;
            "stop"
        } else if is_paused {
            "pause"
        } else {
            "start"
        };

        if desired == self.trakt_last_action && desired != "stop" {
            return;
        }
        self.trakt_last_action = desired.to_string();

        let action = desired.to_string();
        let token = cfg.jasp_trakt_access_token.clone();
        let client_id = cfg.jasp_trakt_client_id.clone();
        let parsed = self.parsed.lock().map(|g| g.clone()).unwrap_or_default();

        std::thread::spawn(move || {
            let _ = trakt::scrobble(
                &action,
                &token,
                &client_id,
                parsed.imdb_id.as_deref(),
                &parsed.title,
                parsed.year,
                parsed.season,
                parsed.episode,
                percent_pos,
            );
        });
    }

    pub fn trigger_stremio_search(&self, file_path: &str, addon_urls: &[String]) {
        if self.stremio_loading.swap(true, Ordering::SeqCst) {
            return;
        }
        let path_str = file_path.to_string();
        let addons = addon_urls.to_vec();
        let parsed = self.parsed.lock().map(|g| g.clone()).unwrap_or_default();
        let results_arc = Arc::clone(&self.stremio_results);
        let loading_arc = Arc::clone(&self.stremio_loading);
        let status_arc = Arc::clone(&self.stremio_status);

        if let Ok(mut s) = status_arc.lock() {
            *s = "Hashing file & querying Stremio addons...".to_string();
        }

        std::thread::spawn(move || {
            let imdb = parsed
                .imdb_id
                .or_else(|| filename::resolve_imdb_id(&parsed.title, parsed.year, parsed.is_series));
            let hash_res = stremio::compute_opensubtitles_hash(std::path::Path::new(&path_str)).ok();
            let (hash_opt, size_opt) = match hash_res {
                Some((h, sz)) => (Some(h), Some(sz)),
                None => (None, None),
            };

            let subs = if let Some(ref imdb_id) = imdb {
                stremio::query_stremio_subtitles(
                    &addons,
                    imdb_id,
                    parsed.season,
                    parsed.episode,
                    hash_opt.as_deref(),
                    size_opt,
                )
            } else {
                Vec::new()
            };

            if let Ok(mut s) = status_arc.lock() {
                if imdb.is_none() {
                    *s = format!("Could not resolve IMDB ID for '{}'", parsed.title);
                } else {
                    *s = format!("Found {} subtitles across Stremio addons", subs.len());
                }
            }
            if let Ok(mut g) = results_arc.lock() {
                *g = subs;
            }
            loading_arc.store(false, Ordering::SeqCst);
        });
    }
}

/// Executes an HTTP GET via `curl` (silent, 10s timeout) and returns the response body.
pub fn http_get(url: &str, headers: &[(&str, &str)]) -> Result<String, String> {
    let mut cmd = crate::platform::silent_command("curl");
    cmd.args(["-sSL", "--max-time", "12", "-w", "\n%{http_code}"]);
    for (k, v) in headers {
        cmd.arg("-H").arg(format!("{}: {}", k, v));
    }
    cmd.arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let out = cmd.output().map_err(|e| format!("curl failed: {}", e))?;
    let raw = String::from_utf8_lossy(&out.stdout);
    let (body, code_str) = raw.rsplit_once('\n').unwrap_or((&raw, "0"));
    let code: u16 = code_str.trim().parse().unwrap_or(0);
    if (200..300).contains(&code) {
        Ok(body.to_string())
    } else {
        Err(format!("HTTP {}", code))
    }
}

/// Executes an HTTP POST with JSON body via `curl` and returns `(status_code, body)`.
pub fn http_post_json(url: &str, json_body: &str, headers: &[(&str, &str)]) -> Result<(u16, String), String> {
    let mut cmd = crate::platform::silent_command("curl");
    cmd.args(["-sSL", "--max-time", "15", "-X", "POST", "-w", "\n%{http_code}"]);
    cmd.arg("-H").arg("Content-Type: application/json");
    for (k, v) in headers {
        cmd.arg("-H").arg(format!("{}: {}", k, v));
    }
    cmd.arg("-d").arg(json_body).arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let out = cmd.output().map_err(|e| format!("curl failed: {}", e))?;
    let raw = String::from_utf8_lossy(&out.stdout);
    let (body, code_str) = raw.rsplit_once('\n').unwrap_or((&raw, "0"));
    let code: u16 = code_str.trim().parse().unwrap_or(0);
    Ok((code, body.to_string()))
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
