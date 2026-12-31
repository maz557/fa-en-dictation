//! Optional per-user autostart via HKCU\Software\Microsoft\Windows\CurrentVersion\Run.
//! No administrator privileges, no service, no scheduled task. The same registry value is
//! written by the Inno Setup per-user installer when its optional "autostart" task is selected.

use std::path::Path;

pub(crate) const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub(crate) const VALUE_NAME: &str = "FaEnDictation";

fn command_line_for(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

#[cfg(windows)]
mod ffi {
    use std::ffi::c_void;
    type Hkey = *mut c_void;
    const HKEY_CURRENT_USER: Hkey = 0x8000_0001usize as Hkey;
    const REG_SZ: u32 = 1;
    const RRF_RT_REG_SZ: u32 = 0x0000_0002;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegSetKeyValueW(hkey: Hkey, subkey: *const u16, value: *const u16, typ: u32, data: *const c_void, cb: u32) -> i32;
        fn RegDeleteKeyValueW(hkey: Hkey, subkey: *const u16, value: *const u16) -> i32;
        fn RegGetValueW(hkey: Hkey, subkey: *const u16, value: *const u16, flags: u32, typ: *mut u32, data: *mut c_void, cb: *mut u32) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub(super) fn set_command(cmd: &str) -> Result<(), String> {
        unsafe {
            let sub = wide(super::RUN_KEY);
            let name = wide(super::VALUE_NAME);
            let data = wide(cmd);
            let rc = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                sub.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                data.as_ptr() as *const c_void,
                (data.len() * std::mem::size_of::<u16>()) as u32,
            );
            if rc == 0 { Ok(()) } else { Err(format!("RegSetKeyValueW failed: {rc}")) }
        }
    }

    pub(super) fn clear_command() -> Result<(), String> {
        unsafe {
            let sub = wide(super::RUN_KEY);
            let name = wide(super::VALUE_NAME);
            let rc = RegDeleteKeyValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr());
            // 2 = ERROR_FILE_NOT_FOUND; deleting an absent value is success.
            if rc == 0 || rc == 2 { Ok(()) } else { Err(format!("RegDeleteKeyValueW failed: {rc}")) }
        }
    }

    pub(super) fn has_command() -> bool {
        unsafe {
            let sub = wide(super::RUN_KEY);
            let name = wide(super::VALUE_NAME);
            let mut cb: u32 = 0;
            let rc = RegGetValueW(
                HKEY_CURRENT_USER,
                sub.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut cb,
            );
            rc == 0 && cb > 0
        }
    }
}

/// Enable or disable autostart for the currently running executable (per-user HKCU).
pub(crate) fn set_enabled(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
            ffi::set_command(&command_line_for(&exe))
        } else {
            ffi::clear_command()
        }
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("autostart is only supported on Windows".into())
    }
}

/// Whether the current user's Run key contains the fa-en-dictation value.
pub(crate) fn is_enabled() -> bool {
    #[cfg(windows)]
    {
        ffi::has_command()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_command_line_quotes_the_exe_path() {
        assert_eq!(command_line_for(Path::new("C:\\Program Files\\fa-en-dictation.exe")), "\"C:\\Program Files\\fa-en-dictation.exe\"");
        assert_eq!(command_line_for(Path::new("C:\\a b\\c.exe")), "\"C:\\a b\\c.exe\"");
    }
}
