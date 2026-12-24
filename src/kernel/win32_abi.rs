// Real Microsoft x64 (`extern "win64"`) kernel32.dll & user32.dll ABI functions!

use crate::kernel::cpu::read_tsc;
use crate::kernel::serial;
use crate::kernel::win32_gdi_real::{gdi_create_solid_brush, gdi_delete_object};
use crate::kernel::win32_gui::u32_message_box_a;
use crate::kernel::win32_k32_ext::{resolve_extended_k32, resolve_msvcrt};
use crate::kernel::win32_user32_real::{u32_get_system_metrics, u32_message_beep};
use core::ptr::{addr_of, addr_of_mut};

static mut WIN32_STDOUT: [u8; 128] = [0u8; 128];
static mut WIN32_STDOUT_LEN: usize = 0;

pub fn clear_stdout() {
    unsafe {
        WIN32_STDOUT_LEN = 0;
    }
}

pub fn get_stdout_str() -> &'static str {
    unsafe {
        let len = (*addr_of!(WIN32_STDOUT_LEN)).min(128);
        let ptr = addr_of!(WIN32_STDOUT) as *const u8;
        let slice = core::slice::from_raw_parts(ptr, len);
        core::str::from_utf8(slice).unwrap_or("")
    }
}

pub extern "win64" fn k32_get_std_handle(n_std_handle: i32) -> u64 {
    match n_std_handle {
        -11 => 1, // STD_OUTPUT_HANDLE
        -12 => 2, // STD_ERROR_HANDLE
        _ => 0,
    }
}

pub extern "win64" fn k32_write_console_a(
    _handle: u64,
    buf: *const u8,
    len: u32,
    written: *mut u32,
    _reserved: *mut u8,
) -> u32 {
    if buf.is_null() {
        return 0;
    }
    let count = (len as usize).min(120);
    unsafe {
        let slice = core::slice::from_raw_parts(buf, count);
        let dst = &mut *addr_of_mut!(WIN32_STDOUT);
        for &b in slice {
            serial::write_byte(b);
            if WIN32_STDOUT_LEN < dst.len() {
                dst[WIN32_STDOUT_LEN] = b;
                WIN32_STDOUT_LEN += 1;
            }
        }
        if !written.is_null() {
            *written = count as u32;
        }
    }
    1 // TRUE
}

pub extern "win64" fn k32_get_tick_count64() -> u64 {
    read_tsc()
}

pub fn resolve_win64_fn_addr(dll: &str, func: &str) -> Option<u64> {
    if dll.eq_ignore_ascii_case("kernel32.dll") {
        if func.eq_ignore_ascii_case("GetStdHandle") {
            return Some(k32_get_std_handle as *const () as usize as u64);
        }
        if func.eq_ignore_ascii_case("WriteConsoleA") {
            return Some(k32_write_console_a as *const () as usize as u64);
        }
        if func.eq_ignore_ascii_case("GetTickCount64") {
            return Some(k32_get_tick_count64 as *const () as usize as u64);
        }
        if let Some(addr) = resolve_extended_k32(func) {
            return Some(addr);
        }
    } else if dll.eq_ignore_ascii_case("user32.dll") {
        if func.eq_ignore_ascii_case("MessageBoxA") {
            return Some(u32_message_box_a as *const () as usize as u64);
        }
        if func.eq_ignore_ascii_case("GetSystemMetrics") {
            return Some(u32_get_system_metrics as *const () as usize as u64);
        }
        if func.eq_ignore_ascii_case("MessageBeep") {
            return Some(u32_message_beep as *const () as usize as u64);
        }
    } else if dll.eq_ignore_ascii_case("gdi32.dll") {
        if func.eq_ignore_ascii_case("CreateSolidBrush") {
            return Some(gdi_create_solid_brush as *const () as usize as u64);
        }
        if func.eq_ignore_ascii_case("DeleteObject") {
            return Some(gdi_delete_object as *const () as usize as u64);
        }
    } else if dll.eq_ignore_ascii_case("msvcrt.dll") || dll.eq_ignore_ascii_case("ucrtbase.dll") {
        if let Some(addr) = resolve_msvcrt(func) {
            return Some(addr);
        }
    }
    None
}
