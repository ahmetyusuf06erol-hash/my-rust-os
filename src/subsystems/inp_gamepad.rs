/// Applies a deadzone to the raw gamepad input value.
///
/// # Arguments
///
/// * `raw` - The raw gamepad input value.
/// * `dz` - The deadzone threshold.
///
/// # Returns
///
/// The processed gamepad input value with the deadzone applied.
pub fn apply_deadzone(raw: i16, dz: i16) -> i16 {
    if raw.abs() < dz {
        0
    } else {
        (raw - dz * (if raw < 0 { -1 } else { 1 })) * 1000 / (1000 - dz)
    }
}

/// Clamps the gamepad input value to the specified range.
///
/// # Arguments
///
/// * `value` - The gamepad input value.
/// * `min` - The minimum value of the range.
/// * `max` - The maximum value of the range.
///
/// # Returns
///
/// The clamped gamepad input value.
pub fn clamp_value(value: i16, min: i16, max: i16) -> i16 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Scales the gamepad input value to a new range.
///
/// # Arguments
///
/// * `value` - The gamepad input value.
/// * `from_min` - The minimum value of the original range.
/// * `from_max` - The maximum value of the original range.
/// * `to_min` - The minimum value of the new range.
/// * `to_max` - The maximum value of the new range.
///
/// # Returns
///
/// The scaled gamepad input value.
pub fn scale_value(value: i16, from_min: i16, from_max: i16, to_min: i16, to_max: i16) -> i16 {
    if from_min == from_max {
        return to_min;
    }
    let scaled = (value - from_min) * (to_max - to_min) / (from_max - from_min) + to_min;
    clamp_value(scaled, to_min, to_max)
}

/// Applies a deadzone and scales the gamepad input value.
///
/// # Arguments
///
/// * `raw` - The raw gamepad input value.
/// * `dz` - The deadzone threshold.
/// * `from_min` - The minimum value of the original range.
/// * `from_max` - The maximum value of the original range.
/// * `to_min` - The minimum value of the new range.
/// * `to_max` - The maximum value of the new range.
///
/// # Returns
///
/// The processed and scaled gamepad input value.
pub fn process_gamepad_value(
    raw: i16,
    dz: i16,
    from_min: i16,
    from_max: i16,
    to_min: i16,
    to_max: i16,
) -> i16 {
    let deadzoned = apply_deadzone(raw, dz);
    scale_value(deadzoned, 0, 1000, to_min, to_max)
}
