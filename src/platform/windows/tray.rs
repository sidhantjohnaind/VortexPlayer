#![allow(dead_code, non_snake_case, unsafe_op_in_unsafe_fn)]

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;

pub const WM_TRAY_CALLBACK: u32 = 0x8000 + 42;

const TRAY_ICON_ID: u32 = 1001;
const CMD_SHOW_HIDE: usize = 2001;
const CMD_PLAY_PAUSE: usize = 2002;
const CMD_NEXT_TRACK: usize = 2003;
const CMD_PREV_TRACK: usize = 2004;
const CMD_TOGGLE_MUTE: usize = 2005;
const CMD_OPEN_PREFERENCES: usize = 2006;
const CMD_QUIT: usize = 2099;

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

static TRAY_COMMAND_QUEUE: Mutex<Vec<TrayCommand>> = Mutex::new(Vec::new());
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static TRAY_ACTIVE: AtomicBool = AtomicBool::new(false);
static HIDDEN_IN_TRAY: AtomicBool = AtomicBool::new(false);
static TRAY_HICON: AtomicIsize = AtomicIsize::new(0);

fn push_cmd(cmd: TrayCommand) {
    if let Ok(mut q) = TRAY_COMMAND_QUEUE.lock() {
        q.push(cmd);
    }
}

pub fn poll_tray_commands() -> Vec<TrayCommand> {
    if let Ok(mut q) = TRAY_COMMAND_QUEUE.lock() {
        let mut drained = Vec::new();
        std::mem::swap(&mut *q, &mut drained);
        drained
    } else {
        Vec::new()
    }
}

pub fn is_hidden_in_tray() -> bool {
    HIDDEN_IN_TRAY.load(Ordering::Relaxed)
}

unsafe fn ensure_tray_hicon() -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    let existing = TRAY_HICON.load(Ordering::Relaxed);
    if existing != 0 {
        return existing as _;
    }
    const ICON_BYTES: &[u8] = include_bytes!("../../../assets/icon.png");
    let hicon = if let Ok(img) = image::load_from_memory(ICON_BYTES) {
        let small = img.resize_exact(32, 32, image::imageops::FilterType::Lanczos3).to_rgba8();
        let (w, h) = small.dimensions();
        super::taskbar::create_hicon_from_rgba(w, h, &small.into_raw())
    } else {
        std::ptr::null_mut()
    };
    if !hicon.is_null() {
        TRAY_HICON.store(hicon as isize, Ordering::Relaxed);
    }
    hicon as _
}

fn fill_tip(buf: &mut [u16; 128], tip: &str) {
    buf.fill(0);
    for (i, ch) in tip.encode_utf16().take(127).enumerate() {
        buf[i] = ch;
    }
}

pub fn init_tray(hwnd: isize, enabled: bool) {
    TRAY_HWND.store(hwnd, Ordering::Relaxed);
    set_tray_enabled(hwnd, enabled);
}

pub fn set_tray_enabled(hwnd: isize, enabled: bool) {
    if hwnd == 0 {
        return;
    }
    TRAY_HWND.store(hwnd, Ordering::Relaxed);
    if enabled {
        if TRAY_ACTIVE.load(Ordering::Relaxed) {
            return;
        }
        unsafe {
            use windows_sys::Win32::UI::Shell::{NOTIFYICONDATAW, Shell_NotifyIconW, NIM_ADD, NIF_ICON, NIF_MESSAGE, NIF_TIP};
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd as _;
            nid.uID = TRAY_ICON_ID;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY_CALLBACK;
            nid.hIcon = ensure_tray_hicon();
            fill_tip(&mut nid.szTip, "VortexPlayer");
            if Shell_NotifyIconW(NIM_ADD, &nid) != 0 {
                TRAY_ACTIVE.store(true, Ordering::Relaxed);
            }
        }
    } else {
        remove_tray();
        if is_hidden_in_tray() {
            restore_window_from_tray(hwnd);
        }
    }
}

pub fn update_tray_tooltip(tip: &str) {
    if !TRAY_ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    let hwnd = TRAY_HWND.load(Ordering::Relaxed);
    if hwnd == 0 {
        return;
    }
    unsafe {
        use windows_sys::Win32::UI::Shell::{NOTIFYICONDATAW, Shell_NotifyIconW, NIM_MODIFY, NIF_TIP};
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd as _;
        nid.uID = TRAY_ICON_ID;
        nid.uFlags = NIF_TIP;
        fill_tip(&mut nid.szTip, tip);
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

pub fn remove_tray() {
    if !TRAY_ACTIVE.swap(false, Ordering::Relaxed) {
        return;
    }
    let hwnd = TRAY_HWND.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe {
            use windows_sys::Win32::UI::Shell::{NOTIFYICONDATAW, Shell_NotifyIconW, NIM_DELETE};
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd as _;
            nid.uID = TRAY_ICON_ID;
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }
    let hicon = TRAY_HICON.swap(0, Ordering::Relaxed);
    if hicon != 0 {
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon;
            let _ = DestroyIcon(hicon as _);
        }
    }
}

pub fn hide_window_to_tray(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    if !TRAY_ACTIVE.load(Ordering::Relaxed) {
        set_tray_enabled(hwnd, true);
    }
    if !TRAY_ACTIVE.load(Ordering::Relaxed) {
        crate::log_step("tray: refusing to hide window because tray icon registration failed");
        return;
    }
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        ShowWindow(hwnd as _, SW_HIDE);
    }
    HIDDEN_IN_TRAY.store(true, Ordering::Relaxed);
}

pub fn restore_window_from_tray(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    HIDDEN_IN_TRAY.store(false, Ordering::Relaxed);
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };
        let h = hwnd as _;
        ShowWindow(h, SW_SHOW);
        if IsIconic(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        }
        SetForegroundWindow(h);
    }
}

pub(crate) unsafe fn handle_tray_message(
    hwnd: windows_sys::Win32::Foundation::HWND,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let event = (lparam & 0xFFFF) as u32;
    if event == WM_LBUTTONUP {
        if HIDDEN_IN_TRAY.load(Ordering::Relaxed) || IsIconic(hwnd) != 0 {
            restore_window_from_tray(hwnd as isize);
            push_cmd(TrayCommand::ShowWindow);
        } else {
            hide_window_to_tray(hwnd as isize);
            push_cmd(TrayCommand::ToggleShowHide);
        }
        return;
    }

    if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }

        let append_str = |id: usize, text: &str| {
            let w: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            AppendMenuW(menu, MF_STRING, id, w.as_ptr());
        };

        let is_hidden = HIDDEN_IN_TRAY.load(Ordering::Relaxed) || IsWindowVisible(hwnd) == 0;
        append_str(
            CMD_SHOW_HIDE,
            if is_hidden { "Restore VortexPlayer" } else { "Hide to Tray" },
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        append_str(CMD_PLAY_PAUSE, "Play / Pause");
        append_str(CMD_PREV_TRACK, "Previous Track");
        append_str(CMD_NEXT_TRACK, "Next Track");
        append_str(CMD_TOGGLE_MUTE, "Mute / Unmute");
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        append_str(CMD_OPEN_PREFERENCES, "Preferences...");
        append_str(CMD_QUIT, "Quit VortexPlayer");

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        ) as usize;
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);

        match cmd {
            CMD_SHOW_HIDE => {
                if is_hidden {
                    restore_window_from_tray(hwnd as isize);
                } else {
                    hide_window_to_tray(hwnd as isize);
                }
                push_cmd(TrayCommand::ToggleShowHide);
            }
            CMD_PLAY_PAUSE => push_cmd(TrayCommand::PlayPause),
            CMD_PREV_TRACK => push_cmd(TrayCommand::PrevTrack),
            CMD_NEXT_TRACK => push_cmd(TrayCommand::NextTrack),
            CMD_TOGGLE_MUTE => push_cmd(TrayCommand::ToggleMute),
            CMD_OPEN_PREFERENCES => {
                restore_window_from_tray(hwnd as isize);
                push_cmd(TrayCommand::OpenPreferences);
            }
            CMD_QUIT => {
                push_cmd(TrayCommand::Quit);
            }
            _ => {}
        }
    }
}
