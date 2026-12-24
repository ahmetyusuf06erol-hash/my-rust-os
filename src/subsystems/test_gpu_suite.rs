/// Calculates the number of pixels per second given width, height, and Hz.
///
/// # Arguments
///
/// * `w` - The width of the display in pixels.
/// * `h` - The height of the display in pixels.
/// * `hz` - The refresh rate of the display in Hz.
///
/// # Returns
///
/// The number of pixels per second.
///
/// # Safety
///
/// This function performs a multiplication and division, which can lead to overflow.
/// Ensure that the input values are within safe bounds to avoid undefined behavior.
pub fn pixels_per_sec(w: u32, h: u32, hz: u32) -> u64 {
    (w as u64 * h as u64 * hz as u64) / 1_000_000
}

/// Converts pixels per second to megapixels per second.
///
/// # Arguments
///
/// * `pps` - The number of pixels per second.
///
/// # Returns
///
/// The number of megapixels per second.
///
/// # Safety
///
/// This function performs a division, which can lead to division by zero.
/// Ensure that the input value is not zero to avoid undefined behavior.
pub fn pps_to_mpps(pps: u64) -> f64 {
    pps as f64 / 1_000_000.0
}

/// Converts megapixels per second to pixels per second.
///
/// # Arguments
///
/// * `mpps` - The number of megapixels per second.
///
/// # Returns
///
/// The number of pixels per second.
///
/// # Safety
///
/// This function performs a multiplication, which can lead to overflow.
/// Ensure that the input value is within safe bounds to avoid undefined behavior.
pub fn mpps_to_pps(mpps: f64) -> u64 {
    (mpps * 1_000_000.0) as u64
}
