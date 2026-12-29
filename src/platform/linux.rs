//! linux.rs — Platform stubs and utilities for Linux / non-Windows systems

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalHotkeyEvent {
    PlayPause,
    Next,
    Previous,
    Stop,
    VolumeUp,
    VolumeDown,
    Mute,
    BringToFront,
}

pub struct GlobalHotkeyManager;

impl Default for GlobalHotkeyManager {
    fn default() -> Self {
        Self
    }
}

impl GlobalHotkeyManager {
    pub fn new() -> Self {
        Self
    }

    pub fn poll_events(&self) -> Vec<GlobalHotkeyEvent> {
        Vec::new()
    }
}

#[derive(Debug, Clone)]
pub enum SmtcEvent {
    Play,
    Pause,
    Toggle,
    Next,
    Prev,
    Stop,
    Seek(Duration),
}

#[derive(Default)]
pub struct WindowsSmtcAdapter;

impl WindowsSmtcAdapter {
    pub fn new() -> Self {
        Self
    }

    pub fn init(&mut self, _hwnd: isize) {}

    pub fn poll_events(&mut self) -> Vec<SmtcEvent> {
        Vec::new()
    }

    pub fn update_metadata(
        &mut self,
        _title: &str,
        _artist: Option<&str>,
        _album: Option<&str>,
        _cover: Option<&str>,
    ) {
    }

    pub fn update_playback(
        &mut self,
        _playing: bool,
        _position: Option<Duration>,
        _duration: Option<Duration>,
    ) {
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarProgressState {
    NoProgress,
    Indeterminate,
    Normal,
    Error,
    Paused,
}

#[derive(Default)]
pub struct WindowsTaskbarAdapter;

impl WindowsTaskbarAdapter {
    pub fn new() -> Self {
        Self
    }

    pub fn is_thumbbar_initialized(&self) -> bool {
        false
    }

    pub fn init_thumbbar(&mut self, _hwnd: isize) {}

    pub fn update_thumbbar(&mut self, _hwnd: isize, _is_paused: bool, _is_idle: bool) {}

    pub fn update_progress(
        &mut self,
        _hwnd: isize,
        _current_sec: f64,
        _total_sec: f64,
        _is_paused: bool,
        _is_idle: bool,
    ) {
    }

    pub fn clear_progress(&mut self, _hwnd: isize) {}

    pub fn set_thumbnail_clip(&mut self, _hwnd: isize, _clip_rect: Option<[i32; 4]>) {}

    pub fn poll_commands(&mut self) -> Vec<u16> {
        Vec::new()
    }
}

pub unsafe fn apply_border_suppression(_hwnd: isize) {}
pub unsafe fn apply_fullscreen_border_suppression(_hwnd: isize) {}
pub unsafe fn attach_subclass(_hwnd: isize) {}
pub fn build_button_icons() -> [isize; 8] {
    [0; 8]
}
pub fn install_startup_cbt_hook() {}
pub fn uninstall_startup_cbt_hook() {}
pub fn is_taskbar_autohide() -> bool {
    false
}
pub unsafe fn mark_fullscreen_window(_hwnd: isize, _fullscreen: bool) {}
pub fn set_native_fullscreen_state(_v: bool) {}
pub fn is_native_fullscreen() -> bool { false }
pub fn set_window_corner_style(_style: &str) {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    ToggleShowHide,
    ShowWindow,
    PlayPause,
    NextTrack,
    PrevTrack,
    ToggleMute,
    OpenPreferences,
    Quit,
}

pub fn init_tray(_hwnd: isize, _enabled: bool) {}
pub fn set_tray_enabled(_hwnd: isize, _enabled: bool) {}
pub fn update_tray_tooltip(_tip: &str) {}
pub fn remove_tray() {}
pub fn hide_window_to_tray(_hwnd: isize) {}
pub fn restore_window_from_tray(_hwnd: isize) {}
pub fn is_hidden_in_tray() -> bool { false }
pub fn poll_tray_commands() -> Vec<TrayCommand> { Vec::new() }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssocCategory {
    Video,
    Audio,
    Playlists,
    All,
}

pub const VIDEO_EXTENSIONS: &[&str] = &[".mkv", ".mp4", ".avi", ".mov", ".webm", ".flv", ".wmv", ".m4v", ".ts", ".mpg"];
pub const AUDIO_EXTENSIONS: &[&str] = &[".mp3", ".flac", ".wav", ".aac", ".ogg", ".opus", ".m4a", ".wma", ".alac"];
pub const PLAYLIST_EXTENSIONS: &[&str] = &[".m3u", ".m3u8", ".dpl", ".pls", ".xspf"];

#[cfg(not(target_os = "macos"))]
const VIDEO_MIMES: &[&str] = &[
    "video/mp4",
    "video/x-matroska",
    "video/webm",
    "video/quicktime",
    "video/x-msvideo",
    "video/x-flv",
    "video/x-ms-wmv",
    "video/mp2t",
    "video/mpeg",
    "video/3gpp",
];

#[cfg(not(target_os = "macos"))]
const AUDIO_MIMES: &[&str] = &[
    "audio/mpeg",
    "audio/mp3",
    "audio/flac",
    "audio/x-flac",
    "audio/wav",
    "audio/x-wav",
    "audio/aac",
    "audio/ogg",
    "audio/opus",
    "audio/mp4",
    "audio/x-ms-wma",
];

#[cfg(not(target_os = "macos"))]
const PLAYLIST_MIMES: &[&str] = &[
    "audio/x-mpegurl",
    "application/vnd.apple.mpegurl",
    "audio/x-scpls",
    "application/xspf+xml",
];

#[cfg(not(target_os = "macos"))]
fn xdg_data_home() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::data_local_dir())
}

/// Ensures `vortex-player.png` and `vortex-player.desktop` exist in `~/.local/share/`
/// so Wayland & X11 docks/taskbars display the VortexPlayer icon for the running binary.
pub fn ensure_desktop_icon() {
    // macOS takes the application icon from the `.app` bundle's Info.plist.
    // Flatpak exports the bundled desktop entry and icon directly.
    #[cfg(target_os = "macos")]
    {
        return;
    }

    #[cfg(not(target_os = "macos"))]
    {
    if std::env::var_os("FLATPAK_ID").is_some() {
        return;
    }
    const ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");
    let Some(data_home) = xdg_data_home() else { return };

    let icon_path = data_home
        .join("icons")
        .join("hicolor")
        .join("256x256")
        .join("apps")
        .join("vortex-player.png");
    let needs_icon_update = std::fs::metadata(&icon_path)
        .map(|m| m.len() != ICON_PNG.len() as u64)
        .unwrap_or(true);
    if needs_icon_update {
        if let Some(parent) = icon_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&icon_path, ICON_PNG);
    }

    let legacy_icon = data_home.join("icons").join("vortex-player.png");
    if legacy_icon.is_file()
        && std::fs::metadata(&legacy_icon)
            .map(|m| m.len() != ICON_PNG.len() as u64)
            .unwrap_or(false)
    {
        let _ = std::fs::write(&legacy_icon, ICON_PNG);
    }

    let legacy_desktop = data_home.join("applications").join("vortexplayer.desktop");
    if legacy_desktop.is_file() {
        let _ = std::fs::remove_file(&legacy_desktop);
    }

    let desktop_path = data_home.join("applications").join("vortex-player.desktop");
    if !desktop_path.is_file() {
        if let Some(parent) = desktop_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let exec_path = std::env::var_os("APPIMAGE")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::current_exe().ok())
            .unwrap_or_else(|| std::path::PathBuf::from("vortex-player-egui"));
        let all_mimes = [VIDEO_MIMES, AUDIO_MIMES, PLAYLIST_MIMES]
            .concat()
            .join(";");
        let desktop_content = format!(
            "[Desktop Entry]\n\
             Name=VortexPlayer\n\
             Comment=High-Performance Modern Rust Media Player\n\
             Exec={} %U\n\
             Icon=vortex-player\n\
             Terminal=false\n\
             Type=Application\n\
             Categories=AudioVideo;Player;Video;Audio;\n\
             MimeType={};\n\
             StartupWMClass=vortex-player\n",
            escape_desktop_exec_arg(&exec_path.to_string_lossy()),
            all_mimes
        );
        let _ = std::fs::write(&desktop_path, desktop_content);
    }
    }
}

#[cfg(not(target_os = "macos"))]
fn escape_desktop_exec_arg(s: &str) -> String {
    // Desktop Entry Spec Exec quoting: escape \, ", `, $, and % (%%) inside double quotes.
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '`' => out.push_str("\\`"),
            '$' => out.push_str("\\$"),
            '%' => out.push_str("%%"),
            '\n' | '\r' => {}
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(not(target_os = "macos"))]
fn desktop_file_path() -> Result<std::path::PathBuf, String> {
    let data_home = xdg_data_home()
        .ok_or_else(|| "Could not resolve XDG data directory".to_string())?;
    Ok(data_home.join("applications").join("vortex-player.desktop"))
}

pub fn register_file_associations(category: AssocCategory) -> Result<usize, String> {
    // macOS associates file types through the `.app` bundle's Info.plist.
    // There is no runtime MIME-default database equivalent to xdg-mime.
    #[cfg(target_os = "macos")]
    {
        let _ = category;
        return Err(
            "File associations on macOS are declared in the application bundle (Info.plist) \
             and cannot be changed from inside the running app."
                .to_string(),
        );
    }

    #[cfg(not(target_os = "macos"))]
    {
    if std::env::var_os("FLATPAK_ID").is_some() {
        return Err(
            "File associations inside Flatpak are declared in the exported desktop file \
             and managed by your desktop settings."
                .to_string(),
        );
    }
    let desktop_path = desktop_file_path()?;
    if let Some(parent) = desktop_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create applications directory: {}", e))?;
    }

    // Use APPIMAGE path if running inside an AppImage, otherwise current_exe()
    let exec_path = std::env::var_os("APPIMAGE")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_else(|| std::path::PathBuf::from("vortex-player-egui"));

    let mut mimes: Vec<&str> = Vec::new();
    match category {
        AssocCategory::Video => mimes.extend_from_slice(VIDEO_MIMES),
        AssocCategory::Audio => mimes.extend_from_slice(AUDIO_MIMES),
        AssocCategory::Playlists => mimes.extend_from_slice(PLAYLIST_MIMES),
        AssocCategory::All => {
            mimes.extend_from_slice(VIDEO_MIMES);
            mimes.extend_from_slice(AUDIO_MIMES);
            mimes.extend_from_slice(PLAYLIST_MIMES);
        }
    }

    let all_mimes = [VIDEO_MIMES, AUDIO_MIMES, PLAYLIST_MIMES]
        .concat()
        .join(";");

    let desktop_content = format!(
        "[Desktop Entry]\n\
         Name=VortexPlayer\n\
         Comment=High-Performance Modern Rust Media Player\n\
         Exec={} %U\n\
         Icon=vortex-player\n\
         Terminal=false\n\
         Type=Application\n\
         Categories=AudioVideo;Player;Video;Audio;\n\
         MimeType={};\n\
         StartupWMClass=vortex-player\n",
        escape_desktop_exec_arg(&exec_path.to_string_lossy()),
        all_mimes
    );

    std::fs::write(&desktop_path, desktop_content)
        .map_err(|e| format!("Failed to write {}: {}", desktop_path.display(), e))?;

    let mut registered = 0usize;
    for mime in &mimes {
        let mut cmd = std::process::Command::new("xdg-mime");
        crate::platform::strip_appimage_env(&mut cmd);
        if let Ok(status) = cmd
            .args(["default", "vortex-player.desktop", mime])
            .status()
        {
            if status.success() {
                registered += 1;
            }
        }
    }

    if let Some(apps_dir) = desktop_path.parent() {
        let mut cmd = std::process::Command::new("update-desktop-database");
        crate::platform::strip_appimage_env(&mut cmd);
        let _ = cmd.arg(apps_dir).status();
    }

    if registered == 0 {
        return Err("xdg-mime not available or failed to register MIME types".to_string());
    }

    Ok(registered)
    }
}

pub fn unregister_file_associations() -> Result<(), String> {
    // Nothing is registered at runtime on macOS; the bundle owns associations.
    #[cfg(target_os = "macos")]
    {
        return Ok(());
    }

    #[cfg(not(target_os = "macos"))]
    {
    if std::env::var_os("FLATPAK_ID").is_some() {
        return Ok(());
    }
    let desktop_path = desktop_file_path()?;
    if desktop_path.exists() {
        std::fs::remove_file(&desktop_path)
            .map_err(|e| format!("Failed to remove {}: {}", desktop_path.display(), e))?;
    }
    // Remove stale default associations referencing vortex-player.desktop from mimeapps.list.
    if let Some(config_home) = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
    {
        let mimeapps = config_home.join("mimeapps.list");
        if let Ok(content) = std::fs::read_to_string(&mimeapps) {
            let mut changed = false;
            let filtered: Vec<String> = content
                .lines()
                .filter_map(|line| {
                    if let Some((k, v)) = line.split_once('=') {
                        let kept: Vec<&str> = v
                            .split(';')
                            .filter(|entry| {
                                let t = entry.trim();
                                !t.is_empty() && t != "vortex-player.desktop"
                            })
                            .collect();
                        if kept.len() != v.split(';').filter(|e| !e.trim().is_empty()).count() {
                            changed = true;
                            if kept.is_empty() {
                                return None;
                            }
                            return Some(format!("{}={};", k, kept.join(";")));
                        }
                    }
                    Some(line.to_string())
                })
                .collect();
            if changed {
                std::fs::write(&mimeapps, format!("{}\n", filtered.join("\n")))
                    .map_err(|e| format!("Failed to update {}: {}", mimeapps.display(), e))?;
            }
        }
    }
    if let Some(apps_dir) = desktop_path.parent() {
        let mut cmd = std::process::Command::new("update-desktop-database");
        crate::platform::strip_appimage_env(&mut cmd);
        let _ = cmd.arg(apps_dir).status();
    }
    Ok(())
    }
}

pub fn open_windows_default_apps() {
    // macOS has no single "Default apps" settings pane; open System Settings.
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("-a")
            .arg("System Settings")
            .spawn();
    }
}
