/// Smooths audio bars towards a target value with a given decay step.
///
/// # Arguments
///
/// * `bars` - A mutable slice of 8 audio bars to smooth.
/// * `update_target` - The target value towards which the bars should be smoothed.
/// * `decay_step` - The step size by which the bars decay towards the target.
///
/// # Safety
///
/// This function assumes that the input slice `bars` has a length of 8.
pub fn smooth_audio_bars(bars: &mut [u8; 8], update_target: u8, decay_step: u8) {
    for bar in bars.iter_mut() {
        if *bar < update_target {
            *bar += decay_step;
        } else if *bar > update_target {
            *bar -= decay_step;
        }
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
/// The clamped value.
pub fn clamp(value: u8, min: u8, max: u8) -> u8 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Scales a value from one range to another.
///
/// # Arguments
///
/// * `value` - The value to scale.
/// * `from_min` - The minimum value of the original range.
/// * `from_max` - The maximum value of the original range.
/// * `to_min` - The minimum value of the target range.
/// * `to_max` - The maximum value of the target range.
///
/// # Returns
///
/// The scaled value.
pub fn scale(value: u8, from_min: u8, from_max: u8, to_min: u8, to_max: u8) -> u8 {
    let scaled = ((value as f32 - from_min as f32) / (from_max as f32 - from_min as f32)) * (to_max as f32 - to_min as f32) + to_min as f32;
    clamp(scaled as u8, to_min, to_max)
}
