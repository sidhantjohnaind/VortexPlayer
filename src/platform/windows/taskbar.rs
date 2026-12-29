#![allow(dead_code, non_snake_case, unsafe_op_in_unsafe_fn)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarProgressState {
    NoProgress,
    Indeterminate,
    Normal,
    Error,
    Paused,
}

// Win32 Taskbar Constants
pub const THB_BITMAP: u32 = 0x0001;
pub const THB_ICON: u32 = 0x0002;
pub const THB_TOOLTIP: u32 = 0x0004;
pub const THB_FLAGS: u32 = 0x0008;

pub const THBF_ENABLED: u32 = 0x0000;
pub const THBF_DISABLED: u32 = 0x0001;
pub const THBF_DISMISSONCLICK: u32 = 0x0002;
pub const THBF_NOBACKGROUND: u32 = 0x0004;
pub const THBF_HIDDEN: u32 = 0x0008;
pub const THBF_NONINTERACTIVE: u32 = 0x0010;

pub const THBN_CLICKED: u16 = 0x1800;

// Thumbnail toolbar button IDs
pub const THUMB_CMD_PREV: u16 = 1001;
pub const THUMB_CMD_REWIND: u16 = 1002;
pub const THUMB_CMD_STOP: u16 = 1003;
pub const THUMB_CMD_PLAY_PAUSE: u16 = 1004;
pub const THUMB_CMD_FORWARD: u16 = 1005;
pub const THUMB_CMD_NEXT: u16 = 1006;
pub const THUMB_CMD_FULLSCREEN: u16 = 1007;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct THUMBBUTTON {
    pub dwMask: u32,
    pub iId: u32,
    pub iBitmap: u32,
    pub hIcon: *mut std::ffi::c_void,
    pub szTip: [u16; 260],
    pub dwFlags: u32,
}

#[cfg(windows)]
static THUMB_COMMAND_QUEUE: std::sync::Mutex<Vec<u16>> = std::sync::Mutex::new(Vec::new());

#[cfg(windows)]
type SUBCLASSPROC = unsafe extern "system" fn(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
    uid_subclass: usize,
    ref_data: usize,
) -> windows_sys::Win32::Foundation::LRESULT;

#[cfg(windows)]
#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(
        hWnd: windows_sys::Win32::Foundation::HWND,
        pfnSubclass: SUBCLASSPROC,
        uIdSubclass: usize,
        dwRefData: usize,
    ) -> windows_sys::Win32::Foundation::BOOL;
    fn RemoveWindowSubclass(
        hWnd: windows_sys::Win32::Foundation::HWND,
        pfnSubclass: SUBCLASSPROC,
        uIdSubclass: usize,
    ) -> windows_sys::Win32::Foundation::BOOL;
    fn DefSubclassProc(
        hWnd: windows_sys::Win32::Foundation::HWND,
        uMsg: u32,
        wParam: windows_sys::Win32::Foundation::WPARAM,
        lParam: windows_sys::Win32::Foundation::LPARAM,
    ) -> windows_sys::Win32::Foundation::LRESULT;
}

#[cfg(windows)]
const SUBCLASS_ID: usize = 0x5442; // "TB"

#[cfg(windows)]
static CBT_HOOK: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
static IS_NATIVE_FULLSCREEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static ACTIVE_ASPECT_RATIO_X1000: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static ACTIVE_EXTRA_WIDTH_PX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static ACTIVE_EXTRA_HEIGHT_PX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LOCK_ASPECT_RATIO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static IS_IN_MODAL_SIZE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn is_in_modal_size() -> bool {
    IS_IN_MODAL_SIZE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_active_aspect_ratio(ratio: f32, extra_width_px: u32, extra_height_px: u32) {
    if ratio > 0.05 {
        ACTIVE_ASPECT_RATIO_X1000.store((ratio * 1000.0).round() as u32, std::sync::atomic::Ordering::Relaxed);
    } else {
        ACTIVE_ASPECT_RATIO_X1000.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    ACTIVE_EXTRA_WIDTH_PX.store(extra_width_px, std::sync::atomic::Ordering::Relaxed);
    ACTIVE_EXTRA_HEIGHT_PX.store(extra_height_px, std::sync::atomic::Ordering::Relaxed);
}

pub fn set_lock_aspect_ratio(lock: bool) {
    LOCK_ASPECT_RATIO.store(lock, std::sync::atomic::Ordering::Relaxed);
}

pub fn get_active_aspect_ratio() -> f32 {
    let r = ACTIVE_ASPECT_RATIO_X1000.load(std::sync::atomic::Ordering::Relaxed);
    if r > 0 { r as f32 / 1000.0 } else { 0.0 }
}

pub fn set_native_fullscreen_state(v: bool) {
    IS_NATIVE_FULLSCREEN.store(v, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_native_fullscreen() -> bool {
    IS_NATIVE_FULLSCREEN.load(std::sync::atomic::Ordering::Relaxed)
}

static CORNER_STYLE_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static LAST_CORNER_PREF: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(999);

pub fn set_window_corner_style(style: &str) {
    let mode = match style {
        "square" | "rectangle" => 1,
        "rounded" => 2,
        _ => 0,
    };
    CORNER_STYLE_MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
    LAST_CORNER_PREF.store(999, std::sync::atomic::Ordering::Relaxed);
}

type IsWindowArrangedFn = unsafe extern "system" fn(windows_sys::Win32::Foundation::HWND) -> windows_sys::Win32::Foundation::BOOL;
static IS_WINDOW_ARRANGED_FN: std::sync::OnceLock<Option<IsWindowArrangedFn>> = std::sync::OnceLock::new();

#[cfg(windows)]
pub unsafe fn apply_border_suppression(hwnd: windows_sys::Win32::Foundation::HWND) {
    let is_fullscreen_or_zoomed = is_native_fullscreen() || windows_sys::Win32::UI::WindowsAndMessaging::IsZoomed(hwnd) != 0;

    let is_arranged = {
        let func = *IS_WINDOW_ARRANGED_FN.get_or_init(|| {
            use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
            let user32 = GetModuleHandleA(b"user32.dll\0".as_ptr());
            if !user32.is_null() {
                let proc = GetProcAddress(user32, b"IsWindowArranged\0".as_ptr());
                if let Some(p) = proc {
                    Some(std::mem::transmute(p))
                } else {
                    None
                }
            } else {
                None
            }
        });
        if let Some(f) = func {
            f(hwnd) != 0
        } else {
            false
        }
    };

    let is_geometrically_tiled_or_max = {
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
        use windows_sys::Win32::Foundation::RECT;
        let mut wr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(hwnd, &mut wr) != 0 {
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                let is_full_monitor = (wr.right - wr.left) >= (mi.rcMonitor.right - mi.rcMonitor.left)
                    && (wr.bottom - wr.top) >= (mi.rcMonitor.bottom - mi.rcMonitor.top);

                let tol = 12; // tolerance for snap edges and invisible borders
                let on_left = (wr.left - mi.rcWork.left).abs() <= tol;
                let on_right = (wr.right - mi.rcWork.right).abs() <= tol;
                let on_top = (wr.top - mi.rcWork.top).abs() <= tol;
                let on_bottom = (wr.bottom - mi.rcWork.bottom).abs() <= tol;

                let full_height = on_top && on_bottom;
                let full_width = on_left && on_right;
                let corner_snap = (on_left || on_right) && (on_top || on_bottom) && {
                    let w = (wr.right - wr.left) as f32;
                    let h = (wr.bottom - wr.top) as f32;
                    let mon_w = (mi.rcWork.right - mi.rcWork.left) as f32;
                    let mon_h = (mi.rcWork.bottom - mi.rcWork.top) as f32;
                    w >= mon_w * 0.30 && h >= mon_h * 0.30
                };

                is_full_monitor || full_height || full_width || corner_snap
            } else {
                false
            }
        } else {
            false
        }
    };

    let is_tiled = is_fullscreen_or_zoomed || is_arranged || is_geometrically_tiled_or_max;

    let mode = CORNER_STYLE_MODE.load(std::sync::atomic::Ordering::Relaxed);
    let corner = match mode {
        1 => 1, /* DWMWCP_DONOTROUND - always square / rectangle */
        2 => if is_fullscreen_or_zoomed { 1 } else { 2 },
        _ => {
            // Auto (Square when tiled/maximized/fullscreen, Rounded when floating)
            if is_tiled {
                1 /* DWMWCP_DONOTROUND - pure sharp rectangle in tile/snap mode */
            } else {
                2 /* DWMWCP_ROUND - circular / rounded borders for normal floating window */
            }
        }
    };

    apply_border_suppression_internal(hwnd, corner);
}

#[cfg(windows)]
pub unsafe fn apply_fullscreen_border_suppression(hwnd: windows_sys::Win32::Foundation::HWND) {
    apply_border_suppression_internal(hwnd, 1 /* DWMWCP_DONOTROUND - square for fullscreen */);
}

#[cfg(windows)]
unsafe fn apply_border_suppression_internal(
    hwnd: windows_sys::Win32::Foundation::HWND,
    corner_pref: u32,
) {
    if hwnd.is_null() {
        return;
    }

    let prev = LAST_CORNER_PREF.swap(corner_pref, std::sync::atomic::Ordering::Relaxed);

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: windows_sys::Win32::Foundation::HWND,
            dw_attribute: u32,
            pv_attribute: *const std::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    if prev != corner_pref {
        // 2. DWMWA_WINDOW_CORNER_PREFERENCE (33)
        // 2 = DWMWCP_ROUND (circular / rounded borders for modern Windows 11 windowed mode)
        // 1 = DWMWCP_DONOTROUND (square for fullscreen / tile mode)
        let _ = DwmSetWindowAttribute(hwnd, 33, &corner_pref as *const _ as _, 4);
    }

    if prev == 999 {
        // 1. DWMWA_USE_IMMERSIVE_DARK_MODE (20 in modern Win10/11, 19 in early Win10)
        let dark_mode: u32 = 1;
        let _ = DwmSetWindowAttribute(hwnd, 20, &dark_mode as *const _ as _, 4);
        let _ = DwmSetWindowAttribute(hwnd, 19, &dark_mode as *const _ as _, 4);

        // 3. DWMWA_BORDER_COLOR (34)
        let border_none: u32 = 0xFFFFFFFE;
        let hr = DwmSetWindowAttribute(hwnd, 34, &border_none as *const _ as _, 4);
        if hr != 0 {
            let dark_border: u32 = 0x00181312;
            let _ = DwmSetWindowAttribute(hwnd, 34, &dark_border as *const _ as _, 4);
        }

        // 4. DWMWA_CAPTION_COLOR (35) -> Dark color matching background (0x00181312)
        let caption_color: u32 = 0x00181312;
        let _ = DwmSetWindowAttribute(hwnd, 35, &caption_color as *const _ as _, 4);

        // 5. DWMWA_SYSTEMBACKDROP_TYPE (38) -> DWMSBT_NONE (1)
        let backdrop: u32 = 1;
        let _ = DwmSetWindowAttribute(hwnd, 38, &backdrop as *const _ as _, 4);
    }
}

#[cfg(not(windows))]
pub unsafe fn apply_border_suppression(_hwnd: *mut std::ffi::c_void) {}
#[cfg(not(windows))]
pub unsafe fn apply_fullscreen_border_suppression(_hwnd: *mut std::ffi::c_void) {}

#[cfg(windows)]
pub unsafe fn clean_window_styles(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    if hwnd.is_null() {
        return;
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let clean_style = (style & !(WS_BORDER | WS_DLGFRAME | WS_CAPTION))
        | WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_CLIPCHILDREN | WS_CLIPSIBLINGS;
    if clean_style != style {
        SetWindowLongW(hwnd, GWL_STYLE, clean_style as i32);
    }
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    let clean_ex = (ex_style & !(WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE | WS_EX_DLGMODALFRAME))
        | WS_EX_APPWINDOW;
    if clean_ex != ex_style {
        SetWindowLongW(hwnd, GWL_EXSTYLE, clean_ex as i32);
    }
    if clean_style != style || clean_ex != ex_style {
        SetWindowPos(hwnd, 0 as _, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
    }
}

#[cfg(not(windows))]
pub unsafe fn clean_window_styles(_hwnd: *mut std::ffi::c_void) {}

#[cfg(windows)]
pub fn attach_subclass(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    unsafe {
        let hwnd_val = hwnd as windows_sys::Win32::Foundation::HWND;
        clean_window_styles(hwnd_val);
        apply_border_suppression(hwnd_val);
        SetWindowSubclass(hwnd_val, thumbbar_subclass_proc, SUBCLASS_ID, 0);
        apply_border_suppression(hwnd_val);
    }
}

#[cfg(not(windows))]
pub fn attach_subclass(_hwnd: isize) {}

#[cfg(windows)]
unsafe extern "system" fn cbt_hook_proc(
    n_code: i32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    if n_code == HCBT_CREATEWND as i32 {
        let hwnd = wparam as windows_sys::Win32::Foundation::HWND;
        let mut is_top_level_app = false;
        if !hwnd.is_null() {
            let cs = if lparam != 0 {
                let cbt = lparam as *const CBT_CREATEWNDW;
                if !cbt.is_null() { (*cbt).lpcs } else { std::ptr::null_mut() }
            } else {
                std::ptr::null_mut()
            };
            let is_child = if !cs.is_null() {
                ((*cs).style as u32 & WS_CHILD) != 0 || !(*cs).hwndParent.is_null()
            } else {
                (GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CHILD) != 0
            };
            if !is_child {
                let mut cls = [0u16; 64];
                let len = GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32);
                let name = if len > 0 {
                    String::from_utf16_lossy(&cls[..len as usize])
                } else {
                    String::new()
                };
                if !matches!(name.as_str(), "IME" | "MSCTFIME UI" | "tooltips_class32" | "ComboLBox") {
                    is_top_level_app = true;
                }
            }
        }
        if is_top_level_app {
            apply_border_suppression(hwnd);
            clean_window_styles(hwnd);
            attach_subclass(hwnd as isize);
            uninstall_startup_cbt_hook();
        }
    }
    CallNextHookEx(0 as _, n_code, wparam, lparam)
}

#[cfg(windows)]
pub fn install_startup_cbt_hook() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    unsafe {
        let thread_id = GetCurrentThreadId();
        let hook = SetWindowsHookExW(
            WH_CBT,
            Some(cbt_hook_proc),
            std::ptr::null_mut(),
            thread_id,
        );
        CBT_HOOK.store(hook as isize, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(not(windows))]
pub fn install_startup_cbt_hook() {}

#[cfg(windows)]
pub fn uninstall_startup_cbt_hook() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let hook = CBT_HOOK.swap(0, std::sync::atomic::Ordering::Relaxed);
    if hook != 0 {
        unsafe {
            UnhookWindowsHookEx(hook as _);
        }
    }
}

#[cfg(not(windows))]
pub fn uninstall_startup_cbt_hook() {}

#[cfg(windows)]
unsafe extern "system" fn thumbbar_subclass_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
    _uid_subclass: usize,
    _ref_data: usize,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    if msg == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(hwnd, thumbbar_subclass_proc, SUBCLASS_ID);
        return DefSubclassProc(hwnd, msg, wparam, lparam);
    }

    // 1. Taskbar thumbnail button commands
    if msg == WM_COMMAND {
        let hi = ((wparam >> 16) & 0xffff) as u16;
        let lo = (wparam & 0xffff) as u16;
        if hi == THBN_CLICKED {
            if let Ok(mut q) = THUMB_COMMAND_QUEUE.lock() {
                q.push(lo);
            }
            return 0;
        }
    }

    if msg == super::tray::WM_TRAY_CALLBACK {
        super::tray::handle_tray_message(hwnd, lparam);
        return 0;
    }

    // 2. Suppress Windows 11 system accent border (blue outline when active/moving)
    if msg == WM_NCACTIVATE {
        apply_border_suppression(hwnd);
        // Returning 1 directly acknowledges window activation without invoking
        // DefWindowProc's non-client painting that draws the system blue accent border.
        return 1;
    }
    if msg == WM_NCPAINT {
        // Prevent Windows from painting default nonclient borders
        apply_border_suppression(hwnd);
        return 0;
    }
    if msg == WM_ERASEBKGND {
        // Suppress background erase flicker during resize/move
        return 1;
    }



    // Handle native hardware window resizing on all 4 borders and 4 corners, and native caption dragging
    if msg == WM_NCHITTEST {
        if !is_native_fullscreen() {
            use windows_sys::Win32::Foundation::RECT;
            let mut wr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if GetWindowRect(hwnd, &mut wr) != 0 {
                let x = ((lparam & 0xffff) as i16) as i32;
                let y = (((lparam >> 16) & 0xffff) as i16) as i32;
                let is_max = IsZoomed(hwnd) != 0;

                // 1. Hardware window border resize edges (DPI-scaled, only in windowed mode)
                let dpi_scale = {
                    #[link(name = "user32")]
                    unsafe extern "system" {
                        fn GetDpiForWindow(hwnd: windows_sys::Win32::Foundation::HWND) -> u32;
                    }
                    let dpi = GetDpiForWindow(hwnd);
                    if dpi >= 72 { dpi as f32 / 96.0 } else { 1.0 }
                };
                let scale_px = |px: i32| -> i32 { ((px as f32) * dpi_scale).round().max(1.0) as i32 };
                let title_h = scale_px(34);
                let left_menu_w = scale_px(130);
                let right_ctrl_w = scale_px(145);

                if !is_max {
                    let b = scale_px(9);
                    let bt = scale_px(3);
                    let corner_zone = scale_px(12);

                    // Protect top-right window buttons (Close, Maximize, Minimize, Pin) from hit-test interception
                    let in_right_controls = x > wr.right - right_ctrl_w && y < wr.top + title_h;

                    let on_left = x >= wr.left - 2 && x < wr.left + b;
                    let on_right = !in_right_controls && (x <= wr.right + 2 && x > wr.right - b);
                    let on_top = !in_right_controls && (y >= wr.top - 2 && y < wr.top + bt);
                    let on_bottom = y <= wr.bottom + 2 && y > wr.bottom - b;

                    let near_left = x >= wr.left - 2 && x < wr.left + corner_zone;
                    let near_right = !in_right_controls && (x <= wr.right + 2 && x > wr.right - corner_zone);
                    let near_top = !in_right_controls && (y >= wr.top - 2 && y < wr.top + corner_zone);
                    let near_bottom = y <= wr.bottom + 2 && y > wr.bottom - corner_zone;

                    if (on_top && near_left) || (on_left && near_top) { return HTTOPLEFT as _; }
                    if (on_top && near_right) || (on_right && near_top) { return HTTOPRIGHT as _; }
                    if (on_bottom && near_left) || (on_left && near_bottom) { return HTBOTTOMLEFT as _; }
                    if (on_bottom && near_right) || (on_right && near_bottom) { return HTBOTTOMRIGHT as _; }
                    if on_left { return HTLEFT as _; }
                    if on_right { return HTRIGHT as _; }
                    if on_bottom { return HTBOTTOM as _; }
                    if on_top { return HTTOP as _; }
                }

                // 2. Native title bar caption area (native dragging, snapping, and double-click maximize/restore)
                if y >= wr.top && y < wr.top + title_h && x >= wr.left + left_menu_w && x <= wr.right - right_ctrl_w {
                    return HTCAPTION as _;
                }
            }
        }
    }

    // Direct modal window drag / size handling via DefSubclassProc to preserve subclass chain
    if msg == WM_SYSCOMMAND {
        let cmd = (wparam & 0xFFF0) as u32;
        if cmd == 0xF010 /* SC_MOVE */ || cmd == 0xF000 /* SC_SIZE */ {
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
    }

    if msg == WM_NCLBUTTONDOWN || msg == WM_NCLBUTTONDBLCLK {
        return DefSubclassProc(hwnd, msg, wparam, lparam);
    }


    // Window tracking limits: minimum 360x200; maximized restricted to monitor work area (taskbar remains visible)
    if msg == 0x0024 /* WM_GETMINMAXINFO */ {
        use windows_sys::Win32::UI::WindowsAndMessaging::MINMAXINFO;
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        let mmi = lparam as *mut MINMAXINFO;
        if !mmi.is_null() {
            (*mmi).ptMinTrackSize.x = 360;
            (*mmi).ptMinTrackSize.y = 200;

            if !is_native_fullscreen() {
                let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi: MONITORINFO = std::mem::zeroed();
                mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if !hmon.is_null() && GetMonitorInfoW(hmon, &mut mi) != 0 {
                    let work_w = mi.rcWork.right - mi.rcWork.left;
                    let work_h = mi.rcWork.bottom - mi.rcWork.top;
                    (*mmi).ptMaxPosition.x = mi.rcWork.left - mi.rcMonitor.left;
                    (*mmi).ptMaxPosition.y = mi.rcWork.top - mi.rcMonitor.top;
                    (*mmi).ptMaxSize.x = work_w;
                    (*mmi).ptMaxSize.y = work_h;
                }
            }
            return 0;
        }
    }

    // Remove 1-pixel top line inset caused by Windows DefWindowProc on borderless windows,
    // and when maximized, align the client rectangle exactly to the monitor work area.
    // In fullscreen mode, client rectangle is always the 100% full monitor bounds.
    // Always return 0 so DWM composition stays responsive and never deadlocks on startup.
    if msg == WM_NCCALCSIZE && wparam != 0 && lparam != 0 {
        if !is_native_fullscreen() && IsZoomed(hwnd) != 0 {
            use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if !hmon.is_null() && GetMonitorInfoW(hmon, &mut mi) != 0 {
                let params = lparam as *mut windows_sys::Win32::UI::WindowsAndMessaging::NCCALCSIZE_PARAMS;
                if !params.is_null() {
                    (*params).rgrc[0] = mi.rcWork;
                }
                return 0;
            }
        }
        return 0;
    }

    // Modal resize entry and exit handling:
    // Track modal state and avoid heavy DWM RPC calls during dragging.
    if msg == WM_ENTERSIZEMOVE {
        IS_IN_MODAL_SIZE.store(true, std::sync::atomic::Ordering::Relaxed);
        return DefSubclassProc(hwnd, msg, wparam, lparam);
    }

    if msg == WM_EXITSIZEMOVE {
        IS_IN_MODAL_SIZE.store(false, std::sync::atomic::Ordering::Relaxed);
        apply_border_suppression(hwnd);
        return DefSubclassProc(hwnd, msg, wparam, lparam);
    }

    // Constraint sizing rectangle for aspect ratio lock when dragging window borders
    if msg == 0x0214 /* WM_SIZING */ {
        if LOCK_ASPECT_RATIO.load(std::sync::atomic::Ordering::Relaxed) {
            let ar = get_active_aspect_ratio();
            if ar > 0.05 {
                let extra_w = ACTIVE_EXTRA_WIDTH_PX.load(std::sync::atomic::Ordering::Relaxed) as i32;
                let extra_h = ACTIVE_EXTRA_HEIGHT_PX.load(std::sync::atomic::Ordering::Relaxed) as i32;
                let rect = lparam as *mut windows_sys::Win32::Foundation::RECT;
                if !rect.is_null() {
                    let cur_w = (*rect).right - (*rect).left;
                    let cur_h = (*rect).bottom - (*rect).top;
                    let vid_w = (cur_w - extra_w).max(50);
                    let vid_h = (cur_h - extra_h).max(50);
                    match wparam as u32 {
                        1 /* WMSZ_LEFT */ | 2 /* WMSZ_RIGHT */ => {
                            let target_h = (vid_w as f32 / ar).round() as i32 + extra_h;
                            (*rect).bottom = (*rect).top + target_h;
                        }
                        3 /* WMSZ_TOP */ | 6 /* WMSZ_BOTTOM */ => {
                            let target_w = (vid_h as f32 * ar).round() as i32 + extra_w;
                            (*rect).right = (*rect).left + target_w;
                        }
                        4 /* WMSZ_TOPLEFT */ | 5 /* WMSZ_TOPRIGHT */ => {
                            let target_h = (vid_w as f32 / ar).round() as i32 + extra_h;
                            (*rect).top = (*rect).bottom - target_h;
                        }
                        7 /* WMSZ_BOTTOMLEFT */ | 8 /* WMSZ_BOTTOMRIGHT */ => {
                            let target_h = (vid_w as f32 / ar).round() as i32 + extra_h;
                            (*rect).bottom = (*rect).top + target_h;
                        }
                        _ => {}
                    }
                }
            }
        }
        return DefSubclassProc(hwnd, msg, wparam, lparam);
    }

    // Undocumented non-client themed frame/caption draw messages (WM_NCUAHDRAWCAPTION / WM_NCUAHDRAWFRAME)
    // Suppress without invoking heavy synchronous DWM RPC calls on hover
    if msg == 0x00AE || msg == 0x00AF {
        return 0;
    }

    // Re-apply border suppression on window state and theme changes, but NEVER during
    // continuous move/size loops (WM_MOVING, WM_MOVE, WM_WINDOWPOSCHANGED, WM_SIZE, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE) which would flood
    // synchronous cross-process DWM RPC calls and cause heavy window dragging lag.
    if msg == WM_ACTIVATE
        || msg == WM_ACTIVATEAPP
        || msg == WM_SETFOCUS
        || msg == WM_SHOWWINDOW
        || msg == WM_CREATE
        || msg == WM_THEMECHANGED
        || msg == WM_SETTINGCHANGE
        || msg == 0x0320 /* WM_DWMCOLORIZATIONCOLORCHANGED */
    {
        apply_border_suppression(hwnd);
    }

    DefSubclassProc(hwnd, msg, wparam, lparam)
}

pub fn to_wide_chars(s: &str) -> [u16; 260] {
    let mut buf = [0u16; 260];
    let mut i = 0;
    for c in s.encode_utf16() {
        if i >= 259 {
            break;
        }
        buf[i] = c;
        i += 1;
    }
    buf[i] = 0;
    buf
}

// 20x20 Icon Canvas for high-contrast crisp taskbar thumbnail preview buttons
struct IconCanvas {
    w: usize,
    h: usize,
    pixels: Vec<u8>, // RGBA
}

impl IconCanvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![0; w * h * 4],
        }
    }

    fn put_pixel(&mut self, x: usize, y: usize, r: u8, g: u8, b: u8, a: u8) {
        if x < self.w && y < self.h {
            let idx = (y * self.w + x) * 4;
            self.pixels[idx] = r;
            self.pixels[idx + 1] = g;
            self.pixels[idx + 2] = b;
            self.pixels[idx + 3] = a;
        }
    }

    fn fill_rect(&mut self, x1: usize, y1: usize, x2: usize, y2: usize, r: u8, g: u8, b: u8, a: u8) {
        for y in y1..=y2 {
            for x in x1..=x2 {
                self.put_pixel(x, y, r, g, b, a);
            }
        }
    }
}

#[cfg(windows)]
pub(crate) unsafe fn create_hicon_from_rgba(width: u32, height: u32, rgba: &[u8]) -> *mut std::ffi::c_void {
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let bi = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width as i32,
        biHeight: -(height as i32), // Top-down DIB
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        biSizeImage: 0,
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: 0,
        biClrImportant: 0,
    };

    let hdc = GetDC(0 as _);
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    let hbm_color = CreateDIBSection(
        hdc,
        &bi as *const _ as *const BITMAPINFO,
        DIB_RGB_COLORS,
        &mut bits,
        0 as _,
        0,
    );

    if !bits.is_null() && !hbm_color.is_null() {
        let total_pixels = (width * height) as usize;
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, total_pixels * 4);
        for i in 0..total_pixels {
            let src_idx = i * 4;
            // RGBA -> BGRA
            dst[src_idx] = rgba[src_idx + 2];     // Blue
            dst[src_idx + 1] = rgba[src_idx + 1]; // Green
            dst[src_idx + 2] = rgba[src_idx];     // Red
            dst[src_idx + 3] = rgba[src_idx + 3]; // Alpha
        }
    }

    let mask_bytes = vec![0u8; (((width + 15) / 16) * 2 * height) as usize];
    let hbm_mask = CreateBitmap(width as i32, height as i32, 1, 1, mask_bytes.as_ptr() as _);
    ReleaseDC(0 as _, hdc);

    let mut ii = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };

    let h_icon = CreateIconIndirect(&mut ii);
    if !hbm_color.is_null() {
        DeleteObject(hbm_color as _);
    }
    if !hbm_mask.is_null() {
        DeleteObject(hbm_mask as _);
    }

    h_icon as *mut std::ffi::c_void
}

#[cfg(windows)]
pub fn build_button_icons() -> [isize; 8] {
    let fg = (235, 240, 252, 255);

    // 0: Prev (|◀)
    let mut c_prev = IconCanvas::new(20, 20);
    c_prev.fill_rect(3, 4, 4, 15, fg.0, fg.1, fg.2, fg.3);
    for x in 5..=15 {
        let frac = (x - 5) as f32 / 10.0;
        let y1 = (9.5 - 5.5 * frac).round().max(4.0) as usize;
        let y2 = (10.5 + 5.5 * frac).round().min(15.0) as usize;
        c_prev.fill_rect(x, y1, x, y2, fg.0, fg.1, fg.2, fg.3);
    }

    // 1: Rewind (◀◀)
    let mut c_rew = IconCanvas::new(20, 20);
    for x in 3..=9 {
        let frac = (x - 3) as f32 / 6.0;
        let y1 = (9.5 - 5.0 * frac).round().max(4.0) as usize;
        let y2 = (10.5 + 5.0 * frac).round().min(15.0) as usize;
        c_rew.fill_rect(x, y1, x, y2, fg.0, fg.1, fg.2, fg.3);
    }
    for x in 10..=16 {
        let frac = (x - 10) as f32 / 6.0;
        let y1 = (9.5 - 5.0 * frac).round().max(4.0) as usize;
        let y2 = (10.5 + 5.0 * frac).round().min(15.0) as usize;
        c_rew.fill_rect(x, y1, x, y2, fg.0, fg.1, fg.2, fg.3);
    }

    // 2: Stop (■)
    let mut c_stop = IconCanvas::new(20, 20);
    c_stop.fill_rect(5, 5, 14, 14, fg.0, fg.1, fg.2, fg.3);

    // 3: Play (▶)
    let mut c_play = IconCanvas::new(20, 20);
    for x in 6..=15 {
        let frac = (15 - x) as f32 / 9.0;
        let y1 = (9.5 - 5.5 * frac).round().max(4.0) as usize;
        let y2 = (10.5 + 5.5 * frac).round().min(15.0) as usize;
        c_play.fill_rect(x, y1, x, y2, fg.0, fg.1, fg.2, fg.3);
    }

    // 4: Pause (⏸)
    let mut c_pause = IconCanvas::new(20, 20);
    c_pause.fill_rect(5, 4, 7, 15, fg.0, fg.1, fg.2, fg.3);
    c_pause.fill_rect(12, 4, 14, 15, fg.0, fg.1, fg.2, fg.3);

    // 5: Forward (▶▶)
    let mut c_fwd = IconCanvas::new(20, 20);
    for x in 3..=9 {
        let frac = (9 - x) as f32 / 6.0;
        let y1 = (9.5 - 5.0 * frac).round().max(4.0) as usize;
        let y2 = (10.5 + 5.0 * frac).round().min(15.0) as usize;
        c_fwd.fill_rect(x, y1, x, y2, fg.0, fg.1, fg.2, fg.3);
    }
    for x in 10..=16 {
        let frac = (16 - x) as f32 / 6.0;
        let y1 = (9.5 - 5.0 * frac).round().max(4.0) as usize;
        let y2 = (10.5 + 5.0 * frac).round().min(15.0) as usize;
        c_fwd.fill_rect(x, y1, x, y2, fg.0, fg.1, fg.2, fg.3);
    }

    // 6: Next (▶|)
    let mut c_next = IconCanvas::new(20, 20);
    for x in 4..=14 {
        let frac = (14 - x) as f32 / 10.0;
        let y1 = (9.5 - 5.5 * frac).round().max(4.0) as usize;
        let y2 = (10.5 + 5.5 * frac).round().min(15.0) as usize;
        c_next.fill_rect(x, y1, x, y2, fg.0, fg.1, fg.2, fg.3);
    }
    c_next.fill_rect(15, 4, 16, 15, fg.0, fg.1, fg.2, fg.3);

    // 7: Fullscreen (⤢)
    let mut c_fs = IconCanvas::new(20, 20);
    // Corners: top-left
    c_fs.fill_rect(4, 4, 8, 5, fg.0, fg.1, fg.2, fg.3);
    c_fs.fill_rect(4, 4, 5, 8, fg.0, fg.1, fg.2, fg.3);
    // top-right
    c_fs.fill_rect(11, 4, 15, 5, fg.0, fg.1, fg.2, fg.3);
    c_fs.fill_rect(14, 4, 15, 8, fg.0, fg.1, fg.2, fg.3);
    // bottom-left
    c_fs.fill_rect(4, 14, 8, 15, fg.0, fg.1, fg.2, fg.3);
    c_fs.fill_rect(4, 11, 5, 15, fg.0, fg.1, fg.2, fg.3);
    // bottom-right
    c_fs.fill_rect(11, 14, 15, 15, fg.0, fg.1, fg.2, fg.3);
    c_fs.fill_rect(14, 11, 15, 15, fg.0, fg.1, fg.2, fg.3);

    unsafe {
        [
            create_hicon_from_rgba(20, 20, &c_prev.pixels) as isize,
            create_hicon_from_rgba(20, 20, &c_rew.pixels) as isize,
            create_hicon_from_rgba(20, 20, &c_stop.pixels) as isize,
            create_hicon_from_rgba(20, 20, &c_play.pixels) as isize,
            create_hicon_from_rgba(20, 20, &c_pause.pixels) as isize,
            create_hicon_from_rgba(20, 20, &c_fwd.pixels) as isize,
            create_hicon_from_rgba(20, 20, &c_next.pixels) as isize,
            create_hicon_from_rgba(20, 20, &c_fs.pixels) as isize,
        ]
    }
}

pub struct WindowsTaskbarAdapter {
    pub current_state: TaskbarProgressState,
    pub current_progress: f64,
    p_taskbar: isize,
    com_initialized: bool,
    thumbbar_initialized: bool,
    subclass_attached: bool,
    last_is_paused: bool,
    last_pct: u64,
    last_state: u32,
    last_clip: Option<[i32; 4]>,
    icons: Option<[isize; 8]>,
}

// Note: ITaskbarList3 is an STA COM interface; callers must invoke WindowsTaskbarAdapter
// methods only on the UI thread that initialized COM.
unsafe impl Send for WindowsTaskbarAdapter {}

impl Drop for WindowsTaskbarAdapter {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            if self.p_taskbar != 0 {
                let vtbl = *(self.p_taskbar as *const *const usize);
                let release: unsafe extern "system" fn(this: *mut std::ffi::c_void) -> u32 =
                    std::mem::transmute(*vtbl.add(2));
                let _ = release(self.p_taskbar as *mut std::ffi::c_void);
                self.p_taskbar = 0;
            }
            if let Some(icons) = self.icons.take() {
                for h in icons {
                    if h != 0 {
                        let _ = windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(h as _);
                    }
                }
            }
            if self.com_initialized {
                #[link(name = "ole32")]
                unsafe extern "system" {
                    fn CoUninitialize();
                }
                CoUninitialize();
                self.com_initialized = false;
            }
        }
    }
}

impl Default for WindowsTaskbarAdapter {
    fn default() -> Self {
        Self {
            current_state: TaskbarProgressState::NoProgress,
            current_progress: 0.0,
            p_taskbar: 0,
            com_initialized: false,
            thumbbar_initialized: false,
            subclass_attached: false,
            last_is_paused: true,
            last_pct: 0,
            last_state: 0,
            last_clip: None,
            icons: None,
        }
    }
}

impl WindowsTaskbarAdapter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_thumbbar_initialized(&self) -> bool {
        self.thumbbar_initialized
    }

    #[cfg(windows)]
    fn ensure_taskbar_com(&mut self) -> bool {
        if self.p_taskbar != 0 {
            return true;
        }

        type HRESULT = i32;
        type LPVOID = *mut std::ffi::c_void;

        #[repr(C)]
        struct GUID {
            data1: u32,
            data2: u16,
            data3: u16,
            data4: [u8; 8],
        }

        const CLSID_TASKBAR_LIST: GUID = GUID {
            data1: 0x56FDF344,
            data2: 0xFD6D,
            data3: 0x11D0,
            data4: [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90],
        };
        const IID_ITASKBAR_LIST3: GUID = GUID {
            data1: 0xEA1AFB91,
            data2: 0x9E28,
            data3: 0x4B86,
            data4: [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF],
        };

        #[link(name = "ole32")]
        unsafe extern "system" {
            fn CoInitialize(pv_reserved: LPVOID) -> HRESULT;
            fn CoCreateInstance(
                rclsid: *const GUID,
                p_unk_outer: LPVOID,
                dw_cls_context: u32,
                riid: *const GUID,
                ppv: *mut LPVOID,
            ) -> HRESULT;
        }

        unsafe {
            let co_hr = CoInitialize(std::ptr::null_mut());
            // S_OK (0) and S_FALSE (1) must be balanced with CoUninitialize; RPC_E_CHANGED_MODE (0x80010106) must not.
            if co_hr == 0 || co_hr == 1 {
                self.com_initialized = true;
            }
            let mut ptr: LPVOID = std::ptr::null_mut();
            let hr = CoCreateInstance(
                &CLSID_TASKBAR_LIST,
                std::ptr::null_mut(),
                1, // CLSCTX_INPROC_SERVER
                &IID_ITASKBAR_LIST3,
                &mut ptr,
            );
            if hr == 0 && !ptr.is_null() {
                let vtbl = *(ptr as *const *const usize);
                let hr_init: unsafe extern "system" fn(this: LPVOID) -> HRESULT =
                    std::mem::transmute(*vtbl.add(3));
                let _ = hr_init(ptr);
                self.p_taskbar = ptr as isize;
                true
            } else {
                false
            }
        }
    }

    #[cfg(windows)]
    pub fn init_thumbbar(&mut self, hwnd: isize) {
        if hwnd == 0 || self.thumbbar_initialized {
            return;
        }
        if !self.ensure_taskbar_com() {
            return;
        }

        // 1. Subclass window to intercept WM_COMMAND from taskbar buttons
        if !self.subclass_attached {
            attach_subclass(hwnd);
            self.subclass_attached = true;
        }

        // 2. Prepare button icons
        let icons = self.icons.get_or_insert_with(build_button_icons);

        // 3. Register the 7 thumbnail toolbar buttons (matches Vortex layout)
        let buttons = [
            THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_PREV as u32,
                iBitmap: 0,
                hIcon: icons[0] as *mut std::ffi::c_void,
                szTip: to_wide_chars("Previous Track (Page Up)"),
                dwFlags: THBF_ENABLED,
            },
            THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_REWIND as u32,
                iBitmap: 0,
                hIcon: icons[1] as *mut std::ffi::c_void,
                szTip: to_wide_chars("Rewind 10s (Left Arrow)"),
                dwFlags: THBF_ENABLED,
            },
            THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_STOP as u32,
                iBitmap: 0,
                hIcon: icons[2] as *mut std::ffi::c_void,
                szTip: to_wide_chars("Stop / Return to Home (Ctrl+S / Ctrl+W)"),
                dwFlags: THBF_ENABLED,
            },
            THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_PLAY_PAUSE as u32,
                iBitmap: 0,
                hIcon: icons[3] as *mut std::ffi::c_void, // Initially Play icon
                szTip: to_wide_chars("Play (Space)"),
                dwFlags: THBF_ENABLED,
            },
            THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_FORWARD as u32,
                iBitmap: 0,
                hIcon: icons[5] as *mut std::ffi::c_void,
                szTip: to_wide_chars("Forward 10s (Right Arrow)"),
                dwFlags: THBF_ENABLED,
            },
            THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_NEXT as u32,
                iBitmap: 0,
                hIcon: icons[6] as *mut std::ffi::c_void,
                szTip: to_wide_chars("Next Track (Page Down)"),
                dwFlags: THBF_ENABLED,
            },
            THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_FULLSCREEN as u32,
                iBitmap: 0,
                hIcon: icons[7] as *mut std::ffi::c_void,
                szTip: to_wide_chars("Toggle Fullscreen (Enter)"),
                dwFlags: THBF_ENABLED,
            },
        ];

        unsafe {
            let vtbl = *(self.p_taskbar as *const *const usize);
            // vtbl[4] is AddTab(this, hwnd) - register the undecorated borderless window on the Windows taskbar
            let add_tab: unsafe extern "system" fn(
                this: *mut std::ffi::c_void,
                hwnd: *mut std::ffi::c_void,
            ) -> i32 = std::mem::transmute(*vtbl.add(4));
            let hr_tab = add_tab(
                self.p_taskbar as *mut std::ffi::c_void,
                hwnd as *mut std::ffi::c_void,
            );

            // vtbl[15] is ThumbBarAddButtons(this, hwnd, cButtons, pButton)
            let thumb_add: unsafe extern "system" fn(
                this: *mut std::ffi::c_void,
                hwnd: *mut std::ffi::c_void,
                c_buttons: u32,
                p_button: *const THUMBBUTTON,
            ) -> i32 = std::mem::transmute(*vtbl.add(15));

            let hr = thumb_add(
                self.p_taskbar as *mut std::ffi::c_void,
                hwnd as *mut std::ffi::c_void,
                7,
                buttons.as_ptr(),
            );
            static ATTEMPT_CNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let cnt = ATTEMPT_CNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if cnt < 3 || hr == 0 {
                crate::log_step(&format!("10i. icon handles: {:?}, AddTab: hr=0x{:08X}, ThumbBarAddButtons: hwnd={}, hr=0x{:08X}", icons, hr_tab as u32, hwnd, hr as u32));
            }
            // 0 = S_OK, 0x80010106 = RPC_E_CHANGED_MODE, 0x80070057 = E_INVALIDARG (buttons already present)
            if hr == 0 || hr == 0x80010106_u32 as i32 || hr == 0x80070057_u32 as i32 {
                self.thumbbar_initialized = true;
            } else if cnt >= 20 {
                // Stop retrying after repeated shell rejections, while logging the final HRESULT.
                crate::log_step(&format!("10i. ThumbBarAddButtons gave up after {} attempts: hr=0x{:08X}", cnt + 1, hr as u32));
                self.thumbbar_initialized = true;
            }
        }
    }

    #[cfg(not(windows))]
    pub fn init_thumbbar(&mut self, _hwnd: isize) {}

    #[cfg(windows)]
    pub fn update_thumbbar(&mut self, hwnd: isize, is_paused: bool, _is_idle: bool) {
        if hwnd == 0 || !self.thumbbar_initialized || self.p_taskbar == 0 {
            return;
        }

        if is_paused != self.last_is_paused {
            self.last_is_paused = is_paused;
            let icons = match self.icons {
                Some(ref ic) => ic,
                None => return,
            };

            let play_pause_icon = if is_paused { icons[3] } else { icons[4] };
            let tip = if is_paused { "Play (Space)" } else { "Pause (Space)" };

            let btn = THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: THUMB_CMD_PLAY_PAUSE as u32,
                iBitmap: 0,
                hIcon: play_pause_icon as *mut std::ffi::c_void,
                szTip: to_wide_chars(tip),
                dwFlags: THBF_ENABLED,
            };

            unsafe {
                let vtbl = *(self.p_taskbar as *const *const usize);
                // vtbl[16] is ThumbBarUpdateButtons(this, hwnd, cButtons, pButton)
                let thumb_update: unsafe extern "system" fn(
                    this: *mut std::ffi::c_void,
                    hwnd: *mut std::ffi::c_void,
                    c_buttons: u32,
                    p_button: *const THUMBBUTTON,
                ) -> i32 = std::mem::transmute(*vtbl.add(16));

                let _ = thumb_update(
                    self.p_taskbar as *mut std::ffi::c_void,
                    hwnd as *mut std::ffi::c_void,
                    1,
                    &btn,
                );
            }
        }
    }

    #[cfg(not(windows))]
    pub fn update_thumbbar(&mut self, _hwnd: isize, _is_paused: bool, _is_idle: bool) {}

    #[cfg(windows)]
    pub fn update_progress(
        &mut self,
        hwnd: isize,
        current_sec: f64,
        total_sec: f64,
        is_paused: bool,
        is_idle: bool,
    ) {
        if hwnd == 0 || !self.ensure_taskbar_com() {
            return;
        }

        unsafe {
            let vtbl = *(self.p_taskbar as *const *const usize);
            let set_val: unsafe extern "system" fn(
                this: *mut std::ffi::c_void,
                hwnd: *mut std::ffi::c_void,
                ull_completed: u64,
                ull_total: u64,
            ) -> i32 = std::mem::transmute(*vtbl.add(9));

            let set_state: unsafe extern "system" fn(
                this: *mut std::ffi::c_void,
                hwnd: *mut std::ffi::c_void,
                tbp_flags: u32,
            ) -> i32 = std::mem::transmute(*vtbl.add(10));

            if !total_sec.is_finite() || total_sec <= 0.0 || is_idle {
                if self.last_state != 0 {
                    self.last_state = 0;
                    self.last_pct = 0;
                    let _ = set_state(self.p_taskbar as _, hwnd as _, 0 /* TBPF_NOPROGRESS */);
                }
                return;
            }

            let safe_cur = if current_sec.is_finite() { current_sec.clamp(0.0, total_sec) } else { 0.0 };
            let completed = (safe_cur * 100.0) as u64;
            let total = (total_sec * 100.0) as u64;
            let pct = if total > 0 { (completed * 100) / total } else { 0 };

            // TBPF_NORMAL = 2 (Green), TBPF_PAUSED = 8 (Yellow)
            let prog_state: u32 = if is_paused { 8 } else { 2 };

            if prog_state != self.last_state {
                self.last_state = prog_state;
                let _ = set_state(self.p_taskbar as _, hwnd as _, prog_state);
            }

            if pct != self.last_pct {
                self.last_pct = pct;
                let _ = set_val(self.p_taskbar as _, hwnd as _, completed, total);
            }
        }
    }

    #[cfg(not(windows))]
    pub fn update_progress(
        &mut self,
        _hwnd: isize,
        _current_sec: f64,
        _total_sec: f64,
        _is_paused: bool,
        _is_idle: bool,
    ) {}

    #[cfg(windows)]
    pub fn clear_progress(&mut self, hwnd: isize) {
        if hwnd == 0 || self.p_taskbar == 0 {
            return;
        }
        self.last_state = 0;
        self.last_pct = 0;
        unsafe {
            let vtbl = *(self.p_taskbar as *const *const usize);
            let set_state: unsafe extern "system" fn(
                this: *mut std::ffi::c_void,
                hwnd: *mut std::ffi::c_void,
                tbp_flags: u32,
            ) -> i32 = std::mem::transmute(*vtbl.add(10));
            let _ = set_state(self.p_taskbar as _, hwnd as _, 0);
        }
        self.set_thumbnail_clip(hwnd, None);
    }

    #[cfg(not(windows))]
    pub fn clear_progress(&mut self, _hwnd: isize) {}

    #[cfg(windows)]
    pub fn set_thumbnail_clip(&mut self, hwnd: isize, clip_rect: Option<[i32; 4]>) {
        if hwnd == 0 || !self.ensure_taskbar_com() {
            return;
        }
        if clip_rect == self.last_clip {
            return;
        }
        self.last_clip = clip_rect;

        unsafe {
            use windows_sys::Win32::Foundation::RECT;
            let vtbl = *(self.p_taskbar as *const *const usize);
            // vtbl[20] is SetThumbnailClip(this, hwnd, prcClip)
            let set_clip: unsafe extern "system" fn(
                this: *mut std::ffi::c_void,
                hwnd: *mut std::ffi::c_void,
                prc_clip: *const RECT,
            ) -> i32 = std::mem::transmute(*vtbl.add(20));

            if let Some([left, top, right, bottom]) = clip_rect {
                let rc = RECT { left, top, right, bottom };
                let _ = set_clip(self.p_taskbar as _, hwnd as _, &rc);
            } else {
                let _ = set_clip(self.p_taskbar as _, hwnd as _, std::ptr::null());
            }
        }
    }

    #[cfg(not(windows))]
    pub fn set_thumbnail_clip(&mut self, _hwnd: isize, _clip_rect: Option<[i32; 4]>) {}

    #[cfg(windows)]
    pub fn poll_commands(&mut self) -> Vec<u16> {
        if let Ok(mut q) = THUMB_COMMAND_QUEUE.lock() {
            std::mem::take(&mut *q)
        } else {
            Vec::new()
        }
    }

    #[cfg(not(windows))]
    pub fn poll_commands(&mut self) -> Vec<u16> {
        Vec::new()
    }
}

#[cfg(windows)]
pub fn is_taskbar_autohide() -> bool {
    use windows_sys::Win32::UI::Shell::{SHAppBarMessage, APPBARDATA, ABM_GETSTATE, ABS_AUTOHIDE};
    unsafe {
        let mut abd: APPBARDATA = std::mem::zeroed();
        abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
        let state = SHAppBarMessage(ABM_GETSTATE, &mut abd);
        (state & (ABS_AUTOHIDE as usize)) != 0
    }
}
#[cfg(not(windows))]
pub fn is_taskbar_autohide() -> bool {
    false
}

#[cfg(windows)]
pub fn mark_fullscreen_window(hwnd: isize, fullscreen: bool) {
    if hwnd == 0 {
        return;
    }
    type HRESULT = i32;
    type LPVOID = *mut std::ffi::c_void;
    type HWND = *mut std::ffi::c_void;
    type BOOL = i32;

    #[repr(C)]
    struct GUID {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const CLSID_TASKBAR_LIST: GUID = GUID {
        data1: 0x56FDF344,
        data2: 0xFD6D,
        data3: 0x11D0,
        data4: [0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90],
    };
    const IID_ITASKBAR_LIST3: GUID = GUID {
        data1: 0xEA1AFB91,
        data2: 0x9E28,
        data3: 0x4B86,
        data4: [0x90, 0xE9, 0x9E, 0x9F, 0x8A, 0x5E, 0xEF, 0xAF],
    };

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitialize(pv_reserved: LPVOID) -> HRESULT;
        fn CoUninitialize();
        fn CoCreateInstance(
            rclsid: *const GUID,
            p_unk_outer: LPVOID,
            dw_cls_context: u32,
            riid: *const GUID,
            ppv: *mut LPVOID,
        ) -> HRESULT;
    }

    unsafe {
        let hr_co = CoInitialize(std::ptr::null_mut());
        // S_OK (0) and S_FALSE (1) both increment the thread COM init count and require CoUninitialize.
        let should_uninit = hr_co == 0 || hr_co == 1;
        let mut p_taskbar: LPVOID = std::ptr::null_mut();
        let hr = CoCreateInstance(
            &CLSID_TASKBAR_LIST,
            std::ptr::null_mut(),
            1, // CLSCTX_INPROC_SERVER
            &IID_ITASKBAR_LIST3,
            &mut p_taskbar,
        );
        if hr == 0 && !p_taskbar.is_null() {
            let vtbl = *(p_taskbar as *const *const usize);
            // vtbl[3] is HrInit
            let hr_init: unsafe extern "system" fn(this: LPVOID) -> HRESULT =
                std::mem::transmute(*vtbl.add(3));
            let _ = hr_init(p_taskbar);
            // vtbl[8] is MarkFullscreenWindow(this, hwnd, fFullscreen)
            let mark_fs: unsafe extern "system" fn(this: LPVOID, hwnd: HWND, f_fullscreen: BOOL) -> HRESULT =
                std::mem::transmute(*vtbl.add(8));
            let _ = mark_fs(p_taskbar, hwnd as HWND, if fullscreen { 1 } else { 0 });
            // vtbl[2] is Release
            let release: unsafe extern "system" fn(this: LPVOID) -> u32 =
                std::mem::transmute(*vtbl.add(2));
            let _ = release(p_taskbar);
        }
        if should_uninit {
            CoUninitialize();
        }
    }
}
#[cfg(not(windows))]
pub fn mark_fullscreen_window(_hwnd: isize, _fullscreen: bool) {}
#[cfg(not(windows))]
pub fn set_active_aspect_ratio(_ratio: f32, _extra_width_px: u32, _extra_height_px: u32) {}
#[cfg(not(windows))]
pub fn set_lock_aspect_ratio(_lock: bool) {}
#[cfg(not(windows))]
pub fn get_active_aspect_ratio() -> f32 { 0.0 }
#[cfg(not(windows))]
pub fn is_in_modal_size() -> bool { false }

#[cfg(windows)]
pub fn get_system_refresh_rate() -> u32 {
    use windows_sys::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
    unsafe {
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0 {
            if dm.dmDisplayFrequency >= 30 {
                return dm.dmDisplayFrequency;
            }
        }
    }
    60
}

#[cfg(not(windows))]
pub fn get_system_refresh_rate() -> u32 {
    60
}

