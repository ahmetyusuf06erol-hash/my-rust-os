/// Calculate ICE priority based on type preference, local preference, and component ID.
///
/// # Arguments
///
/// * `type_pref` - Type preference value.
/// * `local_pref` - Local preference value.
/// * `comp_id` - Component ID.
///
/// # Returns
///
/// * `u32` - Calculated ICE priority.
pub fn ice_priority(type_pref: u32, local_pref: u32, comp_id: u32) -> u32 {
    ((type_pref << 24) | (local_pref << 16) | comp_id)
}

/// Convert a 32-bit integer to a 16-bit integer.
///
/// # Arguments
///
/// * `value` - 32-bit integer value.
///
/// # Returns
///
/// * `u16` - 16-bit integer value.
pub fn to_u16(value: u32) -> u16 {
    value as u16
}

/// Convert a 16-bit integer to a 32-bit integer.
///
/// # Arguments
///
/// * `value` - 16-bit integer value.
///
/// # Returns
///
/// * `u32` - 32-bit integer value.
pub fn from_u16(value: u16) -> u32 {
    value as u32
}
