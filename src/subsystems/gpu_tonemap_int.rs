/// Maps a 16-bit unsigned integer to an 8-bit unsigned integer using a simple tonemapping algorithm.
///
/// # Arguments
///
/// * `v` - A 16-bit unsigned integer representing the input value.
///
/// # Returns
///
/// * A 8-bit unsigned integer representing the tonemapped value.
pub const fn tonemap_u16(v: u16) -> u8 {
    ((v as u32 * 255) / (v as u32 + 256)) as u8
}

/// Maps a 16-bit unsigned integer to a 32-bit floating-point number using a simple tonemapping algorithm.
///
/// # Arguments
///
/// * `v` - A 16-bit unsigned integer representing the input value.
///
/// # Returns
///
/// * A 32-bit floating-point number representing the tonemapped value.
pub const fn tonemap_u16_f32(v: u16) -> f32 {
    (v as f32 * 255.0) / (v as f32 + 256.0)
}

/// Maps a 32-bit floating-point number to an 8-bit unsigned integer using a simple tonemapping algorithm.
///
/// # Arguments
///
/// * `v` - A 32-bit floating-point number representing the input value.
///
/// # Returns
///
/// * A 8-bit unsigned integer representing the tonemapped value.
pub const fn tonemap_f32_u8(v: f32) -> u8 {
    (v * 255.0) as u8
}
