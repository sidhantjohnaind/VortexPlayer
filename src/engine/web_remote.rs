#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use serde::{Deserialize, Serialize};

static BOUND_PORT: AtomicU16 = AtomicU16::new(0);

/// Returns the TCP port the Web Remote HTTP server actually bound, or `None` if unavailable.
pub fn current_bound_port() -> Option<u16> {
    match BOUND_PORT.load(Ordering::Relaxed) {
        0 => None,
        port => Some(port),
    }
}

/// Best-effort local LAN IPv4 address detection using an unconnected UDP socket bind/connect.
pub fn detect_local_ip() -> Option<String> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    let addr = sock.local_addr().ok()?;
    Some(addr.ip().to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebPlayerStatus {
    pub status: String,
    pub title: String,
    pub duration: f64,
    pub time_pos: f64,
    pub percent_pos: f64,
    pub is_paused: bool,
    pub volume: f64,
    pub is_muted: bool,
    pub speed: f64,
    pub audio_track: String,
    pub subtitle_track: String,
}

impl Default for WebPlayerStatus {
    fn default() -> Self {
        Self {
            status: "ok".to_string(),
            title: "VortexPlayer Ready".to_string(),
            duration: 0.0,
            time_pos: 0.0,
            percent_pos: 0.0,
            is_paused: true,
            volume: 100.0,
            is_muted: false,
            speed: 1.0,
            audio_track: "Default".to_string(),
            subtitle_track: "Off".to_string(),
        }
    }
}

static SHARED_STATUS: OnceLock<Arc<Mutex<WebPlayerStatus>>> = OnceLock::new();

pub fn get_shared_status() -> Arc<Mutex<WebPlayerStatus>> {
    SHARED_STATUS.get_or_init(|| Arc::new(Mutex::new(WebPlayerStatus::default()))).clone()
}

pub fn update_shared_status(status: WebPlayerStatus) {
    if let Ok(mut lock) = get_shared_status().lock() {
        *lock = status;
    }
}

static ACTIVE_CONNECTIONS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const MAX_CONCURRENT_CONNECTIONS: usize = 32;
const MAX_REQUEST_BYTES: usize = 16 * 1024;
static AUTH_TOKEN: OnceLock<String> = OnceLock::new();

pub fn current_auth_token() -> &'static str {
    AUTH_TOKEN
        .get_or_init(|| {
            let hi = rand::random::<u64>();
            let lo = rand::random::<u64>();
            format!("{:016x}{:016x}", hi, lo)
        })
        .as_str()
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

struct ConnGuard;

impl ConnGuard {
    fn try_acquire() -> Option<Self> {
        let mut cur = ACTIVE_CONNECTIONS.load(Ordering::Relaxed);
        loop {
            if cur >= MAX_CONCURRENT_CONNECTIONS {
                return None;
            }
            match ACTIVE_CONNECTIONS.compare_exchange_weak(
                cur,
                cur + 1,
                Ordering::SeqCst,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Some(Self),
                Err(next) => cur = next,
            }
        }
    }
}

impl Drop for ConnGuard {
    fn drop(&mut self) {
        ACTIVE_CONNECTIONS.fetch_sub(1, Ordering::SeqCst);
    }
}

pub struct WebRemoteServer {
    running: Arc<AtomicBool>,
}

impl Drop for WebRemoteServer {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

impl WebRemoteServer {
    pub fn start(
        port: u16,
        tx: Sender<crate::engine::IpcCommand>,
        repaint_ctx: Arc<Mutex<Option<eframe::egui::Context>>>,
    ) -> Self {
        let _ = current_auth_token();
        let running = Arc::new(AtomicBool::new(true));
        let thread_running = Arc::clone(&running);

        thread::spawn(move || {
            let candidate_ports = [port, 9876, 9877, 42121, 42122];
            let mut bound_listener = None;

            for &p in &candidate_ports {
                let addr = format!("0.0.0.0:{}", p);
                if let Ok(listener) = TcpListener::bind(&addr) {
                    let _ = listener.set_nonblocking(true);
                    BOUND_PORT.store(p, Ordering::Relaxed);
                    eprintln!("🌌 VortexPlayer Web Remote active at http://localhost:{}/?token={}", p, current_auth_token());
                    bound_listener = Some((listener, p));
                    break;
                }
            }

            if let Some((listener, _)) = bound_listener {
                while thread_running.load(Ordering::Relaxed) {
                    if let Ok((mut stream, _)) = listener.accept() {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
                        let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));

                        if let Some(guard) = ConnGuard::try_acquire() {
                            let tx_clone = tx.clone();
                            let ctx_clone = Arc::clone(&repaint_ctx);
                            thread::spawn(move || {
                                let _guard = guard;
                                Self::handle_connection(&mut stream, tx_clone, ctx_clone);
                            });
                        }
                    }
                    thread::sleep(std::time::Duration::from_millis(50));
                }
            } else {
                eprintln!("⚠️ VortexPlayer Web Remote failed to bind any candidate port: {:?}", candidate_ports);
            }
        });

        Self { running }
    }

    fn is_allowed_host(host: &str) -> bool {
        let host = host.trim();
        if host.is_empty() {
            return false;
        }
        let without_port = if host.starts_with('[') {
            match host.find(']') {
                Some(idx) => &host[..=idx],
                None => return false,
            }
        } else {
            host.split(':').next().unwrap_or("")
        };
        if without_port.eq_ignore_ascii_case("localhost")
            || without_port == "127.0.0.1"
            || without_port == "[::1]"
        {
            return true;
        }
        if let Ok(ip) = without_port.parse::<std::net::Ipv4Addr>() {
            let o = ip.octets();
            return o[0] == 10
                || o[0] == 127
                || (o[0] == 192 && o[1] == 168)
                || (o[0] == 172 && (16..=31).contains(&o[1]));
        }
        if let Some(inner) = without_port.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let ip_str = inner.split('%').next().unwrap_or(inner);
            if let Ok(ip) = ip_str.parse::<std::net::Ipv6Addr>() {
                let s = ip.segments();
                return ip.is_loopback()
                    || (s[0] & 0xffc0) == 0xfe80 // link-local fe80::/10
                    || (s[0] & 0xfe00) == 0xfc00; // unique local fc00::/7
            }
        }
        false
    }

    fn is_allowed_origin_value(val: &str) -> bool {
        let trimmed = val.trim();
        let rest = if let Some(r) = trimmed.strip_prefix("http://") {
            r
        } else if let Some(r) = trimmed.strip_prefix("https://") {
            r
        } else {
            return false;
        };
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        if authority.contains('@') {
            return false;
        }
        Self::is_allowed_host(authority)
    }

    fn is_allowed_origin(headers: &str) -> bool {
        for line in headers.lines().skip(1) {
            if let Some((name, val)) = line.split_once(':') {
                if name.trim().eq_ignore_ascii_case("origin")
                    || name.trim().eq_ignore_ascii_case("referer")
                {
                    let val = val.trim();
                    if val.is_empty() {
                        continue;
                    }
                    if !Self::is_allowed_origin_value(val) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn extract_header<'a>(headers: &'a str, target: &str) -> Option<&'a str> {
        for line in headers.lines().skip(1) {
            if let Some((name, val)) = line.split_once(':') {
                if name.trim().eq_ignore_ascii_case(target) {
                    return Some(val.trim());
                }
            }
        }
        None
    }

    fn extract_cookie_token(headers: &str) -> Option<&str> {
        let cookie_hdr = Self::extract_header(headers, "cookie")?;
        for pair in cookie_hdr.split(';') {
            if let Some((k, v)) = pair.trim().split_once('=') {
                if k.trim() == "vortex_token" {
                    return Some(v.trim());
                }
            }
        }
        None
    }

    fn extract_query_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
        for part in query.split('&') {
            if let Some((k, v)) = part.split_once('=') {
                if k == key {
                    return Some(v);
                }
            }
        }
        None
    }

    fn read_headers(stream: &mut TcpStream) -> Option<String> {
        let mut buf = Vec::with_capacity(2048);
        let mut chunk = [0u8; 1024];
        while buf.len() < MAX_REQUEST_BYTES {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let take = n.min(MAX_REQUEST_BYTES - buf.len());
                    buf.extend_from_slice(&chunk[..take]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        return Some(String::from_utf8_lossy(&buf).into_owned());
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => return None,
            }
        }
        None
    }

    fn handle_connection(
        stream: &mut TcpStream,
        tx: Sender<crate::engine::IpcCommand>,
        repaint_ctx: Arc<Mutex<Option<eframe::egui::Context>>>,
    ) {
        let Some(req) = Self::read_headers(stream) else {
            return;
        };

        let header_end = req.find("\r\n\r\n").unwrap_or(req.len());
        let headers = &req[..header_end];

        // Validate origin strictly to prevent CSRF attacks from external websites
        if !Self::is_allowed_origin(headers) {
            let forbidden = "HTTP/1.1 403 Forbidden\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\nForbidden: Cross-Origin Request Blocked\r\n";
            let _ = stream.write_all(forbidden.as_bytes());
            return;
        }

        let first_line = headers.lines().next().unwrap_or("");
        let mut parts = first_line.split_whitespace();
        let method = parts.next().unwrap_or("");
        let target = parts.next().unwrap_or("");
        let (path, query) = target.split_once('?').unwrap_or((target, ""));

        let expected_token = current_auth_token();
        let hdr_token = Self::extract_header(headers, "x-vortex-token");
        let query_token = Self::extract_query_param(query, "token");
        let cookie_token = Self::extract_cookie_token(headers);
        let has_valid_token = hdr_token.is_some_and(|t| constant_time_eq(t, expected_token))
            || query_token.is_some_and(|t| constant_time_eq(t, expected_token))
            || cookie_token.is_some_and(|t| constant_time_eq(t, expected_token));

        if path == "/api/status" {
            if method != "GET" {
                let resp = "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _ = stream.write_all(resp.as_bytes());
                return;
            }
            if !has_valid_token {
                let resp = "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: 24\r\nConnection: close\r\n\r\n{\"error\":\"unauthorized\"}";
                let _ = stream.write_all(resp.as_bytes());
                return;
            }
            let status_obj = if let Ok(lock) = get_shared_status().lock() {
                lock.clone()
            } else {
                WebPlayerStatus::default()
            };
            let status_json = serde_json::to_string(&status_obj).unwrap_or_else(|_| r#"{"status":"ok"}"#.to_string());
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=UTF-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                status_json.len(),
                status_json
            );
            let _ = stream.write_all(response.as_bytes());
            return;
        }

        if path == "/api/command" {
            if method != "POST" {
                let resp = "HTTP/1.1 405 Method Not Allowed\r\nContent-Type: application/json\r\nAllow: POST\r\nContent-Length: 28\r\nConnection: close\r\n\r\n{\"error\":\"use POST method\"}";
                let _ = stream.write_all(resp.as_bytes());
                return;
            }
            // Require explicit token header or query token to stop CSRF even with SameSite cookies
            let cmd_authorized = hdr_token.is_some_and(|t| constant_time_eq(t, expected_token))
                || query_token.is_some_and(|t| constant_time_eq(t, expected_token));
            if !cmd_authorized {
                let resp = "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: 24\r\nConnection: close\r\n\r\n{\"error\":\"unauthorized\"}";
                let _ = stream.write_all(resp.as_bytes());
                return;
            }
            if !query.is_empty() && Self::process_command_query(query, &tx) {
                if let Ok(guard) = repaint_ctx.lock() {
                    if let Some(ref c) = *guard {
                        c.request_repaint();
                    }
                }
            }
            let resp_json = r#"{"result":"ok"}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=UTF-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                resp_json.len(),
                resp_json
            );
            let _ = stream.write_all(response.as_bytes());
            return;
        }

        if !has_valid_token {
            let body = "<!doctype html><html><body style='background:#121318;color:#eee;font-family:sans-serif;padding:40px'><h2>VortexPlayer Web Remote</h2><p>Open the full URL with <code>?token=...</code> from VortexPlayer's Mobile Web Remote dialog.</p></body></html>";
            let response = format!(
                "HTTP/1.1 401 Unauthorized\r\nContent-Type: text/html; charset=UTF-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(response.as_bytes());
            return;
        }

        let html = include_str!("web_remote_ui.html").replace("__VORTEX_TOKEN__", expected_token);
        let set_cookie = if query_token.is_some_and(|t| constant_time_eq(t, expected_token)) {
            format!("Set-Cookie: vortex_token={}; Path=/; HttpOnly; SameSite=Strict\r\n", expected_token)
        } else {
            String::new()
        };
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=UTF-8\r\nCache-Control: no-store\r\nX-Frame-Options: DENY\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
            set_cookie,
            html.len(),
            html
        );
        let _ = stream.write_all(response.as_bytes());
    }

    fn process_command_query(query: &str, tx: &Sender<crate::engine::IpcCommand>) -> bool {
        let mut action = "";
        let mut val_str = "";

        for part in query.split('&') {
            if let Some((k, v)) = part.split_once('=') {
                match k {
                    "action" => action = v,
                    "val" | "pos" | "speed" | "volume" | "pct" => val_str = v,
                    _ => {}
                }
            }
        }

        let send = |cmd| tx.send(cmd).is_ok();
        match action {
            "play" => send(crate::engine::IpcCommand::Play),
            "pause" => send(crate::engine::IpcCommand::Pause),
            "play_pause" | "toggle" => send(crate::engine::IpcCommand::TogglePause),
            "stop" => send(crate::engine::IpcCommand::Stop),
            "seek_fwd" => send(crate::engine::IpcCommand::SeekRelative(10.0)),
            "seek_back" => send(crate::engine::IpcCommand::SeekRelative(-10.0)),
            "seek_fwd_30" => send(crate::engine::IpcCommand::SeekRelative(30.0)),
            "seek_back_30" => send(crate::engine::IpcCommand::SeekRelative(-30.0)),
            "seek" | "seek_abs" => {
                if let Ok(pos) = val_str.parse::<f64>() {
                    if pos.is_finite() {
                        return send(crate::engine::IpcCommand::SeekAbsolute(pos.max(0.0)));
                    }
                }
                false
            }
            "seek_pct" => {
                if let Ok(pct) = val_str.parse::<f64>() {
                    if pct.is_finite() {
                        return send(crate::engine::IpcCommand::SeekPercent(pct.clamp(0.0, 100.0)));
                    }
                }
                false
            }
            "volume" => {
                if let Ok(vol) = val_str.parse::<f64>() {
                    if vol.is_finite() {
                        return send(crate::engine::IpcCommand::SetVolume(vol.clamp(0.0, 200.0)));
                    }
                }
                false
            }
            "mute" | "toggle_mute" => send(crate::engine::IpcCommand::ToggleMute),
            "speed" => {
                if let Ok(spd) = val_str.parse::<f64>() {
                    if spd.is_finite() {
                        return send(crate::engine::IpcCommand::SetSpeed(spd.clamp(0.1, 10.0)));
                    }
                }
                false
            }
            "prev" => send(crate::engine::IpcCommand::PrevTrack),
            "next" => send(crate::engine::IpcCommand::NextTrack),
            "cycle_audio" => send(crate::engine::IpcCommand::CycleAudio),
            "cycle_sub" => send(crate::engine::IpcCommand::CycleSubtitle),
            "fullscreen" | "toggle_fullscreen" => send(crate::engine::IpcCommand::ToggleFullscreen),
            "screenshot" => send(crate::engine::IpcCommand::TakeScreenshot),
            "mark_intro_start" => send(crate::engine::IpcCommand::MarkIntroStart),
            "mark_intro_end" => send(crate::engine::IpcCommand::MarkIntroEnd),
            "submit_introdb" => send(crate::engine::IpcCommand::SubmitIntroDb),
            "skip_intro" => send(crate::engine::IpcCommand::SkipActiveSegment),
            _ => false,
        }
    }
}
