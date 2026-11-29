pub mod file_assoc;
pub mod global_hotkeys;
pub mod taskbar;
pub mod tray;

pub use file_assoc::{
    open_windows_default_apps, register_file_associations, unregister_file_associations, AssocCategory, AUDIO_EXTENSIONS,
    PLAYLIST_EXTENSIONS, VIDEO_EXTENSIONS,
};
pub use global_hotkeys::{GlobalHotkeyEvent, GlobalHotkeyManager};
pub use taskbar::{
    apply_border_suppression, apply_fullscreen_border_suppression, attach_subclass, build_button_icons,
    get_system_refresh_rate, install_startup_cbt_hook, is_native_fullscreen, is_taskbar_autohide, mark_fullscreen_window,
    set_native_fullscreen_state, set_window_corner_style, uninstall_startup_cbt_hook, TaskbarProgressState, WindowsTaskbarAdapter,
};
pub use tray::{
    hide_window_to_tray, init_tray, is_hidden_in_tray, poll_tray_commands, remove_tray, restore_window_from_tray,
    set_tray_enabled, update_tray_tooltip, TrayCommand,
};
