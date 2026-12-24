/// Converts a Windows console attribute to an RGB color.
///
/// # Arguments
///
/// * `attr` - The Windows console attribute.
///
/// # Returns
///
/// The RGB color as a 32-bit unsigned integer.
pub fn attr_to_rgb(attr: u8) -> u32 {
    let fg = (attr & 0x0F) as u32;
    let bg = ((attr >> 4) & 0x0F) as u32;
    let fg_rgb = match fg {
        0 => 0x000000,
        1 => 0x0000AA,
        2 => 0x00AA00,
        3 => 0x00AAAA,
        4 => 0xAA0000,
        5 => 0xAA00AA,
        6 => 0xAA5500,
        7 => 0xAAAAAA,
        8 => 0x555555,
        9 => 0x5555FF,
        10 => 0x55FF55,
        11 => 0x55FFFF,
        12 => 0xFF5555,
        13 => 0xFF55FF,
        14 => 0xFFFF55,
        15 => 0xFFFFFF,
        _ => 0x000000,
    };
    let bg_rgb = match bg {
        0 => 0x000000,
        1 => 0x0000AA,
        2 => 0x00AA00,
        3 => 0x00AAAA,
        4 => 0xAA0000,
        5 => 0xAA00AA,
        6 => 0xAA5500,
        7 => 0xAAAAAA,
        8 => 0x555555,
        9 => 0x5555FF,
        10 => 0x55FF55,
        11 => 0x55FFFF,
        12 => 0xFF5555,
        13 => 0xFF55FF,
        14 => 0xFFFF55,
        15 => 0xFFFFFF,
        _ => 0x000000,
    };
    (bg_rgb << 16) | (fg_rgb << 8) | 0xFF
}

/// Converts an RGB color to a Windows console attribute.
///
/// # Arguments
///
/// * `rgb` - The RGB color as a 32-bit unsigned integer.
///
/// # Returns
///
/// The Windows console attribute.
pub fn rgb_to_attr(rgb: u32) -> u8 {
    let fg = (rgb >> 8) & 0xFF;
    let bg = (rgb >> 16) & 0xFF;
    let fg_attr = match fg {
        0x000000 => 0,
        0x0000AA => 1,
        0x00AA00 => 2,
        0x00AAAA => 3,
        0xAA0000 => 4,
        0xAA00AA => 5,
        0xAA5500 => 6,
        0xAAAAAA => 7,
        0x555555 => 8,
        0x5555FF => 9,
        0x55FF55 => 10,
        0x55FFFF => 11,
        0xFF5555 => 12,
        0xFF55FF => 13,
        0xFFFF55 => 14,
        0xFFFFFF => 15,
        _ => 0,
    };
    let bg_attr = match bg {
        0x000000 => 0,
        0x0000AA => 1,
        0x00AA00 => 2,
        0x00AAAA => 3,
        0xAA0000 => 4,
        0xAA00AA => 5,
        0xAA5500 => 6,
        0xAAAAAA => 7,
        0x555555 => 8,
        0x5555FF => 9,
        0x55FF55 => 10,
        0x55FFFF => 11,
        0xFF5555 => 12,
        0xFF55FF => 13,
        0xFFFF55 => 14,
        0xFFFFFF => 15,
        _ => 0,
    };
    (bg_attr << 4) | fg_attr
}
