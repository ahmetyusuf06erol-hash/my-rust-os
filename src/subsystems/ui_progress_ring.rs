/// Converts a percentage to an angle in degrees.
///
/// # Arguments
///
/// * `pct` - A percentage value (0-100).
///
/// # Returns
///
/// * The corresponding angle in degrees.
pub fn pct_to_angle_deg(pct: u8) -> u16 {
    (pct as u16) * 360 / 100
}

/// Checks if the progress is complete.
///
/// # Arguments
///
/// * `pct` - A percentage value (0-100).
///
/// # Returns
///
/// * `true` if the progress is complete, `false` otherwise.
pub fn is_complete(pct: u8) -> bool {
    pct == 100
}

/// Calculates the remaining percentage.
///
/// # Arguments
///
/// * `current_pct` - The current percentage value (0-100).
///
/// # Returns
///
/// * The remaining percentage value (0-100).
pub fn remaining_pct(current_pct: u8) -> u8 {
    100 - current_pct
}

/// Calculates the progress as a fraction of the total.
///
/// # Arguments
///
/// * `current_pct` - The current percentage value (0-100).
///
/// # Returns
///
/// * The progress as a fraction of the total (0.0-1.0).
pub fn progress_fraction(current_pct: u8) -> f32 {
    current_pct as f32 / 100.0
}
