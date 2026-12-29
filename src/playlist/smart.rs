#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SmartPreset {
    #[default]
    UnwatchedOnly,
    Resolution4kOrHdr,
    LongVideosOver30m,
    ShortClipsUnder5m,
    LosslessAudio,
}

impl SmartPreset {
    pub const ALL: [SmartPreset; 5] = [
        SmartPreset::UnwatchedOnly,
        SmartPreset::Resolution4kOrHdr,
        SmartPreset::LongVideosOver30m,
        SmartPreset::ShortClipsUnder5m,
        SmartPreset::LosslessAudio,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SmartPreset::UnwatchedOnly => "Unwatched",
            SmartPreset::Resolution4kOrHdr => "4K / HDR",
            SmartPreset::LongVideosOver30m => "> 30 min",
            SmartPreset::ShortClipsUnder5m => "< 5 min",
            SmartPreset::LosslessAudio => "Lossless",
        }
    }

    pub fn matches_item(&self, path: &Path, title: &str, duration_secs: Option<f64>, history: &[PathBuf]) -> bool {
        let low = title.to_lowercase();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match self {
            SmartPreset::UnwatchedOnly => {
                let target_key = crate::engine::player::canonical_media_key(&path.to_string_lossy());
                !history.iter().any(|h| {
                    crate::engine::player::canonical_media_key(&h.to_string_lossy()) == target_key
                })
            }
            SmartPreset::Resolution4kOrHdr => {
                low.contains("2160p")
                    || low.contains("4k")
                    || low.contains("uhd")
                    || low.contains("hdr")
                    || low.contains("dovi")
                    || low.contains("dolby.vision")
            }
            SmartPreset::LongVideosOver30m => duration_secs.map_or(false, |d| d >= 1800.0),
            SmartPreset::ShortClipsUnder5m => duration_secs.map_or(false, |d| d > 0.0 && d <= 300.0),
            SmartPreset::LosslessAudio => {
                matches!(ext.as_str(), "flac" | "wav" | "alac" | "ape" | "wv" | "dsf" | "aiff")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SmartRule {
    Resolution4kOnly,
    HdrContentOnly,
    UnwatchedOnly,
    DurationMin(u64), // in minutes
    RecentFiles,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartPlaylist {
    pub name: String,
    pub rules: Vec<SmartRule>,
    pub items: Vec<PathBuf>,
}

impl SmartPlaylist {
    pub fn new(name: &str, rules: Vec<SmartRule>) -> Self {
        Self {
            name: name.to_string(),
            rules,
            items: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_preset_filters_items_accurately() {
        let p_4k = PathBuf::from("C:/Videos/Movie.2160p.HDR.mkv");
        let p_flac = PathBuf::from("C:/Music/Track.flac");
        let history = vec![p_flac.clone()];

        assert!(SmartPreset::Resolution4kOrHdr.matches_item(&p_4k, "Movie.2160p.HDR.mkv", Some(5400.0), &history));
        assert!(SmartPreset::UnwatchedOnly.matches_item(&p_4k, "Movie.2160p.HDR.mkv", Some(5400.0), &history));
        assert!(!SmartPreset::UnwatchedOnly.matches_item(&p_flac, "Track.flac", Some(210.0), &history));
        assert!(SmartPreset::LosslessAudio.matches_item(&p_flac, "Track.flac", Some(210.0), &history));
        assert!(SmartPreset::ShortClipsUnder5m.matches_item(&p_flac, "Track.flac", Some(210.0), &history));
        assert!(SmartPreset::LongVideosOver30m.matches_item(&p_4k, "Movie.2160p.HDR.mkv", Some(5400.0), &history));
    }
}
