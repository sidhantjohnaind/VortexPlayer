use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktDeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_url: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktToken {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
}

/// Step 1 of Trakt OAuth2 Device Flow: generates a user code to authorize at `trakt.tv/activate`.
pub fn generate_device_code(client_id: &str) -> Result<TraktDeviceCode, String> {
    let body = serde_json::json!({ "client_id": client_id.trim() }).to_string();
    let (code, resp) = super::http_post_json("https://api.trakt.tv/oauth/device/code", &body, &[])?;
    if code == 200 {
        serde_json::from_str(&resp).map_err(|e| format!("Parse error: {}", e))
    } else {
        Err(format!("Trakt device code HTTP {}: {}", code, resp))
    }
}

/// Step 2 of Trakt OAuth2 Device Flow: polls for access & refresh tokens.
pub fn poll_device_token(
    device_code: &str,
    client_id: &str,
    client_secret: &str,
) -> Result<Option<TraktToken>, String> {
    let body = serde_json::json!({
        "code": device_code,
        "client_id": client_id.trim(),
        "client_secret": client_secret.trim(),
    })
    .to_string();
    let (code, resp) = super::http_post_json("https://api.trakt.tv/oauth/device/token", &body, &[])?;
    match code {
        200 => {
            let tok: TraktToken = serde_json::from_str(&resp).map_err(|e| format!("Parse error: {}", e))?;
            Ok(Some(tok))
        }
        400 => Ok(None), // Authorization pending
        410 => Err("Device code expired".to_string()),
        418 => Err("User denied authorization".to_string()),
        _ => Err(format!("Trakt token HTTP {}: {}", code, resp)),
    }
}

/// Scrobbles playback state (`start`, `pause`, or `stop`) to Trakt.tv.
/// Trakt marks an item as watched when `action == "stop"` and `progress >= 80.0`.
pub fn scrobble(
    action: &str,
    access_token: &str,
    client_id: &str,
    imdb_id: Option<&str>,
    title: &str,
    year: Option<u32>,
    season: Option<u32>,
    episode: Option<u32>,
    progress_pct: f64,
) -> Result<(), String> {
    if access_token.trim().is_empty() || client_id.trim().is_empty() {
        return Err("Trakt not configured".to_string());
    }
    let progress = if progress_pct.is_finite() {
        progress_pct.clamp(0.0, 100.0)
    } else {
        0.0
    };

    let payload = if let (Some(s), Some(e)) = (season, episode) {
        let show = if let Some(imdb) = imdb_id {
            serde_json::json!({ "ids": { "imdb": imdb } })
        } else {
            serde_json::json!({ "title": title, "year": year })
        };
        serde_json::json!({
            "show": show,
            "episode": { "season": s, "number": e },
            "progress": progress,
        })
    } else {
        let movie = if let Some(imdb) = imdb_id {
            serde_json::json!({ "ids": { "imdb": imdb } })
        } else {
            serde_json::json!({ "title": title, "year": year })
        };
        serde_json::json!({
            "movie": movie,
            "progress": progress,
        })
    };

    let auth_header = format!("Bearer {}", access_token.trim());
    let url = format!("https://api.trakt.tv/scrobble/{}", action);
    let (code, resp) = super::http_post_json(
        &url,
        &payload.to_string(),
        &[
            ("Authorization", &auth_header),
            ("trakt-api-version", "2"),
            ("trakt-api-key", client_id.trim()),
        ],
    )?;
    if (200..300).contains(&code) {
        Ok(())
    } else {
        Err(format!("Trakt scrobble HTTP {}: {}", code, resp))
    }
}
