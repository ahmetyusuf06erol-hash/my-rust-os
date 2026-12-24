/// Clamps the given `value` between `min_nits` and `max_nits`.
///
/// # Arguments
///
/// * `value` - The value to clamp.
/// * `min_nits` - The minimum allowed value.
/// * `max_nits` - The maximum allowed value.
///
/// # Returns
///
/// The clamped value.
pub fn clamp_nits(value: f32, min_nits: f32, max_nits: f32) -> f32 {
    if value < min_nits {
        min_nits
    } else if value > max_nits {
        max_nits
    } else {
        value
    }
}

/// Checks if the given `nits` value is at or above the `peak_nits`.
///
/// # Arguments
///
/// * `nits` - The nits value to check.
/// * `peak_nits` - The peak nits value.
///
/// # Returns
///
/// `true` if `nits` is at or above `peak_nits`, `false` otherwise.
pub fn is_hdr_peak(nits: f32, peak_nits: f32) -> bool {
    nits >= peak_nits
}
