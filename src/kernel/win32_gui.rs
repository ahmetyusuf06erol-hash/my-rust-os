// Bare-metal user32.dll!MessageBoxA modal state & framebuffer renderer

use crate::kernel::serial;
use core::ptr::{addr_of, addr_of_mut};

static mut MODAL_ACTIVE: bool = false;
static mut MODAL_TITLE: [u8; 48] = [0u8; 48];
static mut MODAL_TITLE_LEN: usize = 0;
static mut MODAL_BODY: [u8; 96] = [0u8; 96];
static mut MODAL_BODY_LEN: usize = 0;

unsafe fn copy_cstr_to(src: *const u8, dst: &mut [u8]) -> usize {
    if src.is_null() {
        return 0;
    }
    let mut i = 0;
    while i < dst.len() {
        let b = *src.add(i);
        if b == 0 {
            break;
        }
        dst[i] = b;
        i += 1;
    }
    i
}

pub extern "win64" fn u32_message_box_a(
    _hwnd: u64,
    text: *const u8,
    caption: *const u8,
    _u_type: u32,
) -> i32 {
    unsafe {
        let tb = &mut *addr_of_mut!(MODAL_TITLE);
        let bb = &mut *addr_of_mut!(MODAL_BODY);
        MODAL_TITLE_LEN = copy_cstr_to(caption, tb);
        MODAL_BODY_LEN = copy_cstr_to(text, bb);
        MODAL_ACTIVE = true;
    }
    serial::write_str("[user32!MessageBoxA] Dialog triggered!\n");
    1 // IDOK
}

pub fn has_modal() -> bool {
    unsafe { *addr_of!(MODAL_ACTIVE) }
}

pub fn dismiss_modal() {
    unsafe {
        MODAL_ACTIVE = false;
    }
}

pub fn modal_texts() -> (&'static str, &'static str) {
    unsafe {
        let t_len = (*addr_of!(MODAL_TITLE_LEN)).min(48);
        let b_len = (*addr_of!(MODAL_BODY_LEN)).min(96);
        let t_slice = core::slice::from_raw_parts(addr_of!(MODAL_TITLE) as *const u8, t_len);
        let b_slice = core::slice::from_raw_parts(addr_of!(MODAL_BODY) as *const u8, b_len);
        (
            core::str::from_utf8(t_slice).unwrap_or("MessageBox"),
            core::str::from_utf8(b_slice).unwrap_or(""),
        )
    }
}
