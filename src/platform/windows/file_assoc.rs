#![allow(dead_code, non_snake_case)]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

pub const VIDEO_EXTENSIONS: &[&str] = &[
    ".mkv", ".mp4", ".avi", ".mov", ".wmv", ".webm", ".flv", ".ts", ".m2ts", ".m4v", ".mpg", ".mpeg", ".3gp", ".ogv",
];

pub const AUDIO_EXTENSIONS: &[&str] = &[
    ".mp3", ".flac", ".wav", ".m4a", ".aac", ".ogg", ".opus", ".wma", ".alac", ".ape", ".mka",
];

pub const PLAYLIST_EXTENSIONS: &[&str] = &[".m3u", ".m3u8", ".dpl", ".pls"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssocCategory {
    Video,
    Audio,
    Playlists,
    All,
}

const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001
const KEY_READ: u32 = 0x20019;
const KEY_WRITE: u32 = 0x20006;
const REG_SZ: u32 = 1;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegCreateKeyExW(
        hKey: isize,
        lpSubKey: *const u16,
        Reserved: u32,
        lpClass: *mut u16,
        dwOptions: u32,
        samDesired: u32,
        lpSecurityAttributes: *const std::ffi::c_void,
        phkResult: *mut isize,
        lpdwDisposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hKey: isize,
        lpValueName: *const u16,
        Reserved: u32,
        dwType: u32,
        lpData: *const u8,
        cbData: u32,
    ) -> i32;
    fn RegCloseKey(hKey: isize) -> i32;
    fn RegDeleteTreeW(hKey: isize, lpSubKey: *const u16) -> i32;
    fn RegDeleteValueW(hKey: isize, lpValueName: *const u16) -> i32;
    fn RegOpenKeyExW(hKey: isize, lpSubKey: *const u16, ulOptions: u32, samDesired: u32, phkResult: *mut isize) -> i32;
    fn RegQueryValueExW(
        hKey: isize,
        lpValueName: *const u16,
        lpReserved: *const u32,
        lpType: *mut u32,
        lpData: *mut u8,
        lpcbData: *mut u32,
    ) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHChangeNotify(wEventId: i32, uFlags: u32, dwItem1: *const std::ffi::c_void, dwItem2: *const std::ffi::c_void);
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

unsafe fn set_hkcu_sz(subkey: &str, value_name: Option<&str>, data: &str) -> Result<(), String> {
    let subkey_w = to_wide(subkey);
    let mut hkey: isize = 0;
    let res = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            std::ptr::null_mut(),
            0,
            KEY_WRITE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        )
    };
    if res != 0 {
        return Err(format!("RegCreateKeyExW failed ({}): {}", res, subkey));
    }
    let val_w = value_name.map(to_wide);
    let data_w = to_wide(data);
    let set_res = unsafe {
        RegSetValueExW(
            hkey,
            val_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
            0,
            REG_SZ,
            data_w.as_ptr() as *const u8,
            (data_w.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(hkey) };
    if set_res != 0 {
        return Err(format!("RegSetValueExW failed ({}): {}", set_res, subkey));
    }
    Ok(())
}

unsafe fn delete_hkcu_tree(subkey: &str) {
    let subkey_w = to_wide(subkey);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, subkey_w.as_ptr());
    }
}

unsafe fn delete_hkcu_value(subkey: &str, value_name: &str) {
    let subkey_w = to_wide(subkey);
    let mut hkey: isize = 0;
    let res = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, KEY_WRITE, &mut hkey) };
    if res == 0 {
        let val_w = to_wide(value_name);
        unsafe {
            let _ = RegDeleteValueW(hkey, val_w.as_ptr());
            let _ = RegCloseKey(hkey);
        }
    }
}

unsafe fn hkcu_default_is_empty(subkey: &str) -> bool {
    let subkey_w = to_wide(subkey);
    let mut hkey: isize = 0;
    let res = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, KEY_READ, &mut hkey) };
    if res != 0 {
        return true;
    }
    let mut val_type: u32 = 0;
    let mut buf = [0u16; 128];
    let mut buf_bytes = (buf.len() * 2) as u32;
    let qres = unsafe {
        RegQueryValueExW(
            hkey,
            std::ptr::null(),
            std::ptr::null(),
            &mut val_type,
            buf.as_mut_ptr() as *mut u8,
            &mut buf_bytes,
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if qres != 0 || val_type != REG_SZ {
        return true;
    }
    let units = (buf_bytes as usize / 2).min(buf.len());
    let len = buf[..units].iter().position(|&c| c == 0).unwrap_or(units);
    let current = String::from_utf16_lossy(&buf[..len]);
    current.is_empty() || current.starts_with("VortexPlayer.")
}

unsafe fn delete_hkcu_default_if_eq(subkey: &str, expected_prog_id: &str) {
    let subkey_w = to_wide(subkey);
    let mut hkey: isize = 0;
    let res = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey_w.as_ptr(), 0, KEY_READ | KEY_WRITE, &mut hkey) };
    if res != 0 {
        return;
    }
    let mut val_type: u32 = 0;
    let mut buf = [0u16; 128];
    let mut buf_bytes = (buf.len() * 2) as u32;
    let qres = unsafe {
        RegQueryValueExW(
            hkey,
            std::ptr::null(),
            std::ptr::null(),
            &mut val_type,
            buf.as_mut_ptr() as *mut u8,
            &mut buf_bytes,
        )
    };
    if qres == 0 && val_type == REG_SZ {
        let units = (buf_bytes as usize / 2).min(buf.len());
        let len = buf[..units].iter().position(|&c| c == 0).unwrap_or(units);
        let current = String::from_utf16_lossy(&buf[..len]);
        if current == expected_prog_id {
            unsafe {
                let _ = RegDeleteValueW(hkey, std::ptr::null());
            }
        }
    }
    unsafe {
        let _ = RegCloseKey(hkey);
    }
}

fn register_progid(prog_id: &str, description: &str, exe_str: &str, icon_index: u32) -> Result<(), String> {
    let base = format!("Software\\Classes\\{}", prog_id);
    unsafe {
        set_hkcu_sz(&base, None, description)?;
        set_hkcu_sz(&format!("{}\\DefaultIcon", base), None, &format!("\"{}\",{}", exe_str, icon_index))?;
        set_hkcu_sz(
            &format!("{}\\shell\\open\\command", base),
            None,
            &format!("\"{}\" \"%1\"", exe_str),
        )?;
        set_hkcu_sz(&format!("{}\\shell\\enqueue", base), None, "Enqueue in VortexPlayer")?;
        set_hkcu_sz(
            &format!("{}\\shell\\enqueue\\command", base),
            None,
            &format!("\"{}\" --enqueue \"%1\"", exe_str),
        )?;
    }
    Ok(())
}

/// Register per-user Windows file associations and Explorer "Open with / Enqueue" entries under HKCU.
pub fn register_file_associations(category: AssocCategory) -> Result<usize, String> {
    let exe_path = std::env::current_exe().map_err(|e| format!("Cannot resolve exe path: {}", e))?;
    let exe_str = exe_path.to_string_lossy().to_string();
    let exe_name = exe_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("vortex-player-egui.exe")
        .to_string();

    // Register Applications\<exe> so Windows "Open with" cleanly discovers VortexPlayer
    unsafe {
        let app_key = format!("Software\\Classes\\Applications\\{}", exe_name);
        set_hkcu_sz(&app_key, Some("FriendlyAppName"), "VortexPlayer")?;
        set_hkcu_sz(
            &format!("{}\\shell\\open\\command", app_key),
            None,
            &format!("\"{}\" \"%1\"", exe_str),
        )?;
    }

    let mut count = 0usize;
    let register_group = |prog_id: &str, desc: &str, exts: &[&str], icon_index: u32, count: &mut usize| -> Result<(), String> {
        register_progid(prog_id, desc, &exe_str, icon_index)?;
        for &ext in exts {
            unsafe {
                let open_with = format!("Software\\Classes\\{}\\OpenWithProgids", ext);
                set_hkcu_sz(&open_with, Some(prog_id), "")?;
                let supported = format!("Software\\Classes\\Applications\\{}\\SupportedTypes", exe_name);
                set_hkcu_sz(&supported, Some(ext), "")?;
                // Set default HKCU ProgID only when unset or already owned by VortexPlayer
                // so we do not hijack another application's existing HKCU association.
                let ext_key = format!("Software\\Classes\\{}", ext);
                if hkcu_default_is_empty(&ext_key) {
                    set_hkcu_sz(&ext_key, None, prog_id)?;
                }
            }
            *count += 1;
        }
        Ok(())
    };

    match category {
        AssocCategory::Video => {
            register_group("VortexPlayer.Video", "VortexPlayer Video File", VIDEO_EXTENSIONS, 1, &mut count)?;
        }
        AssocCategory::Audio => {
            register_group("VortexPlayer.Audio", "VortexPlayer Audio File", AUDIO_EXTENSIONS, 2, &mut count)?;
        }
        AssocCategory::Playlists => {
            register_group("VortexPlayer.Playlist", "VortexPlayer Playlist", PLAYLIST_EXTENSIONS, 3, &mut count)?;
        }
        AssocCategory::All => {
            register_group("VortexPlayer.Video", "VortexPlayer Video File", VIDEO_EXTENSIONS, 1, &mut count)?;
            register_group("VortexPlayer.Audio", "VortexPlayer Audio File", AUDIO_EXTENSIONS, 2, &mut count)?;
            register_group("VortexPlayer.Playlist", "VortexPlayer Playlist", PLAYLIST_EXTENSIONS, 3, &mut count)?;
        }
    }

    unsafe {
        // SHCNE_ASSOCCHANGED = 0x08000000, SHCNF_IDLIST = 0
        SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null());
    }

    Ok(count)
}

/// Remove per-user HKCU VortexPlayer file association keys and OpenWithProgids entries.
pub fn unregister_file_associations() -> Result<(), String> {
    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "vortex-player-egui.exe".to_string());

    unsafe {
        delete_hkcu_tree("Software\\Classes\\VortexPlayer.Video");
        delete_hkcu_tree("Software\\Classes\\VortexPlayer.Audio");
        delete_hkcu_tree("Software\\Classes\\VortexPlayer.Playlist");
        delete_hkcu_tree(&format!("Software\\Classes\\Applications\\{}", exe_name));

        for ext in VIDEO_EXTENSIONS {
            let ext_key = format!("Software\\Classes\\{}", ext);
            delete_hkcu_value(&format!("{}\\OpenWithProgids", ext_key), "VortexPlayer.Video");
            delete_hkcu_default_if_eq(&ext_key, "VortexPlayer.Video");
        }
        for ext in AUDIO_EXTENSIONS {
            let ext_key = format!("Software\\Classes\\{}", ext);
            delete_hkcu_value(&format!("{}\\OpenWithProgids", ext_key), "VortexPlayer.Audio");
            delete_hkcu_default_if_eq(&ext_key, "VortexPlayer.Audio");
        }
        for ext in PLAYLIST_EXTENSIONS {
            let ext_key = format!("Software\\Classes\\{}", ext);
            delete_hkcu_value(&format!("{}\\OpenWithProgids", ext_key), "VortexPlayer.Playlist");
            delete_hkcu_default_if_eq(&ext_key, "VortexPlayer.Playlist");
        }

        SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null());
    }
    Ok(())
}

pub fn open_windows_default_apps() {
    if let Err(e) = crate::platform::silent_command("explorer.exe")
        .arg("ms-settings:defaultapps")
        .spawn()
    {
        crate::log_step(&format!("file_assoc: failed to open Default Apps settings: {}", e));
    }
}
