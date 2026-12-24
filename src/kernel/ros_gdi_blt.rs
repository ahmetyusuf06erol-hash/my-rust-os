#![allow(dead_code)]
#![allow(dead_code)]

pub const SRCCOPY: u32 = 0x00CC0020;
pub const SRCINVERT: u32 = 0x00660046;
pub const PATPAINT: u32 = 0x00FB0A09;

pub fn rop3_pixel(src: u32, dst: u32, pat: u32, rop: u32) -> u32 {
    match rop {
        SRCCOPY => src,
        SRCINVERT => src ^ dst,
        PATPAINT => if (src & pat) == pat { dst } else { src | dst },
        _ => dst,
    }
}

pub fn blend_argb(dst: u32, src: u32, alpha: u8) -> u32 {
    let src_a = ((src >> 24) & 0xFF) as u16;
    let dst_a = ((dst >> 24) & 0xFF) as u16;
    let alpha = alpha as u16;

    let src_r = ((src >> 16) & 0xFF) as u16;
    let dst_r = ((dst >> 16) & 0xFF) as u16;
    let src_g = ((src >> 8) & 0xFF) as u16;
    let dst_g = ((dst >> 8) & 0xFF) as u16;
    let src_b = (src & 0xFF) as u16;
    let dst_b = (dst & 0xFF) as u16;

    let new_a = src_a + ((dst_a * (255 - alpha)) >> 8);
    let new_r = ((src_r * alpha) + (dst_r * (255 - alpha))) >> 8;
    let new_g = ((src_g * alpha) + (dst_g * (255 - alpha))) >> 8;
    let new_b = ((src_b * alpha) + (dst_b * (255 - alpha))) >> 8;

    ((new_a as u32) << 24) | ((new_r as u32) << 16) | ((new_g as u32) << 8) | (new_b as u32)
}
