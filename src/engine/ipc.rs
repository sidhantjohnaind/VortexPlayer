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
}

impl IpcServer {
    pub const IPC_TCP_ADDR: &'static str = "127.0.0.1:42120";

    pub fn start() -> Self {
        Self::start_with_ipc(true)
    }

    pub fn start_with_ipc(enable_single_instance_listener: bool) -> Self {
        let (tx, rx) = channel::<IpcCommand>();
        let running = Arc::new(AtomicBool::new(true));
        let repaint_ctx = Arc::new(std::sync::Mutex::new(None));

        if enable_single_instance_listener {
            #[cfg(windows)]
            {
                let tx_pipe = tx.clone();
                let running_pipe = Arc::clone(&running);
                let ctx_pipe = Arc::clone(&repaint_ctx);
                thread::spawn(move || {
                    Self::listen_named_pipe(tx_pipe, running_pipe, ctx_pipe);
                });
            }

            let tx_tcp = tx.clone();
            let running_tcp = Arc::clone(&running);
            let ctx_tcp = Arc::clone(&repaint_ctx);
            thread::spawn(move || {
                Self::listen_tcp(tx_tcp, running_tcp, ctx_tcp);
            });
        }

        let tx_web = tx;
        crate::engine::web_remote::WebRemoteServer::start(9876, tx_web);

        Self {
            receiver: rx,
            running,
            repaint_ctx,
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
                    "params": { "path": p }
                }),
                None => serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": method,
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
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return String::new();
        }

        if let Ok(req) = serde_json::from_str::<JsonRpcRequest>(trimmed) {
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
                    }).unwrap_or(5.0);
                    Some(IpcCommand::SeekRelative(offset))
                }
                "seek" | "seek_absolute" => {
                    let pos = req.params.as_ref().and_then(|p| {
                        p.get("position")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).unwrap_or(0.0);
                    Some(IpcCommand::SeekAbsolute(pos))
                }
                "seek_percent" | "seek_pct" => {
                    let pct = req.params.as_ref().and_then(|p| {
                        p.get("percent")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).unwrap_or(0.0);
                    Some(IpcCommand::SeekPercent(pct))
                }
                "set_volume" => {
                    let vol = req.params.as_ref().and_then(|p| {
                        p.get("volume")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).unwrap_or(100.0);
                    Some(IpcCommand::SetVolume(vol))
                }
                "toggle_mute" | "mute" => Some(IpcCommand::ToggleMute),
                "toggle_fullscreen" | "fullscreen" => Some(IpcCommand::ToggleFullscreen),
                "set_speed" => {
                    let speed = req.params.as_ref().and_then(|p| {
                        p.get("speed")
                            .and_then(|v| v.as_f64())
                            .or_else(|| p.get(0).and_then(|v| v.as_f64()))
                    }).unwrap_or(1.0);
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
                    }).map(|s| IpcCommand::OpenUrl(s.to_string()))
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
                    }).map(|s| IpcCommand::StartRecording(s.to_string()))
                }
                "stop_recording" => Some(IpcCommand::StopRecording),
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
                if connected != 0 || GetLastError() == ERROR_PIPE_CONNECTED {
                    let mut buffer = [0u8; 4096];
                    let mut bytes_read = 0u32;
                    let success = ReadFile(
                        handle,
                        buffer.as_mut_ptr() as *mut _,
                        buffer.len() as u32,
                        &mut bytes_read,
                        std::ptr::null_mut(),
                    );

                    if success != 0 && bytes_read > 0 {
                        if let Ok(text) = std::str::from_utf8(&buffer[..bytes_read as usize]) {
                            let response_json = Self::handle_json_rpc(text, &tx);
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
    ) {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        if let Ok(listener) = TcpListener::bind(Self::IPC_TCP_ADDR) {
            let _ = listener.set_nonblocking(true);
            while running.load(Ordering::Relaxed) {
                if let Ok((mut stream, _)) = listener.accept() {
                    let mut buf = [0u8; 4096];
                    if let Ok(n) = stream.read(&mut buf) {
                        if n > 0 {
                            if let Ok(text) = std::str::from_utf8(&buf[..n]) {
                                let resp = Self::handle_json_rpc(text, &tx);
                                if let Ok(guard) = repaint_ctx.lock() {
                                    if let Some(ref c) = *guard {
                                        c.request_repaint();
                                    }
                                }
                                let _ = stream.write_all(resp.as_bytes());
                            }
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
