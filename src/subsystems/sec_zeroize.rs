use core::ptr::write_volatile;

/// Securely zeroes out a mutable slice of bytes.
///
/// # Safety
///
/// This function is safe to use as it only writes to memory locations it has been given a mutable reference to.
pub fn secure_zero(buf: &mut [u8]) {
    for byte in buf.iter_mut() {
        unsafe { write_volatile(byte, 0); }
    }
}

/// Securely zeroes out a mutable slice of bytes up to a specified length.
///
/// # Safety
///
/// This function is safe to use as it only writes to memory locations it has been given a mutable reference to.
pub fn secure_zero_len(buf: &mut [u8], len: usize) {
    for byte in &mut buf[..len] {
        unsafe { write_volatile(byte, 0); }
    }
}

/// Securely zeroes out a mutable slice of bytes starting from a specified index.
///
/// # Safety
///
/// This function is safe to use as it only writes to memory locations it has been given a mutable reference to.
pub fn secure_zero_from(buf: &mut [u8], from: usize) {
    for byte in &mut buf[from..] {
        unsafe { write_volatile(byte, 0); }
    }
}
