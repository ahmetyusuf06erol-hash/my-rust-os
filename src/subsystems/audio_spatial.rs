/// Converts a pan value from -128 to 127 to left and right channel gains.
///
/// # Arguments
///
/// * `pan_i8` - Pan value in the range -128 to 127.
///
/// # Returns
///
/// A tuple containing the left and right channel gains as `u8`.
///
/// # Safety
///
/// The input `pan_i8` must be within the range -128 to 127.
pub fn pan_gains_q8(pan_i8: i8) -> (u8, u8) {
    let pan = pan_i8 as i16;
    let left = (256 + pan * 2) as u8;
    let right = (256 - pan * 2) as u8;
    (left, right)
}

/// Converts a volume value from 0 to 127 to a gain value.
///
/// # Arguments
///
/// * `volume_i8` - Volume value in the range 0 to 127.
///
/// # Returns
///
/// A gain value as `u8`.
///
/// # Safety
///
/// The input `volume_i8` must be within the range 0 to 127.
pub fn volume_gain_q8(volume_i8: i8) -> u8 {
    (volume_i8 as u8) * 2
}

/// Clamps a value to the specified range.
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
///
/// # Safety
///
/// The input values must be valid for the specified type.
pub fn clamp<T: Ord>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}
