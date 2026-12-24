/// Scales a pixel value by a given percentage.
///
/// # Arguments
///
/// * `px` - The pixel value to scale.
/// * `scale_pct` - The percentage to scale by.
///
/// # Returns
///
/// The scaled pixel value.
pub fn scale_px(px: u32, scale_pct: u32) -> u32 {
    (px * scale_pct) / 100
}

/// Clamps a value within a specified range.
///
/// # Arguments
///
/// * `value` - The value to clamp.
/// * `min` - The minimum value of the range.
/// * `max` - The maximum value of the range.
///
/// # Returns
///
/// The clamped value.
fn clamp(value: u32, min: u32, max: u32) -> u32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Scales a pixel value by a given percentage and clamps the result.
///
/// # Arguments
///
/// * `px` - The pixel value to scale.
/// * `scale_pct` - The percentage to scale by.
/// * `min_px` - The minimum pixel value.
/// * `max_px` - The maximum pixel value.
///
/// # Returns
///
/// The scaled and clamped pixel value.
pub fn scale_px_clamp(px: u32, scale_pct: u32, min_px: u32, max_px: u32) -> u32 {
    let scaled = scale_px(px, scale_pct);
    clamp(scaled, min_px, max_px)
}
