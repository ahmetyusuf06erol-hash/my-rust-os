pub const KEY_READ: u32 = 0x20019;
pub const KEY_WRITE: u32 = 0x20006;
pub const KEY_ALL_ACCESS: u32 = 0xF003F;

/// Checks if the given rights include write access.
///
/// # Arguments
///
/// * `rights` - The rights to check.
///
/// # Returns
///
/// * `true` if the rights include write access, `false` otherwise.
pub fn is_writable(rights: u32) -> bool {
    rights & KEY_WRITE != 0
}

/// Checks if the given rights include read access.
///
/// # Arguments
///
/// * `rights` - The rights to check.
///
/// # Returns
///
/// * `true` if the rights include read access, `false` otherwise.
pub fn is_readable(rights: u32) -> bool {
    rights & KEY_READ != 0
}
