/// Blends a foreground color with a background color using subpixel alpha blending.
///
/// # Arguments
///
/// * `dst` - The background color in ARGB format.
/// * `fg` - The foreground color in ARGB format.
/// * `ar` - The alpha value for the red channel of the foreground color.
/// * `ag` - The alpha value for the green channel of the foreground color.
/// * `ab` - The alpha value for the blue channel of the foreground color.
///
/// # Returns
///
/// The blended color in ARGB format.
pub fn blend_subpixel_rgb(dst: u32, fg: u32, ar: u8, ag: u8, ab: u8) -> u32 {
    let dr = (dst >> 16) as u8;
    let dg = (dst >> 8) as u8;
    let db = dst as u8;

    let r = ((dr as u16 * (255 - ar as u16) + fg as u16 * ar as u16) / 255) as u8;
    let g = ((dg as u16 * (255 - ag as u16) + fg as u16 * ag as u16) / 255) as u8;
    let b = ((db as u16 * (255 - ab as u16) + fg as u16 * ab as u16) / 255) as u8;

    (r as u32) << 16 | (g as u32) << 8 | b as u32
}

/// Extracts the red channel from a color in ARGB format.
///
/// # Arguments
///
/// * `color` - The color in ARGB format.
///
/// # Returns
///
/// The red channel value.
pub fn extract_red(color: u32) -> u8 {
    (color >> 16) as u8
}

/// Extracts the green channel from a color in ARGB format.
///
/// # Arguments
///
/// * `color` - The color in ARGB format.
///
/// # Returns
///
/// The green channel value.
pub fn extract_green(color: u32) -> u8 {
    (color >> 8) as u8
}
