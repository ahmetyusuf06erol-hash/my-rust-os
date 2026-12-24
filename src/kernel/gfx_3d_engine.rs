#![allow(dead_code)]
// Integer-only 3D wireframe cube & demoscene plasma (no floats, no alloc)

pub const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1), (1, 3), (3, 2), (2, 0),
    (4, 5), (5, 7), (7, 6), (6, 4),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

/// Triangle-wave sine approximation, period 256, output -256..=256
pub fn tri_sin(a: i32) -> i32 {
    let t = a.rem_euclid(256);
    if t < 64 {
        t * 4
    } else if t < 192 {
        256 - (t - 64) * 4
    } else {
        -256 + (t - 192) * 4
    }
}

pub fn tri_cos(a: i32) -> i32 {
    tri_sin(a + 64)
}

pub fn project_spinning_cube(cx: i32, cy: i32, scale: i32, tick: u32) -> [(i32, i32); 8] {
    let ay = (tick.wrapping_mul(3) & 0xFF) as i32;
    let ax = (tick.wrapping_mul(2) & 0xFF) as i32;
    let (sy, cyw) = (tri_sin(ay), tri_cos(ay));
    let (sx, cxw) = (tri_sin(ax), tri_cos(ax));
    let mut out = [(0i32, 0i32); 8];
    for i in 0..8usize {
        let x: i32 = if i & 1 == 0 { -64 } else { 64 };
        let y: i32 = if i & 2 == 0 { -64 } else { 64 };
        let z: i32 = if i & 4 == 0 { -64 } else { 64 };
        // rotate around Y
        let rx = (x * cyw + z * sy) / 256;
        let rz = (-x * sy + z * cyw) / 256;
        // rotate around X
        let ry = (y * cxw - rz * sx) / 256;
        let rz2 = (y * sx + rz * cxw) / 256;
        let d = (rz2 + 260).max(60);
        out[i] = (cx + (rx * scale) / d, cy + (ry * scale) / d);
    }
    out
}

pub fn plasma_rgb(x: usize, y: usize, tick: u32) -> u32 {
    let t = tick as i32;
    let v1 = tri_sin(x as i32 * 3 + t * 4);
    let v2 = tri_sin(y as i32 * 4 - t * 3);
    let v3 = tri_sin((x as i32 + y as i32) * 2 + t * 2);
    let r = (128 + (v1 + v3) / 4).clamp(0, 255) as u32;
    let g = (128 + (v2 + v1) / 4).clamp(0, 255) as u32;
    let b = (150 + (v3 + v2) / 4).clamp(0, 255) as u32;
    (r << 16) | (g << 8) | b
}
