pub const fn blend_rgb(dst: u32, src: u32, alpha: u8) -> u32 {
    let alpha = alpha as u32;
    let inv_alpha = 255 - alpha;
    let r = ((dst & 0xFF) * inv_alpha + (src & 0xFF) * alpha) / 255;
    let g = (((dst >> 8) & 0xFF) * inv_alpha + ((src >> 8) & 0xFF) * alpha) / 255;
    let b = (((dst >> 16) & 0xFF) * inv_alpha + ((src >> 16) & 0xFF) * alpha) / 255;
    (r | (g << 8) | (b << 16)) | (dst & 0xFF000000)
}

pub const fn lerp_rgb(a: u32, b: u32, t: u8) -> u32 {
    let t = t as u32;
    let inv_t = 255 - t;
    let r = ((a & 0xFF) * inv_t + (b & 0xFF) * t) / 255;
    let g = (((a >> 8) & 0xFF) * inv_t + ((b >> 8) & 0xFF) * t) / 255;
    let b = (((a >> 16) & 0xFF) * inv_t + ((b >> 16) & 0xFF) * t) / 255;
    (r | (g << 8) | (b << 16)) | (a & 0xFF000000)
}

pub const fn dim_rgb(rgb: u32, factor: u8) -> u32 {
    let factor = factor as u32;
    let r = (rgb & 0xFF) * factor / 255;
    let g = ((rgb >> 8) & 0xFF) * factor / 255;
    let b = ((rgb >> 16) & 0xFF) * factor / 255;
    (r | (g << 8) | (b << 16)) | (rgb & 0xFF000000)
}
