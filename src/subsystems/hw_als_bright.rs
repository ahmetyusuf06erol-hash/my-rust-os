/// Converts lux to brightness percentage.
///
/// # Arguments
///
/// * `lux` - The light level in lux.
///
/// # Returns
///
/// * The brightness percentage as a u8.
pub fn lux_to_brightness_pct(lux: u32) -> u8 {
    if lux < 10 {
        0
    } else if lux < 100 {
        (lux - 10) as u8 * 2
    } else if lux < 1000 {
        180 + (lux - 100) as u8 * 2
    } else if lux < 10000 {
        255
    } else {
        255
    }
}

/// Converts brightness percentage to lux.
///
/// # Arguments
///
/// * `brightness_pct` - The brightness percentage as a u8.
///
/// # Returns
///
/// * The light level in lux.
pub fn brightness_pct_to_lux(brightness_pct: u8) -> u32 {
    if brightness_pct <= 180 {
        (brightness_pct as u32) / 2 + 10
    } else {
        100 + ((brightness_pct - 180) as u32) / 2
    }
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
/// * The clamped value.
pub fn clamp<T: Ord>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}
