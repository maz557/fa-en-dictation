//! Text insertion: Unicode SendInput typing, clipboard paste with best-effort restore,
//! clipboard-only mode, and foreground-window focus guard.
#![cfg(windows)]

use std::ffi::c_void;
use std::time::Duration;

use crate::config::InsertMode;

pub(crate) type Hwnd = isize;

#[repr(C)]
#[derive(Clone, Copy)]
struct MOUSEINPUT {
    dx: i32,
    dy: i32,
    mouse_data: u32,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct KEYBDINPUT {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
union INPUTUNION {
    mi: MOUSEINPUT,
    ki: KEYBDINPUT,
}

#[repr(C)]
struct INPUT {
    r#type: u32,
    u: INPUTUNION,
}

const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const KEYEVENTF_UNICODE: u32 = 0x0004;
const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;

#[link(name = "user32")]
unsafe extern "system" {
    fn OpenClipboard(hwnd: *mut c_void) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(format: u32) -> *mut c_void;
    fn SetClipboardData(format: u32, mem: *mut c_void) -> *mut c_void;
    fn IsClipboardFormatAvailable(format: u32) -> i32;
    fn GetClipboardSequenceNumber() -> u32;
    fn SendInput(count: u32, inputs: *const INPUT, size: i32) -> u32;
    fn GetForegroundWindow() -> *mut c_void;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
    fn GlobalLock(mem: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(mem: *mut c_void) -> i32;
    fn GlobalFree(mem: *mut c_void) -> *mut c_void;
}

pub(crate) fn foreground_window() -> Hwnd {
    unsafe { GetForegroundWindow() as Hwnd }
}

pub(crate) fn same_foreground(target: Hwnd) -> bool {
    target == 0 || foreground_window() == target
}

fn open_clipboard_retry() -> Result<(), String> {
    for _ in 0..8 {
        if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    Err("OpenClipboard failed".into())
}

pub(crate) fn set_clipboard_text(text: &str) -> Result<(), String> {
    let mut u16s: Vec<u16> = text.encode_utf16().collect();
    u16s.push(0);
    let bytes = u16s.len() * 2;
    unsafe {
        open_clipboard_retry()?;
        if EmptyClipboard() == 0 {
            CloseClipboard();
            return Err("EmptyClipboard failed".into());
        }
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if mem.is_null() {
            CloseClipboard();
            return Err("GlobalAlloc failed".into());
        }
        let ptr = GlobalLock(mem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(mem);
            CloseClipboard();
            return Err("GlobalLock failed".into());
        }
        std::ptr::copy_nonoverlapping(u16s.as_ptr(), ptr, u16s.len());
        GlobalUnlock(mem);
        if SetClipboardData(CF_UNICODETEXT, mem).is_null() {
            GlobalFree(mem);
            CloseClipboard();
            return Err("SetClipboardData failed".into());
        }
        CloseClipboard();
    }
    Ok(())
}

pub(crate) fn get_clipboard_text() -> Result<Option<String>, String> {
    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT) == 0 {
            return Ok(None);
        }
        open_clipboard_retry()?;
        let handle = GetClipboardData(CF_UNICODETEXT);
        if handle.is_null() {
            CloseClipboard();
            return Ok(None);
        }
        let ptr = GlobalLock(handle) as *const u16;
        if ptr.is_null() {
            CloseClipboard();
            return Ok(None);
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
            if len > 16_000_000 {
                break;
            }
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let text = String::from_utf16_lossy(slice);
        GlobalUnlock(handle);
        CloseClipboard();
        Ok(Some(text))
    }
}

pub(crate) fn clear_clipboard() -> Result<(), String> {
    unsafe {
        open_clipboard_retry()?;
        let ok = EmptyClipboard() != 0;
        CloseClipboard();
        if ok { Ok(()) } else { Err("EmptyClipboard failed".into()) }
    }
}

fn send_key(vk: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        u: INPUTUNION {
            ki: KEYBDINPUT { w_vk: vk, w_scan: 0, dw_flags: flags, time: 0, dw_extra_info: 0 },
        },
    }
}

fn send_unicode_unit(unit: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        u: INPUTUNION {
            ki: KEYBDINPUT { w_vk: 0, w_scan: unit, dw_flags: flags | KEYEVENTF_UNICODE, time: 0, dw_extra_info: 0 },
        },
    }
}

fn send_inputs(inputs: &[INPUT]) -> Result<(), String> {
    if inputs.is_empty() {
        return Ok(());
    }
    let size = std::mem::size_of::<INPUT>() as i32;
    let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size) };
    if sent as usize != inputs.len() {
        return Err(format!("SendInput failed ({sent}/{})", inputs.len()));
    }
    Ok(())
}

/// Type text into the foreground window using KEYEVENTF_UNICODE.
pub(crate) fn type_text(text: &str, target: Hwnd) -> Result<(), String> {
    if !same_foreground(target) {
        return Err("مقصد تغییر کرد؛ درج متوقف شد".into());
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    for chunk in units.chunks(64) {
        if !same_foreground(target) {
            return Err("مقصد هنگام درج تغییر کرد؛ درج ناقص ماند".into());
        }
        let mut inputs = Vec::with_capacity(chunk.len() * 2);
        for &u in chunk {
            inputs.push(send_unicode_unit(u, 0));
            inputs.push(send_unicode_unit(u, KEYEVENTF_KEYUP));
        }
        send_inputs(&inputs)?;
        std::thread::sleep(Duration::from_millis(4));
    }
    Ok(())
}

/// Paste via Ctrl+V. Saves/restores CF_UNICODETEXT only and only if the clipboard was not
/// changed by someone else between our paste and restore.
pub(crate) fn paste_text(text: &str, target: Hwnd) -> Result<(), String> {
    if !same_foreground(target) {
        return Err("مقصد تغییر کرد؛ درج متوقف شد".into());
    }
    let previous_text = get_clipboard_text().unwrap_or(None);
    set_clipboard_text(text).map_err(|e| format!("کلیپ‌بورد: {e}"))?;
    let seq_after_set = unsafe { GetClipboardSequenceNumber() };
    if !same_foreground(target) {
        // Target changed after the clipboard write but before Ctrl+V: restore only if untouched.
        if unsafe { GetClipboardSequenceNumber() } == seq_after_set {
            match previous_text {
                Some(old) => { let _ = set_clipboard_text(&old); }
                None => { let _ = clear_clipboard(); }
            }
        }
        return Err("مقصد تغییر کرد؛ درج متوقف شد".into());
    }
    let keys = [
        send_key(0x11, 0),
        send_key(0x56, 0),
        send_key(0x56, KEYEVENTF_KEYUP),
        send_key(0x11, KEYEVENTF_KEYUP),
    ];
    let paste_result = send_inputs(&keys);
    if paste_result.is_ok() {
        std::thread::sleep(Duration::from_millis(260));
    }
    let seq_now = unsafe { GetClipboardSequenceNumber() };
    if seq_now == seq_after_set {
        match previous_text {
            Some(old) => {
                let _ = set_clipboard_text(&old);
            }
            None => {
                let _ = clear_clipboard();
            }
        }
    }
    paste_result
}

pub(crate) fn insert_text(text: &str, mode: InsertMode, target: Hwnd) -> Result<&'static str, String> {
    if text.is_empty() {
        return Ok("empty");
    }
    match mode {
        InsertMode::Clipboard => {
            set_clipboard_text(text)?;
            Ok("clipboard")
        }
        InsertMode::Paste => {
            paste_text(text, target)?;
            Ok("pasted")
        }
        InsertMode::Typing => {
            type_text(text, target)?;
            Ok("typed")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_struct_size_is_40_on_x64() {
        if cfg!(target_pointer_width = "64") {
            assert_eq!(std::mem::size_of::<INPUT>(), 40);
            assert_eq!(std::mem::size_of::<KEYBDINPUT>(), 24);
        }
    }

    #[test]
    fn clipboard_roundtrip_best_effort() {
        let old = get_clipboard_text().ok().flatten();
        let marker = "fa-en-test-سلام-۱۲۳";
        set_clipboard_text(marker).unwrap();
        assert_eq!(get_clipboard_text().unwrap().as_deref(), Some(marker));
        match old {
            Some(t) => { let _ = set_clipboard_text(&t); }
            None => { let _ = clear_clipboard(); }
        }
    }
}
