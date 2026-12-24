pub const fn luma(rgb: u32) -> u8 {
    let r = (rgb >> 16) & 0xFF;
    let g = (rgb >> 8) & 0xFF;
    let b = rgb & 0xFF;
    ((2 * r as u32 + 5 * g as u32 + b as u32) / 8) as u8
}

pub const fn ideal_text_color(bg: u32) -> u32 {
    if luma(bg) > 140 {
        0x000000
    } else {
        0xFFFFFF
    }
}
