#![allow(dead_code)]

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq)]
pub struct DiscordPlaybackSnapshot {
    pub enabled: bool,
    pub privacy_mode: String,
    pub title: String,
    pub is_playing: bool,
    pub is_idle: bool,
    pub time_pos: f64,
    pub duration: f64,
    pub media_kind: String, // "Video" or "Music"
}

impl Default for DiscordPlaybackSnapshot {
    fn default() -> Self {
        Self {
            enabled: false,
            privacy_mode: "FullDetails".to_string(),
            title: String::new(),
            is_playing: false,
            is_idle: true,
            time_pos: 0.0,
            duration: 0.0,
            media_kind: "Video".to_string(),
        }
    }
}

pub struct DiscordRpcClient {
    tx: Sender<DiscordPlaybackSnapshot>,
    last_sent: DiscordPlaybackSnapshot,
    last_push: std::time::Instant,
}

impl DiscordRpcClient {
    // Public Discord Rich Presence Application ID registered for desktop media players
    const CLIENT_ID: &'static str = "1314658209128513617";

    pub fn new() -> Self {
        let (tx, rx) = channel::<DiscordPlaybackSnapshot>();
        thread::spawn(move || {
            Self::worker_loop(rx);
        });
        Self {
            tx,
            last_sent: DiscordPlaybackSnapshot::default(),
            last_push: std::time::Instant::now()
                .checked_sub(Duration::from_secs(10))
                .unwrap_or_else(std::time::Instant::now),
        }
    }

    pub fn update(&mut self, snapshot: DiscordPlaybackSnapshot) {
        let title_changed = snapshot.title != self.last_sent.title;
        let state_changed = snapshot.enabled != self.last_sent.enabled
            || snapshot.privacy_mode != self.last_sent.privacy_mode
            || snapshot.is_playing != self.last_sent.is_playing
            || snapshot.is_idle != self.last_sent.is_idle
            || snapshot.media_kind != self.last_sent.media_kind
            || (snapshot.duration - self.last_sent.duration).abs() > 1.0;
        let seek_jumped = (snapshot.time_pos - self.last_sent.time_pos).abs() > 3.5;

        if state_changed || title_changed || (snapshot.enabled && !snapshot.is_idle && seek_jumped && self.last_push.elapsed() >= Duration::from_secs(2)) {
            self.last_sent = snapshot.clone();
            self.last_push = std::time::Instant::now();
            let _ = self.tx.send(snapshot);
        }
    }

    fn worker_loop(rx: Receiver<DiscordPlaybackSnapshot>) {
        #[cfg(windows)]
        {
            use std::fs::{File, OpenOptions};
            use std::io::Write;

            let mut pipe: Option<File> = None;
            let mut latest: DiscordPlaybackSnapshot;

            while let Ok(first) = rx.recv() {
                latest = first;
                while let Ok(newer) = rx.try_recv() {
                    latest = newer;
                }

                if !latest.enabled {
                    if let Some(ref mut f) = pipe {
                        let clear_json = build_clear_activity_json();
                        let _ = write_discord_frame(f, 1, &clear_json);
                    }
                    pipe = None;
                    continue;
                }

                if pipe.is_none() {
                    for slot in 0..10 {
                        let pipe_path = format!(r"\\.\pipe\discord-ipc-{}", slot);
                        if let Ok(mut f) = OpenOptions::new().read(true).write(true).open(&pipe_path) {
                            let handshake = serde_json::json!({
                                "v": 1,
                                "client_id": Self::CLIENT_ID
                            })
                            .to_string();
                            if write_discord_frame(&mut f, 0, &handshake).is_ok() {
                                pipe = Some(f);
                                break;
                            }
                        }
                    }
                }

                if let Some(ref mut f) = pipe {
                    drain_discord_pipe_nonblocking(f);
                    let json = if latest.is_idle || latest.title.is_empty() {
                        build_idle_activity_json()
                    } else {
                        build_playback_activity_json(&latest)
                    };
                    if write_discord_frame(f, 1, &json).is_err() {
                        pipe = None;
                    } else {
                        let _ = f.flush();
                        drain_discord_pipe_nonblocking(f);
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            while let Ok(_snap) = rx.recv() {}
        }
    }
}

#[cfg(windows)]
fn drain_discord_pipe_nonblocking(file: &mut std::fs::File) {
    use std::io::Read;
    use std::os::windows::io::AsRawHandle;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn PeekNamedPipe(
            hNamedPipe: *mut std::ffi::c_void,
            lpBuffer: *mut std::ffi::c_void,
            nBufferSize: u32,
            lpBytesRead: *mut u32,
            lpTotalBytesAvail: *mut u32,
            lpBytesLeftThisMessage: *mut u32,
        ) -> i32;
    }

    let handle = file.as_raw_handle();
    let mut discard = [0u8; 4096];
    for _ in 0..8 {
        let mut avail: u32 = 0;
        let ok = unsafe {
            PeekNamedPipe(
                handle,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut avail,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 || avail == 0 {
            break;
        }
        let to_read = (avail as usize).min(discard.len());
        match file.read(&mut discard[..to_read]) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
    }
}

fn write_discord_frame<W: std::io::Write>(writer: &mut W, opcode: u32, payload: &str) -> std::io::Result<()> {
    let bytes = payload.as_bytes();
    let len = bytes.len() as u32;
    writer.write_all(&opcode.to_le_bytes())?;
    writer.write_all(&len.to_le_bytes())?;
    writer.write_all(bytes)?;
    Ok(())
}

fn build_clear_activity_json() -> String {
    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id() },
        "nonce": "vortex_clear"
    })
    .to_string()
}

fn build_idle_activity_json() -> String {
    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": {
                "details": "Idle",
                "state": "Ready to play media",
                "assets": {
                    "large_image": "vortex_logo",
                    "large_text": "VortexPlayer"
                }
            }
        },
        "nonce": "vortex_idle"
    })
    .to_string()
}

fn build_playback_activity_json(snap: &DiscordPlaybackSnapshot) -> String {
    let now_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let (details, state_text) = match snap.privacy_mode.as_str() {
        "Hidden" => (
            format!("Watching {}", snap.media_kind),
            if snap.is_playing { "Playing".to_string() } else { "Paused".to_string() },
        ),
        "TitleOnly" => (
            snap.title.clone(),
            if snap.is_playing { "Playing".to_string() } else { "Paused".to_string() },
        ),
        _ => {
            let status = if snap.is_playing { "▶ Playing" } else { "⏸ Paused" };
            (snap.title.clone(), format!("{} ({})", status, snap.media_kind))
        }
    };

    let mut activity = serde_json::json!({
        "details": details,
        "state": state_text,
        "assets": {
            "large_image": "vortex_logo",
            "large_text": "VortexPlayer"
        }
    });

    if snap.is_playing && snap.privacy_mode == "FullDetails" && snap.duration > snap.time_pos && snap.duration > 1.0 {
        let start = now_epoch - (snap.time_pos.round() as i64);
        let end = start + (snap.duration.round() as i64);
        activity["timestamps"] = serde_json::json!({
            "start": start,
            "end": end
        });
    }

    serde_json::json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": activity
        },
        "nonce": "vortex_play"
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_modes_control_activity_payload() {
        let mut snap = DiscordPlaybackSnapshot {
            enabled: true,
            privacy_mode: "FullDetails".to_string(),
            title: "Secret Movie.mkv".to_string(),
            is_playing: true,
            is_idle: false,
            time_pos: 120.0,
            duration: 600.0,
            media_kind: "Video".to_string(),
        };

        let full = build_playback_activity_json(&snap);
        assert!(full.contains("Secret Movie.mkv"));
        assert!(full.contains("timestamps"));

        snap.privacy_mode = "TitleOnly".to_string();
        let title_only = build_playback_activity_json(&snap);
        assert!(title_only.contains("Secret Movie.mkv"));
        assert!(!title_only.contains("timestamps"));

        snap.privacy_mode = "Hidden".to_string();
        let hidden = build_playback_activity_json(&snap);
        assert!(!hidden.contains("Secret Movie.mkv"));
        assert!(hidden.contains("Watching Video"));
    }
}
