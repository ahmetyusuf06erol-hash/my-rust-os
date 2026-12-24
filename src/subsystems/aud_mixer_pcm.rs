const MAX_I16: i16 = i16::MAX;
const MIN_I16: i16 = i16::MIN;

/// Saturating addition of two i16 values.
fn mix_i16_saturating(a: i16, b: i16) -> i16 {
    let sum = a.wrapping_add(b);
    if sum > MAX_I16 {
        MAX_I16
    } else if sum < MIN_I16 {
        MIN_I16
    } else {
        sum
    }
}

/// Applies gain to an i16 sample using a Q8 gain value.
fn apply_gain_q8(sample: i16, gain: u8) -> i16 {
    let gain_i16 = i16::from(gain) * 2;
    let scaled = sample.wrapping_mul(gain_i16);
    if scaled > MAX_I16 {
        MAX_I16
    } else if scaled < MIN_I16 {
        MIN_I16
    } else {
        scaled
    }
}

/// Mixes two audio buffers with a fixed gain and stores the result in an output buffer.
fn mix_buffers(left: &[i16], right: &[i16], output: &mut [i16]) {
    let len = left.len().min(right.len()).min(output.len());
    for i in 0..len {
        let mixed = mix_i16_saturating(left[i], right[i]);
        output[i] = apply_gain_q8(mixed, 128); // 128 is 50% gain
    }
}

/// Helper method to clamp a value between a minimum and maximum.
fn clamp<T: Ord>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Helper method to apply a gain to an i16 sample using a Q8 gain value and clamp the result.
fn apply_gain_and_clamp(sample: i16, gain: u8) -> i16 {
    let gain_i16 = i16::from(gain) * 2;
    let scaled = sample.wrapping_mul(gain_i16);
    clamp(scaled, MIN_I16, MAX_I16)
}
