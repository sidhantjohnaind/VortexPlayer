#![allow(dead_code)]

use libloading::{Library, Symbol};
use std::ffi::{c_char, c_int, c_void};
use std::path::PathBuf;
use std::sync::Arc;

pub const MPV_FORMAT_NONE: c_int = 0;
pub const MPV_FORMAT_STRING: c_int = 1;
pub const MPV_FORMAT_OSD_STRING: c_int = 2;
pub const MPV_FORMAT_FLAG: c_int = 3;
pub const MPV_FORMAT_INT64: c_int = 4;
pub const MPV_FORMAT_DOUBLE: c_int = 5;
pub const MPV_FORMAT_NODE: c_int = 6;
pub const MPV_FORMAT_NODE_ARRAY: c_int = 7;
pub const MPV_FORMAT_NODE_MAP: c_int = 8;
pub const MPV_FORMAT_BYTE_ARRAY: c_int = 9;

pub const MPV_EVENT_NONE: c_int = 0;
pub const MPV_EVENT_SHUTDOWN: c_int = 1;
pub const MPV_EVENT_LOG_MESSAGE: c_int = 2;
pub const MPV_EVENT_GET_PROPERTY_REPLY: c_int = 3;
pub const MPV_EVENT_SET_PROPERTY_REPLY: c_int = 4;
pub const MPV_EVENT_COMMAND_REPLY: c_int = 5;
pub const MPV_EVENT_START_FILE: c_int = 6;
pub const MPV_EVENT_END_FILE: c_int = 7;
pub const MPV_EVENT_FILE_LOADED: c_int = 8;
pub const MPV_EVENT_CLIENT_MESSAGE: c_int = 16;
pub const MPV_EVENT_VIDEO_RECONFIG: c_int = 17;
pub const MPV_EVENT_AUDIO_RECONFIG: c_int = 18;
pub const MPV_EVENT_SEEK: c_int = 20;
pub const MPV_EVENT_PLAYBACK_RESTART: c_int = 21;
pub const MPV_EVENT_PROPERTY_CHANGE: c_int = 22;

// mpv_end_file_reason (see mpv/client.h). Note that 1 is intentionally unused.
pub const MPV_END_FILE_REASON_EOF: c_int = 0;
pub const MPV_END_FILE_REASON_STOP: c_int = 2;
pub const MPV_END_FILE_REASON_QUIT: c_int = 3;
pub const MPV_END_FILE_REASON_ERROR: c_int = 4;
pub const MPV_END_FILE_REASON_REDIRECT: c_int = 5;

#[repr(C)]
pub struct MpvEvent {
    pub event_id: c_int,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvEventProperty {
    pub name: *const c_char,
    pub format: c_int,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvEventEndFile {
    pub reason: c_int,
    pub error: c_int,
    pub playlist_entry_id: i64,
    pub playlist_insert_id: i64,
    pub playlist_insert_num_entries: c_int,
}

pub type FnMpvCreate = unsafe extern "C" fn() -> *mut c_void;
pub type FnMpvInitialize = unsafe extern "C" fn(ctx: *mut c_void) -> c_int;
pub type FnMpvDestroy = unsafe extern "C" fn(ctx: *mut c_void);
pub type FnMpvTerminateDestroy = unsafe extern "C" fn(ctx: *mut c_void);
pub type FnMpvCommand = unsafe extern "C" fn(ctx: *mut c_void, args: *mut *const c_char) -> c_int;
pub type FnMpvCommandString = unsafe extern "C" fn(ctx: *mut c_void, args: *const c_char) -> c_int;
pub type FnMpvSetOption = unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char, format: c_int, data: *mut c_void) -> c_int;
pub type FnMpvSetOptionString = unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char, data: *const c_char) -> c_int;
pub type FnMpvGetProperty = unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char, format: c_int, data: *mut c_void) -> c_int;
pub type FnMpvGetPropertyString = unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_char;
pub type FnMpvSetProperty = unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char, format: c_int, data: *mut c_void) -> c_int;
pub type FnMpvSetPropertyString = unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char, data: *const c_char) -> c_int;
pub type FnMpvObserveProperty = unsafe extern "C" fn(ctx: *mut c_void, reply_userdata: u64, name: *const c_char, format: c_int) -> c_int;
pub type FnMpvUnobserveProperty = unsafe extern "C" fn(ctx: *mut c_void, registered_reply_userdata: u64) -> c_int;
pub type FnMpvFree = unsafe extern "C" fn(data: *mut c_void);
pub type FnMpvWaitEvent = unsafe extern "C" fn(ctx: *mut c_void, timeout: f64) -> *mut MpvEvent;
pub type FnMpvEventName = unsafe extern "C" fn(event_id: c_int) -> *const c_char;
pub type FnMpvErrorString = unsafe extern "C" fn(error: c_int) -> *const c_char;

pub const MPV_RENDER_PARAM_INVALID: i32 = 0;
pub const MPV_RENDER_PARAM_API_TYPE: i32 = 1;
pub const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: i32 = 2;
pub const MPV_RENDER_PARAM_OPENGL_FBO: i32 = 3;
pub const MPV_RENDER_PARAM_FLIP_Y: i32 = 4;
pub const MPV_RENDER_PARAM_DEPTH: i32 = 5;
pub const MPV_RENDER_PARAM_ICC_PROFILE: i32 = 6;
pub const MPV_RENDER_PARAM_AMBIENT_LIGHT: i32 = 7;
pub const MPV_RENDER_PARAM_X11_DISPLAY: i32 = 8;
pub const MPV_RENDER_PARAM_WL_DISPLAY: i32 = 9;
pub const MPV_RENDER_PARAM_ADVANCED_CONTROL: i32 = 10;
pub const MPV_RENDER_PARAM_NEXT_FRAME_INFO: i32 = 11;
pub const MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME: i32 = 12;
pub const MPV_RENDER_PARAM_SKIP_RENDERING: i32 = 13;

pub const MPV_RENDER_API_TYPE_OPENGL: &[u8] = b"opengl\0";

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MpvRenderParam {
    pub type_: i32,
    pub data: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MpvOpenglInitParams {
    pub get_proc_address: Option<unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void>,
    pub get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct MpvOpenglFbo {
    pub fbo: i32,
    pub w: i32,
    pub h: i32,
    pub internal_format: i32,
}

pub type FnMpvRenderContextCreate = unsafe extern "C" fn(res: *mut *mut c_void, mpv: *mut c_void, params: *mut MpvRenderParam) -> c_int;
pub type FnMpvRenderContextSetUpdateCallback = unsafe extern "C" fn(ctx: *mut c_void, callback: Option<unsafe extern "C" fn(cb_ctx: *mut c_void)>, callback_ctx: *mut c_void);
pub type FnMpvRenderContextUpdate = unsafe extern "C" fn(ctx: *mut c_void) -> u64;
pub type FnMpvRenderContextRender = unsafe extern "C" fn(ctx: *mut c_void, params: *mut MpvRenderParam) -> c_int;
pub type FnMpvRenderContextReportSwap = unsafe extern "C" fn(ctx: *mut c_void);
pub type FnMpvRenderContextFree = unsafe extern "C" fn(ctx: *mut c_void);

#[derive(Clone)]
pub struct MpvFfi {
    _lib: Arc<Library>,
    pub mpv_create: FnMpvCreate,
    pub mpv_initialize: FnMpvInitialize,
    pub mpv_destroy: FnMpvDestroy,
    pub mpv_terminate_destroy: FnMpvTerminateDestroy,
    pub mpv_command: FnMpvCommand,
    pub mpv_command_string: FnMpvCommandString,
    pub mpv_set_option: FnMpvSetOption,
    pub mpv_set_option_string: FnMpvSetOptionString,
    pub mpv_get_property: FnMpvGetProperty,
    pub mpv_get_property_string: FnMpvGetPropertyString,
    pub mpv_set_property: FnMpvSetProperty,
    pub mpv_set_property_string: FnMpvSetPropertyString,
    pub mpv_observe_property: FnMpvObserveProperty,
    pub mpv_unobserve_property: FnMpvUnobserveProperty,
    pub mpv_free: FnMpvFree,
    pub mpv_wait_event: FnMpvWaitEvent,
    pub mpv_event_name: FnMpvEventName,
    pub mpv_error_string: FnMpvErrorString,
    pub mpv_render_context_create: FnMpvRenderContextCreate,
    pub mpv_render_context_set_update_callback: FnMpvRenderContextSetUpdateCallback,
    pub mpv_render_context_update: FnMpvRenderContextUpdate,
    pub mpv_render_context_render: FnMpvRenderContextRender,
    pub mpv_render_context_report_swap: FnMpvRenderContextReportSwap,
    pub mpv_render_context_free: FnMpvRenderContextFree,
}

impl MpvFfi {
    pub fn find_mpv_dll() -> Result<PathBuf, String> {
        #[cfg(target_os = "windows")]
        let search_paths = vec![
            PathBuf::from("libmpv-2.dll"),
            PathBuf::from("mpv-dev/libmpv-2.dll"),
            PathBuf::from("target/debug/libmpv-2.dll"),
            PathBuf::from("target/release/libmpv-2.dll"),
            PathBuf::from("libmpv-1.dll"),
            PathBuf::from("mpv-2.dll"),
            PathBuf::from("mpv-1.dll"),
        ];

        #[cfg(target_os = "linux")]
        let search_paths = vec![
            PathBuf::from("libmpv.so.2"),
            PathBuf::from("libmpv.so.1"),
            PathBuf::from("libmpv.so"),
            // Debian / Ubuntu x86_64
            PathBuf::from("/lib/x86_64-linux-gnu/libmpv.so.2"),
            PathBuf::from("/lib/x86_64-linux-gnu/libmpv.so.1"),
            PathBuf::from("/lib/x86_64-linux-gnu/libmpv.so"),
            PathBuf::from("/usr/lib/x86_64-linux-gnu/libmpv.so.2"),
            PathBuf::from("/usr/lib/x86_64-linux-gnu/libmpv.so.1"),
            PathBuf::from("/usr/lib/x86_64-linux-gnu/libmpv.so"),
            // Fedora / RHEL / Rocky / Alma / openSUSE
            PathBuf::from("/usr/lib64/libmpv.so.2"),
            PathBuf::from("/usr/lib64/libmpv.so.1"),
            PathBuf::from("/usr/lib64/libmpv.so"),
            PathBuf::from("/lib64/libmpv.so.2"),
            PathBuf::from("/lib64/libmpv.so.1"),
            // Debian / Ubuntu multiarch (ARM64, ARMv7, RISC-V)
            PathBuf::from("/usr/lib/aarch64-linux-gnu/libmpv.so.2"),
            PathBuf::from("/usr/lib/aarch64-linux-gnu/libmpv.so.1"),
            PathBuf::from("/lib/aarch64-linux-gnu/libmpv.so.2"),
            PathBuf::from("/usr/lib/arm-linux-gnueabihf/libmpv.so.2"),
            PathBuf::from("/usr/lib/arm-linux-gnueabihf/libmpv.so.1"),
            PathBuf::from("/usr/lib/riscv64-linux-gnu/libmpv.so.2"),
            PathBuf::from("/usr/lib/riscv64-linux-gnu/libmpv.so.1"),
            // Arch / Void / Alpine / Gentoo / generic
            PathBuf::from("/usr/lib/libmpv.so.2"),
            PathBuf::from("/usr/lib/libmpv.so.1"),
            PathBuf::from("/usr/lib/libmpv.so"),
            PathBuf::from("/lib/libmpv.so.2"),
            PathBuf::from("/lib/libmpv.so"),
            PathBuf::from("/usr/local/lib64/libmpv.so.2"),
            PathBuf::from("/usr/local/lib/libmpv.so.2"),
            PathBuf::from("/usr/local/lib/libmpv.so"),
            // Flatpak bundle
            PathBuf::from("/app/lib/libmpv.so.2"),
            PathBuf::from("/app/lib/libmpv.so.1"),
            PathBuf::from("/app/lib/libmpv.so"),
            // NixOS
            PathBuf::from("/run/current-system/sw/lib/libmpv.so.2"),
            PathBuf::from("/run/current-system/sw/lib/libmpv.so"),
        ];

        #[cfg(target_os = "macos")]
        let search_paths = vec![
            PathBuf::from("libmpv.2.dylib"),
            PathBuf::from("libmpv.dylib"),
            PathBuf::from("/opt/homebrew/lib/libmpv.2.dylib"),
            PathBuf::from("/opt/homebrew/lib/libmpv.dylib"),
            PathBuf::from("/usr/local/lib/libmpv.2.dylib"),
            PathBuf::from("/usr/local/lib/libmpv.dylib"),
            PathBuf::from("/opt/local/lib/libmpv.2.dylib"),
            PathBuf::from("/opt/local/lib/libmpv.dylib"),
        ];

        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        let search_paths: Vec<PathBuf> = Vec::new();

        // Check relative to current exe
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                #[cfg(target_os = "windows")]
                let exe_candidates = [
                    exe_dir.join("libmpv-2.dll"),
                    exe_dir.join("libmpv-1.dll"),
                    exe_dir.join("mpv-dev").join("libmpv-2.dll"),
                ];

                #[cfg(target_os = "linux")]
                let exe_candidates = [
                    exe_dir.join("libmpv.so.2"),
                    exe_dir.join("libmpv.so.1"),
                    exe_dir.join("libmpv.so"),
                ];

                #[cfg(target_os = "macos")]
                let exe_candidates = [
                    exe_dir.join("libmpv.2.dylib"),
                    exe_dir.join("libmpv.dylib"),
                    exe_dir.join("../Frameworks/libmpv.2.dylib"),
                    exe_dir.join("../Frameworks/libmpv.dylib"),
                ];

                #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
                let exe_candidates: [PathBuf; 0] = [];

                for candidate in &exe_candidates {
                    if candidate.exists() {
                        return Ok(candidate.clone());
                    }
                }
            }
        }

        #[cfg(target_os = "windows")]
        if let Some(local_data) = dirs::data_local_dir() {
            let fallback = local_data.join("VortexPlayer").join("libmpv-2.dll");
            if fallback.exists() {
                return Ok(fallback);
            }
        }

        // Check relative paths
        for path in &search_paths {
            if path.exists() {
                return Ok(path.clone());
            }
        }

        #[cfg(target_os = "windows")]
        return Ok(PathBuf::from("libmpv-2.dll"));

        #[cfg(target_os = "linux")]
        return Ok(PathBuf::from("libmpv.so.2"));

        #[cfg(target_os = "macos")]
        return Ok(PathBuf::from("libmpv.2.dylib"));

        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        Ok(PathBuf::from("libmpv.so"))
    }

    pub fn load() -> Result<Self, String> {
        let dll_path = Self::find_mpv_dll()?;
        let lib = unsafe {
            Library::new(&dll_path)
                .map_err(|e| format!("Failed to load mpv library at {:?}: {}", dll_path, e))?
        };
        let lib = Arc::new(lib);

        unsafe {
            let mpv_create: Symbol<FnMpvCreate> = lib.get(b"mpv_create\0")
                .map_err(|e| format!("Symbol mpv_create not found: {}", e))?;
            let mpv_initialize: Symbol<FnMpvInitialize> = lib.get(b"mpv_initialize\0")
                .map_err(|e| format!("Symbol mpv_initialize not found: {}", e))?;
            let mpv_destroy: Symbol<FnMpvDestroy> = lib.get(b"mpv_destroy\0")
                .map_err(|e| format!("Symbol mpv_destroy not found: {}", e))?;
            let mpv_terminate_destroy: Symbol<FnMpvTerminateDestroy> = lib.get(b"mpv_terminate_destroy\0")
                .map_err(|e| format!("Symbol mpv_terminate_destroy not found: {}", e))?;
            let mpv_command: Symbol<FnMpvCommand> = lib.get(b"mpv_command\0")
                .map_err(|e| format!("Symbol mpv_command not found: {}", e))?;
            let mpv_command_string: Symbol<FnMpvCommandString> = lib.get(b"mpv_command_string\0")
                .map_err(|e| format!("Symbol mpv_command_string not found: {}", e))?;
            let mpv_set_option: Symbol<FnMpvSetOption> = lib.get(b"mpv_set_option\0")
                .map_err(|e| format!("Symbol mpv_set_option not found: {}", e))?;
            let mpv_set_option_string: Symbol<FnMpvSetOptionString> = lib.get(b"mpv_set_option_string\0")
                .map_err(|e| format!("Symbol mpv_set_option_string not found: {}", e))?;
            let mpv_get_property: Symbol<FnMpvGetProperty> = lib.get(b"mpv_get_property\0")
                .map_err(|e| format!("Symbol mpv_get_property not found: {}", e))?;
            let mpv_get_property_string: Symbol<FnMpvGetPropertyString> = lib.get(b"mpv_get_property_string\0")
                .map_err(|e| format!("Symbol mpv_get_property_string not found: {}", e))?;
            let mpv_set_property: Symbol<FnMpvSetProperty> = lib.get(b"mpv_set_property\0")
                .map_err(|e| format!("Symbol mpv_set_property not found: {}", e))?;
            let mpv_set_property_string: Symbol<FnMpvSetPropertyString> = lib.get(b"mpv_set_property_string\0")
                .map_err(|e| format!("Symbol mpv_set_property_string not found: {}", e))?;
            let mpv_observe_property: Symbol<FnMpvObserveProperty> = lib.get(b"mpv_observe_property\0")
                .map_err(|e| format!("Symbol mpv_observe_property not found: {}", e))?;
            let mpv_unobserve_property: Symbol<FnMpvUnobserveProperty> = lib.get(b"mpv_unobserve_property\0")
                .map_err(|e| format!("Symbol mpv_unobserve_property not found: {}", e))?;
            let mpv_free: Symbol<FnMpvFree> = lib.get(b"mpv_free\0")
                .map_err(|e| format!("Symbol mpv_free not found: {}", e))?;
            let mpv_wait_event: Symbol<FnMpvWaitEvent> = lib.get(b"mpv_wait_event\0")
                .map_err(|e| format!("Symbol mpv_wait_event not found: {}", e))?;
            let mpv_event_name: Symbol<FnMpvEventName> = lib.get(b"mpv_event_name\0")
                .map_err(|e| format!("Symbol mpv_event_name not found: {}", e))?;
            let mpv_error_string: Symbol<FnMpvErrorString> = lib.get(b"mpv_error_string\0")
                .map_err(|e| format!("Symbol mpv_error_string not found: {}", e))?;

            let mpv_render_context_create: Symbol<FnMpvRenderContextCreate> = lib.get(b"mpv_render_context_create\0")
                .map_err(|e| format!("Symbol mpv_render_context_create not found: {}", e))?;
            let mpv_render_context_set_update_callback: Symbol<FnMpvRenderContextSetUpdateCallback> = lib.get(b"mpv_render_context_set_update_callback\0")
                .map_err(|e| format!("Symbol mpv_render_context_set_update_callback not found: {}", e))?;
            let mpv_render_context_update: Symbol<FnMpvRenderContextUpdate> = lib.get(b"mpv_render_context_update\0")
                .map_err(|e| format!("Symbol mpv_render_context_update not found: {}", e))?;
            let mpv_render_context_render: Symbol<FnMpvRenderContextRender> = lib.get(b"mpv_render_context_render\0")
                .map_err(|e| format!("Symbol mpv_render_context_render not found: {}", e))?;
            let mpv_render_context_report_swap: Symbol<FnMpvRenderContextReportSwap> = lib.get(b"mpv_render_context_report_swap\0")
                .map_err(|e| format!("Symbol mpv_render_context_report_swap not found: {}", e))?;
            let mpv_render_context_free: Symbol<FnMpvRenderContextFree> = lib.get(b"mpv_render_context_free\0")
                .map_err(|e| format!("Symbol mpv_render_context_free not found: {}", e))?;

            Ok(Self {
                mpv_create: *mpv_create,
                mpv_initialize: *mpv_initialize,
                mpv_destroy: *mpv_destroy,
                mpv_terminate_destroy: *mpv_terminate_destroy,
                mpv_command: *mpv_command,
                mpv_command_string: *mpv_command_string,
                mpv_set_option: *mpv_set_option,
                mpv_set_option_string: *mpv_set_option_string,
                mpv_get_property: *mpv_get_property,
                mpv_get_property_string: *mpv_get_property_string,
                mpv_set_property: *mpv_set_property,
                mpv_set_property_string: *mpv_set_property_string,
                mpv_observe_property: *mpv_observe_property,
                mpv_unobserve_property: *mpv_unobserve_property,
                mpv_free: *mpv_free,
                mpv_wait_event: *mpv_wait_event,
                mpv_event_name: *mpv_event_name,
                mpv_error_string: *mpv_error_string,
                mpv_render_context_create: *mpv_render_context_create,
                mpv_render_context_set_update_callback: *mpv_render_context_set_update_callback,
                mpv_render_context_update: *mpv_render_context_update,
                mpv_render_context_render: *mpv_render_context_render,
                mpv_render_context_report_swap: *mpv_render_context_report_swap,
                mpv_render_context_free: *mpv_render_context_free,
                _lib: lib,
            })
        }
    }
}

#[cfg(windows)]
pub unsafe extern "C" fn get_proc_address_mpv(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    if name.is_null() {
        return std::ptr::null_mut();
    }
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
    type FnwglGetProcAddress = unsafe extern "system" fn(*const c_char) -> *mut c_void;
    static mut WGL_GET_PROC: Option<FnwglGetProcAddress> = None;
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| unsafe {
        let opengl32 = GetModuleHandleA(b"opengl32.dll\0".as_ptr());
        if !opengl32.is_null() {
            if let Some(proc) = GetProcAddress(opengl32, b"wglGetProcAddress\0".as_ptr()) {
                WGL_GET_PROC = Some(std::mem::transmute(proc));
            }
        }
    });

    unsafe {
        if let Some(wgl_get_proc) = WGL_GET_PROC {
            let p = wgl_get_proc(name);
            let val = p as usize;
            if val > 3 && (p as isize) != -1 {
                return p;
            }
        }

        let opengl32 = GetModuleHandleA(b"opengl32.dll\0".as_ptr());
        if !opengl32.is_null() {
            if let Some(proc) = GetProcAddress(opengl32, name as *const u8) {
                return proc as *mut c_void;
            }
        }
    }

    std::ptr::null_mut()
}

#[cfg(not(windows))]
pub unsafe extern "C" fn get_proc_address_mpv(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    use std::ffi::CStr;
    use std::sync::OnceLock;

    if name.is_null() {
        return std::ptr::null_mut();
    }

    let name_bytes = unsafe { CStr::from_ptr(name).to_bytes_with_nul() };

    // macOS: OpenGL entry points live in OpenGL.framework, not in EGL/GLX.
    #[cfg(target_os = "macos")]
    {
        static GL_FRAMEWORK: OnceLock<Option<libloading::Library>> = OnceLock::new();
        let framework = GL_FRAMEWORK.get_or_init(|| unsafe {
            libloading::Library::new("/System/Library/Frameworks/OpenGL.framework/OpenGL").ok()
        });

        if let Some(lib) = framework {
            if let Ok(sym) = unsafe { lib.get::<*mut c_void>(name_bytes) } {
                let p = *sym;
                if !p.is_null() {
                    return p;
                }
            }
        }

        unsafe extern "C" {
            fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        }
        // Darwin's RTLD_DEFAULT is (void *)-2, unlike glibc where it is NULL.
        const RTLD_DEFAULT: isize = -2;
        return unsafe { dlsym(RTLD_DEFAULT as *mut c_void, name) };
    }

    #[cfg(not(target_os = "macos"))]
    {
        type FnGetProc = unsafe extern "C" fn(*const c_char) -> *mut c_void;

        struct GlLookups {
            egl_get_proc: Option<FnGetProc>,
            glx_get_proc: Option<FnGetProc>,
            lib_gl: Option<libloading::Library>,
            lib_opengl: Option<libloading::Library>,
            lib_gles: Option<libloading::Library>,
            lib_egl: Option<libloading::Library>,
        }

        // Keep libraries alive for the lifetime of the process
        static LOOKUPS: OnceLock<GlLookups> = OnceLock::new();
        let l = LOOKUPS.get_or_init(|| unsafe {
            let lib_egl = libloading::Library::new("libEGL.so.1")
                .or_else(|_| libloading::Library::new("libEGL.so"))
                .ok();
            let egl_get_proc = lib_egl
                .as_ref()
                .and_then(|lib| lib.get::<FnGetProc>(b"eglGetProcAddress\0").ok())
                .map(|s| *s);

            let lib_gl = libloading::Library::new("libGL.so.1")
                .or_else(|_| libloading::Library::new("libGL.so"))
                .ok();
            let glx_get_proc = lib_gl
                .as_ref()
                .and_then(|lib| {
                    lib.get::<FnGetProc>(b"glXGetProcAddressARB\0")
                        .or_else(|_| lib.get::<FnGetProc>(b"glXGetProcAddress\0"))
                        .ok()
                })
                .map(|s| *s);

            let lib_opengl = libloading::Library::new("libOpenGL.so.0")
                .or_else(|_| libloading::Library::new("libOpenGL.so"))
                .ok();

            let lib_gles = libloading::Library::new("libGLESv2.so.2")
                .or_else(|_| libloading::Library::new("libGLESv2.so"))
                .ok();

            GlLookups {
                egl_get_proc,
                glx_get_proc,
                lib_gl,
                lib_opengl,
                lib_gles,
                lib_egl,
            }
        });

        let prefer_glx = std::env::var_os("WAYLAND_DISPLAY").is_none()
            && std::env::var_os("WINIT_UNIX_BACKEND").is_none_or(|b| b == "x11");

        if prefer_glx {
            if let Some(glx_fn) = l.glx_get_proc {
                let p = unsafe { glx_fn(name) };
                if !p.is_null() {
                    return p;
                }
            }
            if let Some(egl_fn) = l.egl_get_proc {
                let p = unsafe { egl_fn(name) };
                if !p.is_null() {
                    return p;
                }
            }
        } else {
            if let Some(egl_fn) = l.egl_get_proc {
                let p = unsafe { egl_fn(name) };
                if !p.is_null() {
                    return p;
                }
            }
            if let Some(glx_fn) = l.glx_get_proc {
                let p = unsafe { glx_fn(name) };
                if !p.is_null() {
                    return p;
                }
            }
        }

        for maybe_lib in [&l.lib_gl, &l.lib_opengl, &l.lib_gles, &l.lib_egl] {
            if let Some(lib) = maybe_lib {
                if let Ok(sym) = unsafe { lib.get::<*mut c_void>(name_bytes) } {
                    let p = *sym;
                    if !p.is_null() {
                        return p;
                    }
                }
            }
        }

        unsafe extern "C" {
            fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        }
        unsafe { dlsym(std::ptr::null_mut(), name) }
    }
}
