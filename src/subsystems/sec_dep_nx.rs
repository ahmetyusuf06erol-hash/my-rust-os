use core::ptr::{self, NonNull};

const PAGE_SIZE: usize = 4096;

/// Checks if a write-execute (WX) violation occurred at the given address.
///
/// # Arguments
///
/// * `addr` - The address to check.
///
/// # Returns
///
/// * `true` if a WX violation occurred, `false` otherwise.
pub fn is_wx_violation(addr: usize) -> bool {
    let page_addr = addr & !(PAGE_SIZE - 1);
    unsafe {
        let page = NonNull::new_unchecked(page_addr as *mut u8);
        let flags = ptr::read_volatile(page.as_ptr() as *const u32);
        (flags & 0x80000000) != 0 && (flags & 0x2) == 0
    }
}

/// Enforces the no-execute (NX) bit for the page containing the given address.
///
/// # Arguments
///
/// * `addr` - The address for which to enforce the NX bit.
pub fn enforce_nx(addr: usize) {
    let page_addr = addr & !(PAGE_SIZE - 1);
    unsafe {
        let page = NonNull::new_unchecked(page_addr as *mut u8);
        let flags = ptr::read_volatile(page.as_ptr() as *const u32);
        if (flags & 0x80000000) != 0 && (flags & 0x2) == 0 {
            let new_flags = flags | 0x2;
            ptr::write_volatile(page.as_ptr() as *mut u32, new_flags);
        }
    }
}

/// Checks if the NX bit is set for the page containing the given address.
///
/// # Arguments
///
/// * `addr` - The address to check.
///
/// # Returns
///
/// * `true` if the NX bit is set, `false` otherwise.
pub fn is_nx_set(addr: usize) -> bool {
    let page_addr = addr & !(PAGE_SIZE - 1);
    unsafe {
        let page = NonNull::new_unchecked(page_addr as *mut u8);
        let flags = ptr::read_volatile(page.as_ptr() as *const u32);
        (flags & 0x2) != 0
    }
}

/// Clears the NX bit for the page containing the given address.
///
/// # Arguments
///
/// * `addr` - The address for which to clear the NX bit.
pub fn clear_nx(addr: usize) {
    let page_addr = addr & !(PAGE_SIZE - 1);
    unsafe {
        let page = NonNull::new_unchecked(page_addr as *mut u8);
        let flags = ptr::read_volatile(page.as_ptr() as *const u32);
        if (flags & 0x2) != 0 {
            let new_flags = flags & !0x2;
            ptr::write_volatile(page.as_ptr() as *mut u32, new_flags);
        }
    }
}
