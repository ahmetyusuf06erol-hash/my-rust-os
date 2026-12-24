pub const SHORTCUT_COUNT: usize = 4;

pub fn shortcut_rect(idx: usize) -> (i32, i32, i32, i32) {
    (18, 52 + idx as i32 * 82, 90, 74)
}

pub fn shortcut_label(idx: usize) -> &'static str {
    match idx {
        0 => "HELLO64",
        1 => "HELLO32",
        2 => "DLLAPP64",
        3 => "MSGBOX64",
        _ => "APP",
    }
}

pub fn hit_shortcut(mx: i32, my: i32) -> Option<usize> {
    for idx in 0..SHORTCUT_COUNT {
        let (x, y, w, h) = shortcut_rect(idx);
        if mx >= x && mx < x + w && my >= y && my < y + h {
            return Some(idx);
        }
    }
    None
}
