use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkipKind {
    Intro,
    Outro,
    Recap,
    Preview,
    Filler,
}

impl SkipKind {
    pub fn label(&self) -> &'static str {
        match self {
            SkipKind::Intro => "Skip Intro",
            SkipKind::Outro => "Skip Outro",
            SkipKind::Recap => "Skip Recap",
            SkipKind::Preview => "Skip Preview",
            SkipKind::Filler => "Skip Filler",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkipSegment {
    pub start_sec: f64,
    pub end_sec: f64,
    pub kind: SkipKind,
    pub source: String,
}

/// 5-tier Smart Skip lookup:
/// AnimeSkip -> SkipDB -> IntroHater -> AniSkip -> IntroDB
pub fn fetch_skip_segments(
    show_name: &str,
    imdb_id: Option<&str>,
    mal_id: Option<u32>,
    season: u32,
    episode: u32,
    introhater_key: &str,
    introdb_key: &str,
    introdb_auto_submit: bool,
) -> Vec<SkipSegment> {
    // Tier 1: AnimeSkip (GraphQL)
    if !show_name.is_empty() {
        let segs = query_animeskip(show_name, episode);
        if !segs.is_empty() {
            if introdb_auto_submit && !introdb_key.is_empty() {
                if let (Some(imdb), Some(intro)) = (imdb_id, segs.iter().find(|s| s.kind == SkipKind::Intro)) {
                    let _ = submit_introdb(introdb_key, imdb, season, episode, intro.start_sec, intro.end_sec);
                }
            }
            return segs;
        }
    }

    // Tier 2: SkipDB (cached community JSON/DB if reachable)
    if let Some(imdb) = imdb_id {
        let segs = query_skipdb(imdb, season, episode);
        if !segs.is_empty() {
            return segs;
        }
    }

    // Tier 3: IntroHater (requires Debrid API key)
    if let Some(imdb) = imdb_id {
        if !introhater_key.trim().is_empty() {
            let segs = query_introhater(introhater_key.trim(), imdb, season, episode);
            if !segs.is_empty() {
                if introdb_auto_submit && !introdb_key.is_empty() {
                    if let Some(intro) = segs.iter().find(|s| s.kind == SkipKind::Intro) {
                        let _ = submit_introdb(introdb_key, imdb, season, episode, intro.start_sec, intro.end_sec);
                    }
                }
                return segs;
            }
        }
    }

    // Tier 4: AniSkip (MAL ID)
    if let Some(mid) = mal_id {
        let segs = query_aniskip(mid, episode, None);
        if !segs.is_empty() {
            return segs;
        }
    }

    // Tier 5: IntroDB (universal fallback)
    if let Some(imdb) = imdb_id {
        let segs = query_introdb(imdb, season, episode);
        if !segs.is_empty() {
            return segs;
        }
    }

    Vec::new()
}

fn query_animeskip(show_name: &str, episode: u32) -> Vec<SkipSegment> {
    let mut gql_escaped = String::with_capacity(show_name.len());
    for c in show_name.chars() {
        match c {
            '\\' => gql_escaped.push_str("\\\\"),
            '"' => gql_escaped.push_str("\\\""),
            '\n' => gql_escaped.push_str("\\n"),
            '\r' => gql_escaped.push_str("\\r"),
            '\t' => gql_escaped.push_str("\\t"),
            c if c.is_control() => {}
            _ => gql_escaped.push(c),
        }
    }
    let gql = format!(
        r#"query {{ searchShows(search: "{}", limit: 1) {{ id name episodes(limit: 50) {{ number timestamps {{ at type {{ name }} }} }} }} }}"#,
        gql_escaped
    );
    let query = serde_json::json!({ "query": gql }).to_string();
    let Ok((code, body)) = super::http_post_json(
        "https://api.anime-skip.com/graphql",
        &query,
        &[("X-Client-ID", "ZGfO0sMF3eCwLYf8yMSCJjlynwNGRXWE")],
    ) else {
        return Vec::new();
    };
    if code != 200 {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
        return Vec::new();
    };
    let Some(shows) = val.pointer("/data/searchShows").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let Some(episodes) = shows.first().and_then(|s| s.get("episodes")).and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let ep_str = episode.to_string();
    let Some(ep) = episodes.iter().find(|e| {
        e.get("number")
            .and_then(|v| v.as_str().map(|s| s == ep_str).or_else(|| v.as_u64().map(|n| n == episode as u64)))
            .unwrap_or(false)
    }) else {
        return Vec::new();
    };
    let Some(ts_list) = ep.get("timestamps").and_then(|v| v.as_array()) else {
        return Vec::new();
    };

    let mut parsed: Vec<(f64, String)> = ts_list
        .iter()
        .filter_map(|t| {
            let at = t.get("at")?.as_f64()?;
            let name = t.pointer("/type/name")?.as_str()?.to_string();
            Some((at, name))
        })
        .collect();
    parsed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut out = Vec::new();
    for (i, (at, name)) in parsed.iter().enumerate() {
        let lower = name.to_lowercase();
        let kind = if lower.contains("intro") {
            SkipKind::Intro
        } else if lower.contains("credit") || lower.contains("outro") {
            SkipKind::Outro
        } else if lower.contains("recap") {
            SkipKind::Recap
        } else if lower.contains("preview") {
            SkipKind::Preview
        } else if lower.contains("filler") {
            SkipKind::Filler
        } else {
            continue;
        };
        let end_sec = parsed.get(i + 1).map(|n| n.0).unwrap_or(at + 90.0).min(at + 180.0);
        if end_sec > at + 3.0 {
            out.push(SkipSegment {
                start_sec: *at,
                end_sec,
                kind,
                source: "AnimeSkip".to_string(),
            });
        }
    }
    out
}

fn query_skipdb(imdb_id: &str, season: u32, episode: u32) -> Vec<SkipSegment> {
    let url = format!(
        "https://busy-jacinta-shugi-c2885b2e.koyeb.app/api/skip/{}/{}/{}",
        imdb_id, season, episode
    );
    let Ok(body) = super::http_get(&url, &[]) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let (Some(s), Some(e)) = (
        val.get("start").or_else(|| val.get("start_sec")).and_then(|v| v.as_f64()),
        val.get("end").or_else(|| val.get("end_sec")).and_then(|v| v.as_f64()),
    ) {
        if e > s {
            out.push(SkipSegment {
                start_sec: s,
                end_sec: e,
                kind: SkipKind::Intro,
                source: "SkipDB".to_string(),
            });
        }
    }
    out
}

fn query_introhater(api_key: &str, imdb_id: &str, season: u32, episode: u32) -> Vec<SkipSegment> {
    let url = format!("https://introhater.com/api/segments/{}:{}:{}", imdb_id, season, episode);
    let Ok(body) = super::http_get(&url, &[("X-API-Key", api_key), ("User-Agent", "VortexPlayer/1.3")]) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
        return Vec::new();
    };
    let Some(arr) = val.get("segments").and_then(|v| v.as_array()).or_else(|| val.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|seg| {
            let start = seg.get("startTime").or_else(|| seg.get("start_sec"))?.as_f64()?;
            let end = seg.get("endTime").or_else(|| seg.get("end_sec"))?.as_f64()?;
            let cat = seg.get("category").and_then(|v| v.as_str()).unwrap_or("intro").to_lowercase();
            let kind = match cat.as_str() {
                "outro" | "credits" => SkipKind::Outro,
                "recap" => SkipKind::Recap,
                "preview" => SkipKind::Preview,
                _ => SkipKind::Intro,
            };
            if end > start {
                Some(SkipSegment {
                    start_sec: start,
                    end_sec: end,
                    kind,
                    source: "IntroHater".to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

fn query_aniskip(mal_id: u32, episode: u32, episode_length: Option<f64>) -> Vec<SkipSegment> {
    let ep_len = episode_length.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0);
    let url = if ep_len > 0.0 {
        format!(
            "https://api.aniskip.com/v2/skip-times/{}/{}?types[]=op&types[]=ed&types[]=recap&episodeLength={:.0}",
            mal_id, episode, ep_len
        )
    } else {
        format!(
            "https://api.aniskip.com/v2/skip-times/{}/{}?types[]=op&types[]=ed&types[]=recap&episodeLength=0",
            mal_id, episode
        )
    };
    let Ok(body) = super::http_get(&url, &[]) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
        return Vec::new();
    };
    let Some(results) = val.get("results").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    results
        .iter()
        .filter_map(|r| {
            let iv = r.get("interval")?;
            let start = iv.get("startTime")?.as_f64()?;
            let end = iv.get("endTime")?.as_f64()?;
            let kind = match r.get("skipType").and_then(|v| v.as_str()).unwrap_or("op") {
                "ed" => SkipKind::Outro,
                "recap" => SkipKind::Recap,
                _ => SkipKind::Intro,
            };
            if end > start {
                Some(SkipSegment {
                    start_sec: start,
                    end_sec: end,
                    kind,
                    source: "AniSkip".to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

fn query_introdb(imdb_id: &str, season: u32, episode: u32) -> Vec<SkipSegment> {
    let url = format!(
        "https://api.introdb.app/intro?imdb_id={}&season={}&episode={}",
        imdb_id, season, episode
    );
    let Ok(body) = super::http_get(&url, &[]) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let (Some(s), Some(e)) = (
        val.get("start_sec").and_then(|v| v.as_f64()),
        val.get("end_sec").and_then(|v| v.as_f64()),
    ) {
        if e > s {
            out.push(SkipSegment {
                start_sec: s,
                end_sec: e,
                kind: SkipKind::Intro,
                source: "IntroDB".to_string(),
            });
        }
    }
    out
}

/// Submits an intro timestamp range (duration 5..=180s) to IntroDB.
pub fn submit_introdb(
    api_key: &str,
    imdb_id: &str,
    season: u32,
    episode: u32,
    start_sec: f64,
    end_sec: f64,
) -> Result<String, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("IntroDB API key is empty".to_string());
    }
    let dur = end_sec - start_sec;
    if !(5.0..=180.0).contains(&dur) {
        return Err(format!("Intro duration must be 5–180s (got {:.1}s)", dur));
    }
    let payload = serde_json::json!({
        "imdb_id": imdb_id,
        "season": season,
        "episode": episode,
        "start_sec": start_sec,
        "end_sec": end_sec,
    })
    .to_string();

    let (code, body) = super::http_post_json(
        "https://api.introdb.app/submit",
        &payload,
        &[("X-API-Key", key), ("User-Agent", "VortexPlayer/1.3")],
    )?;
    if (200..300).contains(&code) {
        Ok("Submitted to IntroDB!".to_string())
    } else {
        Err(format!("IntroDB HTTP {}: {}", code, body))
    }
}
