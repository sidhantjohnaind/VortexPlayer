#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod bookmark;
mod capture;
mod config;
mod engine;
pub mod jasp;
pub mod library;
pub mod network;
pub mod platform;
mod playlist;
mod subtitles;
mod ui;

use app::VortexApp;
use config::AppConfig;
use eframe::egui::{IconData, ViewportBuilder};
use std::env;
use std::path::PathBuf;

// Instruct NVIDIA and AMD drivers to use the high-performance dedicated GPU for hardware video decoding & OpenGL rendering
#[cfg(windows)]
#[unsafe(no_mangle)]
pub static mut NvOptimusEnablement: u32 = 0x00000001;

#[cfg(windows)]
#[unsafe(no_mangle)]
pub static mut AmdPowerXpressRequestHighPerformance: i32 = 1;

// RISC-V 64 Linux glibc CRT compatibility stubs for cross-compilation
#[cfg(all(target_os = "linux", target_arch = "riscv64"))]
#[unsafe(no_mangle)]
pub extern "C" fn _init() {}

#[cfg(all(target_os = "linux", target_arch = "riscv64"))]
#[unsafe(no_mangle)]
pub extern "C" fn _fini() {}

fn main() {
    log_step("1. main entered");

    // Set panic hook to log any unhandled crashes to disk & display an error dialog box
    std::panic::set_hook(Box::new(|info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let panic_msg = format!("VortexPlayer encountered a fatal error:\n\n{}\n\nLocation: {:?}\n\nBacktrace:\n{:?}", info, info.location(), bt);
        log_step(&format!("PANIC HOOK FIRED: {}", panic_msg));
        let panic_dir = dirs::data_local_dir()
            .unwrap_or_else(|| std::env::temp_dir())
            .join("VortexPlayer");
        let _ = std::fs::create_dir_all(&panic_dir);
        let panic_file = panic_dir.join("vortex_panic.log");
        let _ = std::fs::write(&panic_file, &panic_msg);
        eprintln!("{}", panic_msg);
        #[cfg(windows)]
        show_error_box("VortexPlayer - Fatal Error", &panic_msg);
    }));
    log_step("2. panic hook set");

    // Suppress Windows NVIDIA GeForce Experience / ShadowPlay gaming overlay hooks
    #[cfg(windows)]
    unsafe {
        std::env::set_var("NV_DISABLE_GAMING_OVERLAY", "1");
        std::env::set_var("SHADOWPLAY_DISABLE", "1");
        std::env::set_var("GFE_OVERLAY_DISABLE", "1");
        std::env::set_var("NVIDIA_OVERLAY_DISABLE", "1");
        std::env::set_var("NV_GEFORCE_SHARE_DISABLE", "1");
        std::env::set_var("GFE_IN_GAME_OVERLAY_DISABLE", "1");
        std::env::set_var("SHADOWPLAY_RECORDING_DISABLE", "1");
        std::env::set_var("NvCameraEnable", "0");
        std::env::set_var("__GL_THREADED_OPTIMIZATIONS", "1");
    }

    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
        let app_id: Vec<u16> = "VortexPlayer.AudioVideoPlayer.1\0".encode_utf16().collect();
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
    }

    let args: Vec<String> = env::args().collect();
    log_step(&format!("2a. args = {:?}", args));

    let mut force_new_instance = false;
    let mut force_enqueue = false;
    let mut positional_args: Vec<String> = Vec::new();

    let mut after_double_dash = false;
    for arg in args.iter().skip(1) {
        if after_double_dash {
            positional_args.push(arg.clone());
            continue;
        }
        match arg.as_str() {
            "--" => after_double_dash = true,
            "-v" | "--version" => {
                println!("VortexPlayer - egui v{} (Rust Edition)", env!("CARGO_PKG_VERSION"));
                return;
            }
            "-h" | "--help" => {
                println!("VortexPlayer - High Quality Modern Rust Media Player");
                println!("Usage:");
                println!("  vortexplayer [options] [file_or_url...]");
                println!("Options:");
                println!("  --new-instance   Always open a separate player window");
                println!("  --enqueue        Append opened files to the running instance playlist");
                println!("  -v, --version    Show version info");
                println!("  -h, --help       Show help information");
                return;
            }
            "--new-instance" => force_new_instance = true,
            "--enqueue" => force_enqueue = true,
            _ if !arg.starts_with('-') => positional_args.push(arg.clone()),
            _ => {}
        }
    }

    log_step("3. loading config");
    let config = AppConfig::load();
    log_step("3a. config loaded");

    if config.single_instance && !force_new_instance {
        let forwarded: Vec<String> = positional_args
            .iter()
            .map(|raw| {
                let p = PathBuf::from(raw);
                if p.exists() {
                    std::fs::canonicalize(&p)
                        .map(|c| c.to_string_lossy().to_string())
                        .unwrap_or_else(|_| raw.clone())
                } else {
                    raw.clone()
                }
            })
            .collect();
        if crate::engine::IpcServer::try_forward_files_to_running(
            &forwarded,
            force_enqueue || config.single_instance_enqueue,
        ) {
            log_step("3a-ipc. Forwarded launch arguments to running instance; exiting.");
            return;
        }
    }

    let is_primary_instance = !force_new_instance && !crate::engine::IpcServer::is_primary_instance_active();

    // Copy libmpv-2.dll from exe-relative mpv-dev/ next to exe on Windows if needed
    // (avoid copying from arbitrary CWD to prevent DLL hijacking).
    #[cfg(windows)]
    if let Ok(exe_path) = env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let target_dll = exe_dir.join("libmpv-2.dll");
            if !target_dll.exists() {
                let candidate = exe_dir.join("mpv-dev").join("libmpv-2.dll");
                if candidate.is_file() {
                    let _ = std::fs::copy(&candidate, &target_dll);
                }
            }
        }
    }

    #[cfg(windows)]
    let (init_pos, init_size) = {
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let mut pt = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut pt) };
        let hmon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY) };
        if !hmon.is_null() && unsafe { GetMonitorInfoW(hmon, &mut mi) } != 0 {
            let mon_w = (mi.rcMonitor.right - mi.rcMonitor.left).max(1) as f32;
            let mon_h = (mi.rcMonitor.bottom - mi.rcMonitor.top).max(1) as f32;
            let mon_ar = mon_w / mon_h;
            let work_w = (mi.rcWork.right - mi.rcWork.left).max(400) as f32;
            let work_h = (mi.rcWork.bottom - mi.rcWork.top).max(300) as f32;

            let (target_scale, use_saved) = if config.remember_window_size
                && config.window_width > 100.0
                && config.window_height > 100.0
            {
                (1.0, true)
            } else {
                (0.75, false)
            };

            let (win_w, win_h) = if use_saved {
                let w = config.window_width.clamp(400.0, work_w);
                let h = config.window_height.clamp(300.0, work_h);
                (w, h)
            } else {
                let mut w = (work_w * target_scale).round();
                let mut h = (w / mon_ar).round();
                if h > work_h * target_scale {
                    h = (work_h * target_scale).round();
                    w = (h * mon_ar).round();
                }
                (w, h)
            };
            let left = mi.rcWork.left as f32 + ((work_w - win_w) / 2.0).round();
            let top = mi.rcWork.top as f32 + ((work_h - win_h) / 2.0).round();
            ([left, top], [win_w, win_h])
        } else {
            ([100.0, 80.0], [1280.0, 720.0])
        }
    };
    #[cfg(not(windows))]
    let (init_pos, init_size) = (
        [100.0, 80.0],
        [
            if config.window_width.is_finite() { config.window_width.clamp(640.0, 3840.0) } else { 1280.0 },
            if config.window_height.is_finite() { config.window_height.clamp(400.0, 2160.0) } else { 720.0 },
        ],
    );

    #[cfg(windows)]
    let app_id = "VortexPlayer.AudioVideoPlayer.1";
    #[cfg(not(windows))]
    let app_id = {
        crate::platform::ensure_desktop_icon();
        "vortex-player"
    };

    // On Windows, keep the frameless window hidden until VortexApp::ui has painted
    // its complete frame (titlebar + canvas + control bar), avoiding a bare flash.
    #[cfg(windows)]
    let start_visible = false;
    #[cfg(not(windows))]
    let start_visible = true;

    let mut viewport = ViewportBuilder::default()
        .with_title("VortexPlayer - egui")
        .with_app_id(app_id)
        .with_inner_size(init_size)
        .with_min_inner_size([380.0, 180.0])
        .with_position(init_pos)
        .with_visible(start_visible)
        .with_decorations(false)
        .with_resizable(true)
        .with_drag_and_drop(true);

    if config.always_on_top {
        viewport = viewport.with_window_level(eframe::egui::WindowLevel::AlwaysOnTop);
    }
    viewport = viewport.with_active(true);

    // Generate VortexPlayer icon
    let icon = create_vertex_icon();
    if let Some(icon_data) = icon {
        viewport = viewport.with_icon(icon_data);
    }

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    let initial_files: Vec<PathBuf> = positional_args.into_iter().map(PathBuf::from).collect();

    log_step("3b. preparing options");

    // Install thread-level CBT hook before eframe creates the window, so that
    // DWM border suppression and window subclassing are applied inside CreateWindowExW
    // before the window is ever shown or paints for the first time.
    #[cfg(windows)]
    crate::platform::install_startup_cbt_hook();

    log_step("4. calling eframe::run_native");
    let res = eframe::run_native(
        "VortexPlayer - egui",
        options,
        Box::new(move |cc| {
            log_step("5. inside eframe app creator closure");
            #[cfg(windows)]
            {
                use windows_sys::Win32::Foundation::*;
                use windows_sys::Win32::UI::WindowsAndMessaging::*;
                use windows_sys::Win32::System::Threading::GetCurrentThreadId;
                unsafe extern "system" fn enum_thread_wnd(hwnd: HWND, _lparam: LPARAM) -> BOOL {
                    crate::platform::attach_subclass(hwnd as isize);
                    1
                }
                unsafe {
                    EnumThreadWindows(GetCurrentThreadId(), Some(enum_thread_wnd), 0);
                }
            }
            setup_unicode_fonts(&cc.egui_ctx);
            log_step("6. setup_unicode_fonts done");
            let app = VortexApp::new(cc, initial_files, is_primary_instance);
            log_step("7. VortexApp::new returned successfully");
            Ok(Box::new(app))
        }),
    );
    #[cfg(windows)]
    crate::platform::uninstall_startup_cbt_hook();
    log_step(&format!("8. eframe::run_native exited with result: {:?}", res.as_ref().map(|_| ())));

    if let Err(e) = res {
        #[cfg(target_os = "linux")]
        {
            let err_dbg = format!("{:?}", e);
            let is_display_or_gl_err = err_dbg.contains("BadDisplay")
                || err_dbg.contains("EGL_NOT_INITIALIZED")
                || err_dbg.contains("EGL_BAD_CONFIG")
                || err_dbg.contains("NoAvailableConfigs")
                || err_dbg.contains("CreateWindow")
                || err_dbg.contains("ContextCreation")
                || err_dbg.contains("GLX")
                || err_dbg.contains("Egl");
            if is_display_or_gl_err {
                if std::env::var_os("VORTEX_X11_FALLBACK").is_none()
                    && std::env::var_os("DISPLAY").is_some()
                {
                    if let Ok(exe) = std::env::current_exe() {
                        use std::os::unix::process::CommandExt;
                        let mut cmd = std::process::Command::new(exe);
                        cmd.args(std::env::args_os().skip(1));
                        cmd.env("VORTEX_X11_FALLBACK", "1");
                        cmd.env("WINIT_UNIX_BACKEND", "x11");
                        cmd.env_remove("WAYLAND_DISPLAY");
                        cmd.env_remove("EGL_PLATFORM");
                        let _ = cmd.exec();
                    }
                }

                if std::env::var_os("VORTEX_EGL_FALLBACK").is_none() {
                    let mesa_candidates = [
                        "/usr/share/glvnd/egl_vendor.d/50_mesa.json",
                        "/run/opengl-driver/share/glvnd/egl_vendor.d/50_mesa.json",
                    ];
                    if let Some(mesa_icd) = mesa_candidates
                        .into_iter()
                        .find(|p| std::path::Path::new(p).is_file())
                    {
                        if let Ok(exe) = std::env::current_exe() {
                            use std::os::unix::process::CommandExt;
                            let mut cmd = std::process::Command::new(exe);
                            cmd.args(std::env::args_os().skip(1));
                            cmd.env("VORTEX_EGL_FALLBACK", "1");
                            cmd.env("__EGL_VENDOR_LIBRARY_FILENAMES", mesa_icd);
                            let _ = cmd.exec();
                        }
                    }
                }
            }
        }

        let err_msg = format!(
            "VortexPlayer failed to initialize display window.\n\nError code: {:?}\n\nPlease check display driver and GPU support.",
            e
        );
        let err_dir = dirs::data_local_dir()
            .unwrap_or_else(|| std::env::temp_dir())
            .join("VortexPlayer");
        let _ = std::fs::create_dir_all(&err_dir);
        let _ = std::fs::write(err_dir.join("vortex_err.log"), &err_msg);
        eprintln!("{}", err_msg);
        #[cfg(windows)]
        show_error_box("VortexPlayer - Launch Error", &err_msg);
    }
}

fn append_capped_log(path: &std::path::Path, line: &str) {
    use std::io::Write;
    const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() >= MAX_LOG_BYTES {
            let rotated = path.with_extension("log.1");
            let _ = std::fs::rename(path, rotated);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{}", line);
    }
}

pub fn log_step(_msg: &str) {
    let path = std::env::temp_dir().join("vortex_startup.log");
    let line = format!("[{:?}] [PID {}] {}", std::time::SystemTime::now(), std::process::id(), _msg);
    append_capped_log(&path, &line);
}

pub fn log_playback_debug(msg: &str) {
    let local_ts = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string();
    let line = format!("[{}] [PID {}] {}", local_ts, std::process::id(), msg);

    let debug_path = dirs::data_local_dir()
        .unwrap_or_else(|| std::env::temp_dir())
        .join("VortexPlayer")
        .join("playback_debug.log");
    if let Some(parent) = debug_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    append_capped_log(&debug_path, &line);

    let startup_path = std::env::temp_dir().join("vortex_startup.log");
    append_capped_log(&startup_path, &line);
}

#[cfg(windows)]
pub fn show_error_box(title: &str, message: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK, MB_SYSTEMMODAL, MB_SETFOREGROUND};

    let title_w: Vec<u16> = OsStr::new(title).encode_wide().chain(std::iter::once(0)).collect();
    let msg_w: Vec<u16> = OsStr::new(message).encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            msg_w.as_ptr(),
            title_w.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SYSTEMMODAL | MB_SETFOREGROUND,
        );
    }
}

#[cfg(not(windows))]
pub fn show_error_box(title: &str, message: &str) {
    eprintln!("{}: {}", title, message);
}

/// Configures egui with lightweight UI & symbol fonts (CJK fonts load lazily on demand).
fn setup_unicode_fonts(ctx: &eframe::egui::Context) {
    crate::ui::theme::VortexTheme::setup_unicode_fonts(ctx);
}

/// Creates the RGBA VertexPlayer window & taskbar icon from embedded 256x256 asset
fn create_vertex_icon() -> Option<IconData> {
    const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.png");
    if let Ok(img) = image::load_from_memory(ICON_BYTES) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        return Some(IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        });
    }

    // Fallback if image decode fails
    let width: u32 = 32;
    let height: u32 = 32;
    let mut rgba: Vec<u8> = Vec::with_capacity((width * height * 4) as usize);

    for y in 0..height {
        for x in 0..width {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist <= 14.5 {
                if dist >= 13.5 {
                    rgba.extend_from_slice(&[180, 110, 15, 255]);
                } else if dist >= 11.5 && dist < 13.0 {
                    rgba.extend_from_slice(&[255, 215, 70, 255]);
                } else {
                    rgba.extend_from_slice(&[245, 166, 35, 255]);
                }
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    Some(IconData {
        rgba,
        width,
        height,
    })
}
