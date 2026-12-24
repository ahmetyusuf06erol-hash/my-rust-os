pub const fn center_text_x(box_x: usize, box_w: usize, text_len: usize) -> usize {
    (box_x + (box_w - text_len) / 2) as usize
}

pub const fn pct_width(total_w: usize, pct: u8) -> usize {
    if pct > 100 {
        total_w
    } else {
        (total_w * pct as usize) / 100
    }
}

pub const fn point_in_rect(px: i32, py: i32, rx: i32, ry: i32, rw: i32, rh: i32) -> bool {
    px >= rx && px < rx + rw && py >= ry && py < ry + rh
}
