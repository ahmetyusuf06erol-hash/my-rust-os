const MIN_HZ: u32 = 30;
const MAX_HZ: u32 = 144;

/// Clamps the given refresh rate to the valid range.
///
/// # Arguments
///
/// * `hz` - The refresh rate to clamp.
///
/// # Returns
///
/// * The clamped refresh rate.
pub fn clamp_hz(hz: u32) -> u32 {
    hz.clamp(MIN_HZ, MAX_HZ)
}

/// Checks if the given refresh rate is within the valid range.
///
/// # Arguments
///
/// * `hz` - The refresh rate to check.
///
/// # Returns
///
/// * `true` if the refresh rate is within the valid range, `false` otherwise.
pub fn in_vrr_range(hz: u32) -> bool {
    hz >= MIN_HZ && hz <= MAX_HZ
}

/// Validates the refresh rate, ensuring it is within the specified range.
///
/// # Arguments
///
/// * `min_hz` - The minimum valid refresh rate.
/// * `max_hz` - The maximum valid refresh rate.
/// * `hz` - The refresh rate to validate.
///
/// # Returns
///
/// * The validated refresh rate.
pub fn validate_refresh_rate(min_hz: u32, max_hz: u32, hz: u32) -> u32 {
    if hz < min_hz {
        min_hz
    } else if hz > max_hz {
        max_hz
    } else {
        hz
    }
}
