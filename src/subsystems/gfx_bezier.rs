fn quad_bezier_i32(p0: i32, p1: i32, p2: i32, t_256: u8) -> i32 {
    let t = t_256 as f32 / 256.0;
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let u2t = 2.0 * u * t;
    (uu * p0 as f32 + u2t * p1 as f32 + tt * p2 as f32) as i32
}
