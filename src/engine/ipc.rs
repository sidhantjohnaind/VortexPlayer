#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: Option<String>,
    pub id: Option<u64>,
    pub method: String,
    pub params: Option<serde_json::Value>,
    #[serde(default)]
    pub token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum IpcCommand {
    Play,
    Pause,
    TogglePause,
    Stop,
    SeekRelative(f64),
    SeekAbsolute(f64),
    SeekPercent(f64),
    SetVolume(f64),
    ToggleMute,
    SetSpeed(f64),
    OpenFile(String),
    EnqueueFile(String),
    FocusWindow,
    OpenUrl(String),
    NextTrack,
    PrevTrack,
    CycleAudio,
    CycleSubtitle,
    ToggleFullscreen,
    TakeScreenshot,
    StartRecording(String),
    StopRecording,
    MarkIntroStart,
    MarkIntroEnd,
    SubmitIntroDb,
    SkipActiveSegment,
}

pub struct IpcServer {
    pub receiver: Receiver<IpcCommand>,
    running: Arc<AtomicBool>,
    repaint_ctx: Arc<std::sync::Mutex<Option<eframe::egui::Context>>>,
    auth_token: Option<String>,
    _web_remote: Option<crate::engine::web_remote::WebRemoteServer>,
}

fn ipc_token_path() -> std::path::PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("VortexPlayer")
        .join("ipc.token")
}

fn generate_and_persist_ipc_token() -> String {
    let token = format!("{:016x}{:016x}", rand::random::<u64>(), rand::random::<u64>());
    let path = ipc_token_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
        {
            let _ = f.write_all(token.as_bytes());
        }
    }
    #[cfg(not(unix))]
    {
        let _ = std::fs::write(&path, &token);
    }
    token
}

fn load_ipc_token() -> Option<String> {
    let s = std::fs::read_to_string(ipc_token_path()).ok()?;
    let trimmed = s.trim();
    if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
}

fn constant_time_eq_ipc(a: &str, b: &str) -> bool {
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

impl Drop for IpcServer {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        #[cfg(windows)]
        if self.auth_token.is_some() {
            // Best-effort dummy connect to unblock ConnectNamedPipe promptly on exit.
            let _ = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(r"\\.\pipe\vertexplayer-ipc");
        }
    }
}

impl IpcServer {
    pub const IPC_TCP_ADDR: &'static str = "127.0.0.1:42120";
    const MAX_IPC_BYTES: usize = 64 * 1024;

    pub fn start() -> Self {
        Self::start_with_ipc(true)
    }

    pub fn start_with_ipc(enable_single_instance_listener: bool) -> Self {
        let (tx, rx) = channel::<IpcCommand>();
        let running = Arc::new(AtomicBool::new(true));
        let repaint_ctx = Arc::new(std::sync::Mutex::new(None));

        let (auth_token, web_remote) = if enable_single_instance_listener {
            let token = generate_and_persist_ipc_token();
            #[cfg(windows)]
            {
                let tx_pipe = tx.clone();
                let running_pipe = Arc::clone(&running);
                let ctx_pipe = Arc::clone(&repaint_ctx);
                let tok_pipe = token.clone();
                thread::spawn(move || {
                    Self::listen_named_pipe(tx_pipe, running_pipe, ctx_pipe, tok_pipe);
                });
            }

            let tx_tcp = tx.clone();
            let running_tcp = Arc::clone(&running);
            let ctx_tcp = Arc::clone(&repaint_ctx);
            let tok_tcp = token.clone();
            thread::spawn(move || {
                Self::listen_tcp(tx_tcp, running_tcp, ctx_tcp, tok_tcp);
            });

            let wr = crate::engine::web_remote::WebRemoteServer::start(9876, tx, Arc::clone(&repaint_ctx));
            (Some(token), Some(wr))
        } else {
            (None, None)
        };

        Self {
            receiver: rx,
            running,
            repaint_ctx,
            auth_token,
            _web_remote: web_remote,
        }
    }

    pub fn set_repaint_ctx(&self, ctx: eframe::egui::Context) {
        if let Ok(mut guard) = self.repaint_ctx.lock() {
            *guard = Some(ctx);
        }
    }

    pub fn is_primary_instance_active() -> bool {
        let addr: std::net::SocketAddr = match Self::IPC_TCP_ADDR.parse() {
            Ok(a) => a,
            Err(_) => return false,
        };
        std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(180)).is_ok()
    }

    /// Forward CLI/Explorer files and a focus request to an already running instance.
    /// Returns `true` if a running instance accepted the request.
    pub fn try_forward_files_to_running(files: &[String], enqueue: bool) -> bool {
        use std::io::{Read, Write};
        use std::net::{SocketAddr, TcpStream};

        let addr: SocketAddr = match Self::IPC_TCP_ADDR.parse() {
            Ok(a) => a,
            Err(_) => return false,
        };

        let token = load_ipc_token().unwrap_or_default();
        let send_rpc = |method: &str, path: Option<&str>| -> bool {
            let Ok(mut stream) = TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(220)) else {
                return false;
            };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(500)));
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(500)));
            let payload = match path {
                Some(p) => serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": method,
                    "token": token,
                    "params": { "path": p }
                }),
                None => serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": method,
                    "token": token,
                }),
            };
            let body = payload.to_string();
            if stream.write_all(body.as_bytes()).is_err() {
                return false;
            }
            let _ = stream.shutdown(std::net::Shutdown::Write);
            let mut ack = [0u8; 256];
            matches!(stream.read(&mut ack), Ok(n) if n > 0)
        };

        if !send_rpc("focus_window", None) {
            return false;
        }

        for (idx, file_path) in files.iter().enumerate() {
            let method = if !enqueue && idx == 0 {
                "open_file"
            } else {
                "enqueue_file"
            };
            let _ = send_rpc(method, Some(file_path));
        }

        true
    }

    pub fn poll_command(&self) -> Option<IpcCommand> {
        self.receiver.try_recv().ok()
    }

    pub fn handle_json_rpc(raw: &str, tx: &Sender<IpcCommand>) -> String {
        Self::handle_json_rpc_internal(raw, tx, None)
    }

    pub fn handle_json_rpc_authed(raw: &str, tx: &Sender<IpcCommand>, expected_token: &str) -> String {
        Self::handle_json_rpc_internal(raw, tx, Some(expected_token))
    }

    fn handle_json_rpc_internal(
        raw: &str,
        tx: &Sender<IpcCommand>,
        expected_token: Option<&str>,
    ) -> String {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return String::new();
        }

        if let Ok(req) = serde_json::from_str::<JsonRpcRequest>(trimmed) {
            if let Some(expected) = expected_token {
                let provided = req.token.as_deref().unwrap_or("");
                if !constant_time_eq_ipc(provided, expected) {
                    let resp = JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id: req.id,
                        result: None,
                        error: Some("Unauthorized: missing or invalid IPC token".to_string()),
                    };
                    return serde_json::to_string(&resp).unwrap_or_default();
                }
            }
            let method = req.method.as_str();
            let cmd = match method {
                "play" => Some(IpcCommand::Play),
                "pause" => Some(IpcCommand::Pause),
                "toggle_pause" | "play_pause" => Some(IpcCommand::TogglePause),
                "stop" => Some(IpcCommand::Stop),
                "seek_relative" => {
                    let offset = req.params.as_ref().and_then(|p| {
                        p.get("offset")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).filter(|v| v.is_finite()).unwrap_or(5.0);
                    Some(IpcCommand::SeekRelative(offset))
                }
                "seek" | "seek_absolute" => {
                    let pos = req.params.as_ref().and_then(|p| {
                        p.get("position")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).filter(|v| v.is_finite()).unwrap_or(0.0).max(0.0);
                    Some(IpcCommand::SeekAbsolute(pos))
                }
                "seek_percent" | "seek_pct" => {
                    let pct = req.params.as_ref().and_then(|p| {
                        p.get("percent")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).filter(|v| v.is_finite()).unwrap_or(0.0).clamp(0.0, 100.0);
                    Some(IpcCommand::SeekPercent(pct))
                }
                "set_volume" => {
                    let vol = req.params.as_ref().and_then(|p| {
                        p.get("volume")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).filter(|v| v.is_finite()).unwrap_or(100.0).clamp(0.0, 200.0);
                    Some(IpcCommand::SetVolume(vol))
                }
                "toggle_mute" | "mute" => Some(IpcCommand::ToggleMute),
                "toggle_fullscreen" | "fullscreen" => Some(IpcCommand::ToggleFullscreen),
                "set_speed" => {
                    let speed = req.params.as_ref().and_then(|p| {
                        p.get("speed")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).filter(|v| v.is_finite()).unwrap_or(1.0).clamp(0.1, 10.0);
                    Some(IpcCommand::SetSpeed(speed))
                }
                "load_file" | "open_file" => {
                    req.params.as_ref().and_then(|p| {
                        p.get("path")
                            .and_then(|v| v.as_str())
                            .or_else(|| p.get(0).and_then(|v| v.as_str()))
                    }).map(|s| IpcCommand::OpenFile(s.to_string()))
                }
                "enqueue_file" | "add_file" => {
                    req.params.as_ref().and_then(|p| {
                        p.get("path")
                            .and_then(|v| v.as_str())
                            .or_else(|| p.get(0).and_then(|v| v.as_str()))
                    }).map(|s| IpcCommand::EnqueueFile(s.to_string()))
                }
                "focus_window" | "raise" => Some(IpcCommand::FocusWindow),
                "load_url" | "open_url" => {
                    req.params.as_ref().and_then(|p| {
                        p.get("url")
                            .and_then(|v| v.as_str())
                            .or_else(|| p.get(0).and_then(|v| v.as_str()))
                    }).filter(|s| {
                        let lower = s.trim().to_ascii_lowercase();
                        !s.chars().any(|c| c.is_control())
                            && ["http://", "https://", "rtsp://", "rtsps://", "rtmp://", "rtmps://", "mms://", "mmsh://", "udp://"]
                                .iter()
                                .any(|sch| lower.starts_with(sch))
                    }).map(|s| IpcCommand::OpenUrl(s.trim().to_string()))
                }
                "next" | "next_track" => Some(IpcCommand::NextTrack),
                "prev" | "prev_track" | "previous" => Some(IpcCommand::PrevTrack),
                "cycle_audio" => Some(IpcCommand::CycleAudio),
                "cycle_subtitle" | "cycle_sub" => Some(IpcCommand::CycleSubtitle),
                "take_screenshot" | "screenshot" => Some(IpcCommand::TakeScreenshot),
                "start_recording" => {
                    req.params.as_ref().and_then(|p| {
                        p.get("path")
                            .and_then(|v| v.as_str())
                            .or_else(|| p.get(0).and_then(|v| v.as_str()))
                    }).filter(|s| {
                        let p = std::path::Path::new(s);
                        !s.is_empty()
                            && !s.chars().any(|c| c.is_control())
                            && p.is_absolute()
                            && p.parent().is_some_and(|dir| dir.is_dir())
                    }).map(|s| IpcCommand::StartRecording(s.to_string()))
                }
                "stop_recording" => Some(IpcCommand::StopRecording),
                "mark_intro_start" => Some(IpcCommand::MarkIntroStart),
                "mark_intro_end" => Some(IpcCommand::MarkIntroEnd),
                "submit_intro_db" => Some(IpcCommand::SubmitIntroDb),
                "skip_active_segment" | "skip_intro" => Some(IpcCommand::SkipActiveSegment),
                _ => None,
            };

            if let Some(c) = cmd {
                let _ = tx.send(c);
                let resp = JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: req.id,
                    result: Some(serde_json::json!({
                        "status": "ok",
                        "method": req.method
                    })),
                    error: None,
                };
                serde_json::to_string(&resp).unwrap_or_default()
            } else {
                let resp = JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: req.id,
                    result: None,
                    error: Some(format!("Method not supported: {}", req.method)),
                };
                serde_json::to_string(&resp).unwrap_or_default()
            }
        } else {
            let resp = JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: None,
                result: None,
                error: Some("Invalid JSON-RPC 2.0 payload".to_string()),
            };
            serde_json::to_string(&resp).unwrap_or_default()
        }
    }

    #[cfg(windows)]
    fn listen_named_pipe(
        tx: Sender<IpcCommand>,
        running: Arc<AtomicBool>,
        repaint_ctx: Arc<std::sync::Mutex<Option<eframe::egui::Context>>>,
        expected_token: String,
    ) {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        const PIPE_ACCESS_DUPLEX: u32 = 0x00000003;
        const PIPE_TYPE_MESSAGE: u32 = 0x00000004;
        const PIPE_READMODE_MESSAGE: u32 = 0x00000002;
        const PIPE_WAIT: u32 = 0x00000000;
        const PIPE_UNLIMITED_INSTANCES: u32 = 255;
        const INVALID_HANDLE_VALUE: isize = -1;
        const ERROR_PIPE_CONNECTED: u32 = 535;
        const ERROR_MORE_DATA: u32 = 234;

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn CreateNamedPipeW(
                lpName: *const u16,
                dwOpenMode: u32,
                dwPipeMode: u32,
                nMaxInstances: u32,
                nOutBufferSize: u32,
                nInBufferSize: u32,
                nDefaultTimeOut: u32,
                lpSecurityAttributes: *const std::ffi::c_void,
            ) -> isize;

            fn ConnectNamedPipe(
                hNamedPipe: isize,
                lpOverlapped: *mut std::ffi::c_void,
            ) -> i32;

            fn DisconnectNamedPipe(
                hNamedPipe: isize,
            ) -> i32;

            fn FlushFileBuffers(hFile: isize) -> i32;

            fn ReadFile(
                hFile: isize,
                lpBuffer: *mut std::ffi::c_void,
                nNumberOfBytesToRead: u32,
                lpNumberOfBytesRead: *mut u32,
                lpOverlapped: *mut std::ffi::c_void,
            ) -> i32;

            fn WriteFile(
                hFile: isize,
                lpBuffer: *const std::ffi::c_void,
                nNumberOfBytesToWrite: u32,
                lpNumberOfBytesWritten: *mut u32,
                lpOverlapped: *mut std::ffi::c_void,
            ) -> i32;

            fn CloseHandle(hObject: isize) -> i32;
            fn GetLastError() -> u32;
        }

        let pipe_name: Vec<u16> = OsStr::new(r"\\.\pipe\vertexplayer-ipc")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        while running.load(Ordering::Relaxed) {
            unsafe {
                let handle = CreateNamedPipeW(
                    pipe_name.as_ptr(),
                    PIPE_ACCESS_DUPLEX,
                    PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT,
                    PIPE_UNLIMITED_INSTANCES,
                    4096,
                    4096,
                    50,
                    std::ptr::null(),
                );

                if handle == INVALID_HANDLE_VALUE {
                    thread::sleep(std::time::Duration::from_millis(500));
                    continue;
                }

                let connected = ConnectNamedPipe(handle, std::ptr::null_mut());
                if running.load(Ordering::Relaxed)
                    && (connected != 0 || GetLastError() == ERROR_PIPE_CONNECTED)
                {
                    let mut req_buf = Vec::with_capacity(4096);
                    let mut chunk = [0u8; 4096];
                    loop {
                        let mut bytes_read = 0u32;
                        let success = ReadFile(
                            handle,
                            chunk.as_mut_ptr() as *mut _,
                            chunk.len() as u32,
                            &mut bytes_read,
                            std::ptr::null_mut(),
                        );
                        if bytes_read > 0 {
                            let take = (bytes_read as usize).min(Self::MAX_IPC_BYTES.saturating_sub(req_buf.len()));
                            req_buf.extend_from_slice(&chunk[..take]);
                        }
                        if success != 0 || GetLastError() != ERROR_MORE_DATA || req_buf.len() >= Self::MAX_IPC_BYTES {
                            break;
                        }
                    }

                    if !req_buf.is_empty() {
                        if let Ok(text) = std::str::from_utf8(&req_buf) {
                            let response_json = Self::handle_json_rpc_authed(text, &tx, &expected_token);
                            if let Ok(guard) = repaint_ctx.lock() {
                                if let Some(ref c) = *guard {
                                    c.request_repaint();
                                }
                            }
                            if !response_json.is_empty() {
                                let mut bytes_written = 0u32;
                                WriteFile(
                                    handle,
                                    response_json.as_ptr() as *const _,
                                    response_json.len() as u32,
                                    &mut bytes_written,
                                    std::ptr::null_mut(),
                                );
                                FlushFileBuffers(handle);
                            }
                        }
                    }
                    DisconnectNamedPipe(handle);
                }
                CloseHandle(handle);
            }
        }
    }

    fn listen_tcp(
        tx: Sender<IpcCommand>,
        running: Arc<AtomicBool>,
        repaint_ctx: Arc<std::sync::Mutex<Option<eframe::egui::Context>>>,
        expected_token: String,
    ) {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        if let Ok(listener) = TcpListener::bind(Self::IPC_TCP_ADDR) {
            let _ = listener.set_nonblocking(true);
            while running.load(Ordering::Relaxed) {
                if let Ok((mut stream, _)) = listener.accept() {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(1)));
                    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(1)));
                    let mut req_buf = Vec::with_capacity(4096);
                    let mut chunk = [0u8; 4096];
                    while req_buf.len() < Self::MAX_IPC_BYTES {
                        match stream.read(&mut chunk) {
                            Ok(0) => break,
                            Ok(n) => {
                                let take = n.min(Self::MAX_IPC_BYTES - req_buf.len());
                                req_buf.extend_from_slice(&chunk[..take]);
                            }
                            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                            Err(_) => break,
                        }
                    }
                    if !req_buf.is_empty() {
                        if let Ok(text) = std::str::from_utf8(&req_buf) {
                            let resp = Self::handle_json_rpc_authed(text, &tx, &expected_token);
                            if let Ok(guard) = repaint_ctx.lock() {
                                if let Some(ref c) = *guard {
                                    c.request_repaint();
                                }
                            }
                            let _ = stream.write_all(resp.as_bytes());
                        }
                    }
                }
                thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_rpc_dispatches_enqueue_and_focus() {
        let (tx, rx) = channel();
        let r1 = IpcServer::handle_json_rpc(r#"{"jsonrpc":"2.0","id":1,"method":"focus_window"}"#, &tx);
        assert!(r1.contains("focus_window"));
        let r2 = IpcServer::handle_json_rpc(r#"{"jsonrpc":"2.0","id":2,"method":"enqueue_file","params":{"path":"C:\\a.mkv"}}"#, &tx);
        assert!(r2.contains("enqueue_file"));

        assert!(matches!(rx.recv().unwrap(), IpcCommand::FocusWindow));
        match rx.recv().unwrap() {
            IpcCommand::EnqueueFile(p) => assert_eq!(p, "C:\\a.mkv"),
            other => panic!("unexpected cmd: {:?}", other),
        }
    }
}
