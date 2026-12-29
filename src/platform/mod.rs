#[cfg(windows)]
pub mod windows;

#[cfg(windows)]
pub use windows::{
    apply_border_suppression, apply_fullscreen_border_suppression, attach_subclass, build_button_icons,
    get_system_refresh_rate, hide_window_to_tray, init_tray, install_startup_cbt_hook, is_hidden_in_tray,
    is_native_fullscreen, is_taskbar_autohide, mark_fullscreen_window, open_windows_default_apps, poll_tray_commands,
    register_file_associations, remove_tray, restore_window_from_tray, set_native_fullscreen_state, set_tray_enabled,
    set_window_corner_style, uninstall_startup_cbt_hook, unregister_file_associations, update_tray_tooltip,
    AssocCategory, GlobalHotkeyEvent, GlobalHotkeyManager, TaskbarProgressState, TrayCommand, WindowsTaskbarAdapter,
    AUDIO_EXTENSIONS, PLAYLIST_EXTENSIONS, VIDEO_EXTENSIONS,
};

#[cfg(not(windows))]
pub mod linux;

#[cfg(not(windows))]
pub use linux::*;

#[cfg(target_os = "linux")]
pub mod wayland_dnd;

#[cfg(target_os = "linux")]
pub use wayland_dnd::{start_wayland_dnd, take_wayland_dropped_files};

/// Resolves the absolute path to `ffmpeg.exe` if available, checking:
/// 1. Directory of the currently running executable
/// 2. Windows WinGet package directories
/// 3. Fallback to `"ffmpeg"` for standard PATH resolution
/// (Does not load `ffmpeg` from the current working directory to prevent binary hijacking.)
pub fn resolve_ffmpeg_path() -> std::path::PathBuf {
    // 1. Next to current running executable
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join("ffmpeg.exe");
            if candidate.is_file() {
                return candidate;
            }
            let candidate_non_win = dir.join("ffmpeg");
            if candidate_non_win.is_file() {
                return candidate_non_win;
            }
        }
    }

    // 2. macOS GUI launches (Finder/Dock/Spotlight) have a minimal PATH without Homebrew/MacPorts
    #[cfg(target_os = "macos")]
    {
        for dir in ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"] {
            let candidate = std::path::Path::new(dir).join("ffmpeg");
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    // 3. WinGet package directory on Windows
    #[cfg(windows)]
    {
        if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") {
            let packages_dir = std::path::Path::new(&local_appdata)
                .join("Microsoft")
                .join("WinGet")
                .join("Packages");
            if packages_dir.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&packages_dir) {
                    for entry in entries.flatten() {
                        let folder_name = entry.file_name().to_string_lossy().to_string();
                        if folder_name.to_lowercase().contains("ffmpeg") {
                            // Search depth 2
                            if let Ok(sub1) = std::fs::read_dir(entry.path()) {
                                for s1 in sub1.flatten() {
                                    let bin_exe = s1.path().join("bin").join("ffmpeg.exe");
                                    if bin_exe.is_file() {
                                        return bin_exe;
                                    }
                                    let direct_exe = s1.path().join("ffmpeg.exe");
                                    if direct_exe.is_file() {
                                        return direct_exe;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    std::path::PathBuf::from("ffmpeg")
}

/// When launched via an AppImage, `AppRun` saves the host's original
/// `LD_LIBRARY_PATH` and sets `VORTEX_APPIMAGE_LD_SET=1`. Restoring it on
/// child processes stops bundled multimedia libs from breaking host binaries
/// such as `ffmpeg`, `yt-dlp`, `xdg-open`, `espeak-ng`, or browsers.
pub fn strip_appimage_env(cmd: &mut std::process::Command) {
    #[cfg(unix)]
    if std::env::var_os("VORTEX_APPIMAGE_LD_SET").is_some() {
        match std::env::var_os("VORTEX_ORIG_LD_LIBRARY_PATH") {
            Some(orig) if !orig.is_empty() => {
                cmd.env("LD_LIBRARY_PATH", orig);
            }
            _ => {
                cmd.env_remove("LD_LIBRARY_PATH");
            }
        }
    }
    #[cfg(not(unix))]
    let _ = cmd;
}

/// Creates a `std::process::Command` that runs completely silently without popping up a console/cmd window on Windows.
pub fn silent_command<S: AsRef<std::ffi::OsStr>>(program: S) -> std::process::Command {
    let prog_str = program.as_ref().to_string_lossy();
    let prog_path = if prog_str.eq_ignore_ascii_case("ffmpeg") || prog_str.eq_ignore_ascii_case("ffmpeg.exe") {
        resolve_ffmpeg_path().into_os_string()
    } else {
        program.as_ref().to_os_string()
    };

    let mut cmd = std::process::Command::new(prog_path);
    strip_appimage_env(&mut cmd);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd
}
