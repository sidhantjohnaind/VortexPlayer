#![allow(dead_code)]

use super::player::TrackInfo;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackPriorityConfig {
    pub preferred_subtitle_languages: Vec<String>,
    pub preferred_audio_languages: Vec<String>,
    pub prefer_forced_subtitles: bool,
    pub ignore_sdh_subtitles: bool,
    pub ignore_commentary: bool,
    pub prefer_surround_audio: bool,
    pub preferred_codecs: Vec<String>,
}

impl Default for TrackPriorityConfig {
    fn default() -> Self {
        Self {
            preferred_subtitle_languages: vec![
                "hi".to_string(),
                "hin".to_string(),
                "hindi".to_string(),
                "en".to_string(),
                "eng".to_string(),
                "english".to_string(),
                "ja".to_string(),
                "jpn".to_string(),
            ],
            preferred_audio_languages: vec![
                "ja".to_string(),
                "jpn".to_string(),
                "japanese".to_string(),
                "hi".to_string(),
                "hin".to_string(),
                "hindi".to_string(),
                "en".to_string(),
                "eng".to_string(),
                "english".to_string(),
            ],
            prefer_forced_subtitles: false,
            ignore_sdh_subtitles: false,
            ignore_commentary: true,
            prefer_surround_audio: true,
            preferred_codecs: vec![
                "truehd".to_string(),
                "dts-hd".to_string(),
                "flac".to_string(),
                "eac3".to_string(),
                "ac3".to_string(),
                "aac".to_string(),
                "opus".to_string(),
            ],
        }
    }
}

fn has_word_token(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    haystack
        .split(|c: char| !c.is_alphanumeric())
        .any(|tok| !tok.is_empty() && tok == needle)
}

fn lang_group_rank(lang_list: &[String], lang_lower: &str, title_lower: &str) -> Option<usize> {
    fn canonical(s: &str) -> &str {
        match s {
            "hi" | "hin" | "hindi" => "hi",
            "en" | "eng" | "english" => "en",
            "ja" | "jpn" | "japanese" => "ja",
            "es" | "spa" | "spanish" => "es",
            "fr" | "fre" | "fra" | "french" => "fr",
            "de" | "ger" | "deu" | "german" => "de",
            "zh" | "chi" | "zho" | "chinese" => "zh",
            "ko" | "kor" | "korean" => "ko",
            other => other,
        }
    }
    let mut seen_groups: Vec<String> = Vec::new();
    for pref in lang_list {
        let p = pref.to_lowercase();
        let grp = canonical(&p).to_string();
        let rank = if let Some(pos) = seen_groups.iter().position(|g| g == &grp) {
            pos
        } else {
            seen_groups.push(grp.clone());
            seen_groups.len() - 1
        };
        if (!lang_lower.is_empty() && (lang_lower == p || canonical(lang_lower) == grp))
            || has_word_token(title_lower, &p)
        {
            return Some(rank);
        }
    }
    None
}

impl TrackPriorityConfig {
    /// Builds a TrackPriorityConfig from the user's active AppConfig
    pub fn from_config(config: &crate::config::AppConfig) -> Self {
        let preferred_audio_languages: Vec<String> = config
            .audio_languages
            .split(&[',', ' ', ';'][..])
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        let preferred_subtitle_languages: Vec<String> = config
            .subtitle_languages
            .split(&[',', ' ', ';'][..])
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        Self {
            preferred_subtitle_languages,
            preferred_audio_languages,
            prefer_forced_subtitles: config.prefer_forced_subtitles,
            ignore_sdh_subtitles: config.ignore_sdh_subtitles,
            ignore_commentary: config.ignore_commentary_audio,
            prefer_surround_audio: config.prefer_surround_audio,
            preferred_codecs: vec![
                "truehd".to_string(),
                "dts-hd".to_string(),
                "flac".to_string(),
                "eac3".to_string(),
                "ac3".to_string(),
                "aac".to_string(),
                "opus".to_string(),
            ],
        }
    }

    /// Evaluates all available subtitle tracks and returns the highest-scoring track ID
    pub fn select_best_subtitle_track(&self, sub_tracks: &[TrackInfo]) -> Option<i64> {
        if sub_tracks.is_empty() {
            return None;
        }

        let mut best_id = None;
        let mut highest_score = i32::MIN;

        for track in sub_tracks {
            let mut score = 0;
            let title_lower = track.title.to_lowercase();
            let lang_lower = track.lang.to_lowercase();

            // Skip commentary if configured
            if self.ignore_commentary && (title_lower.contains("commentary") || title_lower.contains("director")) {
                score -= 500;
            }

            // Skip SDH if configured (use word boundaries so "cc" does not match "accent")
            if self.ignore_sdh_subtitles && (has_word_token(&title_lower, "sdh") || has_word_token(&title_lower, "cc")) {
                score -= 100;
            }

            // Bonus for forced
            if self.prefer_forced_subtitles && (has_word_token(&title_lower, "forced") || track.is_default) {
                score += 80;
            }

            // Match language rank (grouped by canonical ISO language so aliases share equal priority)
            let matched_lang = if let Some(rank) = lang_group_rank(&self.preferred_subtitle_languages, &lang_lower, &title_lower) {
                score += 1000 - rank as i32 * 50;
                true
            } else {
                false
            };

            if !matched_lang && track.is_default {
                score += 50;
            }

            // Format preference (ASS/SSA > SRT > VTT)
            if track.codec.to_lowercase().contains("ass") || track.codec.to_lowercase().contains("ssa") {
                score += 40;
            } else if track.codec.to_lowercase().contains("subrip") || track.codec.to_lowercase().contains("srt") {
                score += 20;
            }

            if score > highest_score {
                highest_score = score;
                best_id = Some(track.id);
            }
        }

        best_id
    }

    /// Evaluates all available audio tracks and returns the highest-scoring track ID
    pub fn select_best_audio_track(&self, audio_tracks: &[TrackInfo]) -> Option<i64> {
        if audio_tracks.is_empty() {
            return None;
        }

        let mut best_id = None;
        let mut highest_score = i32::MIN;

        for track in audio_tracks {
            let mut score = 0;
            let title_lower = track.title.to_lowercase();
            let lang_lower = track.lang.to_lowercase();
            let codec_lower = track.codec.to_lowercase();

            // Skip commentary
            if self.ignore_commentary && (title_lower.contains("commentary") || title_lower.contains("director")) {
                score -= 500;
            }

            // Match language rank (grouped by canonical ISO language)
            let matched_lang = if let Some(rank) = lang_group_rank(&self.preferred_audio_languages, &lang_lower, &title_lower) {
                score += 1000 - rank as i32 * 60;
                true
            } else {
                false
            };

            if !matched_lang && track.is_default {
                score += 50;
            }

            // Surround sound channels weighting (7.1 > 5.1 > 2.0)
            if self.prefer_surround_audio {
                if track.channels.contains("7.1") || track.channels.contains("8") || title_lower.contains("7.1") {
                    score += 150;
                } else if track.channels.contains("5.1") || track.channels.contains("6") || title_lower.contains("5.1") {
                    score += 100;
                }
            }

            // Codec ranking (TrueHD > DTS-HD > FLAC > E-AC3 > AAC)
            for (idx, pref_codec) in self.preferred_codecs.iter().enumerate() {
                if codec_lower.contains(&pref_codec.to_lowercase()) {
                    score += 80 - idx as i32 * 10;
                    break;
                }
            }

            if score > highest_score {
                highest_score = score;
                best_id = Some(track.id);
            }
        }

        best_id
    }
}
