/// Checks if a specific flag is set in a bitmask.
///
/// # Arguments
///
/// * `flags` - The bitmask to check.
/// * `bit` - The flag to check for.
///
/// # Returns
///
/// * `true` if the flag is set, `false` otherwise.
pub fn has_flag(flags: u32, bit: u32) -> bool {
    flags & bit != 0
}

/// Sets a specific flag in a bitmask.
///
/// # Arguments
///
/// * `flags` - The bitmask to modify.
/// * `bit` - The flag to set.
///
/// # Returns
///
/// * The modified bitmask with the flag set.
pub fn set_flag(flags: u32, bit: u32) -> u32 {
    flags | bit
}

/// Clears a specific flag in a bitmask.
///
/// # Arguments
///
/// * `flags` - The bitmask to modify.
/// * `bit` - The flag to clear.
///
/// # Returns
///
/// * The modified bitmask with the flag cleared.
pub fn clear_flag(flags: u32, bit: u32) -> u32 {
    flags & !bit
}
