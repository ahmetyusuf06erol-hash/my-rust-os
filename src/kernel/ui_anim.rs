pub const fn ease_out_quad(t: u32, max: u32) -> u32 {
    let t = t as f32 / max as f32;
    (max as f32 * (1.0 - t) * (1.0 - t)) as u32
}

pub const fn lerp_i32(a: i32, b: i32, num: i32, den: i32) -> i32 {
    if den == 0 {
        a
    } else {
        a + (b - a) * num / den
    }
}

pub const fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
