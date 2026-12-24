/// Calculates the number of mipmap levels for a given texture size.
///
/// # Arguments
///
/// * `w` - The width of the base texture.
/// * `h` - The height of the base texture.
///
/// # Returns
///
/// The number of mipmap levels.
pub fn mip_count(w: usize, h: usize) -> usize {
    let mut count = 1;
    let mut w = w;
    let mut h = h;
    while w > 1 || h > 1 {
        w = w.saturating_div(2);
        h = h.saturating_div(2);
        count += 1;
    }
    count
}

/// Calculates the dimensions of a mipmap level.
///
/// # Arguments
///
/// * `base` - The base dimension of the texture.
/// * `level` - The mipmap level.
///
/// # Returns
///
/// A tuple containing the width and height of the mipmap level.
pub fn mip_dim(base: usize, level: usize) -> (usize, usize) {
    let w = base.saturating_div(2usize.pow(level as u32));
    let h = base.saturating_div(2usize.pow(level as u32));
    (w, h)
}

/// Calculates the number of bytes required for a mipmap level in RGBA8 format.
///
/// # Arguments
///
/// * `base_w` - The width of the base texture.
/// * `base_h` - The height of the base texture.
/// * `level` - The mipmap level.
///
/// # Returns
///
/// The number of bytes required for the mipmap level.
pub fn rgba8_mip_bytes(base_w: usize, base_h: usize, level: usize) -> usize {
    let (w, h) = mip_dim(base_w, level);
    w * h * 4
}
