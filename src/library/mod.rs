#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub path: PathBuf,
    pub title: String,
    pub poster_path: Option<PathBuf>,
    pub is_tv_show: bool,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub duration_secs: f64,
    pub last_played_pos: f64,
    pub is_favorite: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaLibrary {
    pub watch_folders: Vec<PathBuf>,
    pub items: Vec<MediaItem>,
}

impl MediaLibrary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scan_folder(&mut self, folder: &Path) {
        let mut visited = std::collections::HashSet::new();
        self.scan_folder_inner(folder, 0, &mut visited);
    }

    fn scan_folder_inner(
        &mut self,
        folder: &Path,
        depth: usize,
        visited: &mut std::collections::HashSet<PathBuf>,
    ) {
        if depth > 16 || !folder.exists() || !folder.is_dir() {
            return;
        }
        let canon = fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
        if !visited.insert(canon) {
            return;
        }

        let poster_names = ["poster.jpg", "cover.jpg", "folder.jpg", "poster.png", "cover.png", "folder.png"];

        // Look for folder-level poster
        let mut folder_poster = None;
        for p_name in poster_names {
            let p_path = folder.join(p_name);
            if p_path.exists() {
                folder_poster = Some(p_path);
                break;
            }
        }

        if let Ok(entries) = fs::read_dir(folder) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    self.scan_folder_inner(&path, depth + 1, visited);
                } else if crate::playlist::scanner::is_media_file(&path) {
                    let file_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Unknown").to_string();
                    
                    // Parse Season & Episode (e.g. S01E02)
                    let (is_tv, season, ep) = Self::parse_season_episode(&file_stem);

                    // Look for per-file poster (e.g. Movie.jpg)
                    let mut item_poster = folder_poster.clone();
                    for p_ext in &["jpg", "png", "webp"] {
                        let sidecar = path.with_extension(p_ext);
                        if sidecar.exists() {
                            item_poster = Some(sidecar);
                            break;
                        }
                    }

                    // Avoid duplicate paths (canonicalized across separators / extended prefixes)
                    let path_key = crate::engine::player::canonical_media_key(&path.to_string_lossy());
                    if !self.items.iter().any(|i| {
                        crate::engine::player::canonical_media_key(&i.path.to_string_lossy()) == path_key
                    }) {
                        let duration_secs = crate::playlist::probe_media_duration(&path).unwrap_or(0.0);
                        self.items.push(MediaItem {
                            path,
                            title: file_stem,
                            poster_path: item_poster,
                            is_tv_show: is_tv,
                            season,
                            episode: ep,
                            duration_secs,
                            last_played_pos: 0.0,
                            is_favorite: false,
                        });
                    }
                }
            }
        }
    }

    fn parse_season_episode(name: &str) -> (bool, Option<u32>, Option<u32>) {
        let upper = name.to_ascii_uppercase();
        let bytes = upper.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'S' && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()) {
                let s_start = i + 1;
                let mut s_end = s_start;
                while s_end < bytes.len() && bytes[s_end].is_ascii_digit() {
                    s_end += 1;
                }
                if s_end > s_start && s_end - s_start <= 3 && s_end < bytes.len() && bytes[s_end] == b'E' {
                    let e_start = s_end + 1;
                    let mut e_end = e_start;
                    while e_end < bytes.len() && bytes[e_end].is_ascii_digit() {
                        e_end += 1;
                    }
                    if e_end > e_start && e_end - e_start <= 4 {
                        if let (Ok(s), Ok(e)) = (
                            upper[s_start..s_end].parse::<u32>(),
                            upper[e_start..e_end].parse::<u32>(),
                        ) {
                            return (true, Some(s), Some(e));
                        }
                    }
                }
            }
            i += 1;
        }
        (false, None, None)
    }
}
