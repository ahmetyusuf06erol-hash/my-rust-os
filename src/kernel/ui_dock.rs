pub const DOCK_ITEMS: usize = 8;
pub const DOCK_ICON_SIZE: i32 = 48;
pub const DOCK_GAP: i32 = 10;
pub const DOCK_PAD: i32 = 14;
pub const DOCK_VPAD: i32 = 8;

pub fn dock_bounds(screen_w: i32, screen_h: i32) -> (i32, i32, i32, i32) {
    let dock_width = DOCK_ITEMS as i32 * DOCK_ICON_SIZE
        + (DOCK_ITEMS as i32 - 1) * DOCK_GAP
        + 2 * DOCK_PAD;
    let dock_height = DOCK_ICON_SIZE + 2 * DOCK_VPAD;
    let x = (screen_w - dock_width) / 2;
    let y = screen_h - dock_height - 10;
    (x, y, dock_width, dock_height)
}

pub fn dock_item_rect(screen_w: i32, screen_h: i32, idx: usize) -> (i32, i32, i32, i32) {
    let (x, y, _, _) = dock_bounds(screen_w, screen_h);
    let item_x = x + DOCK_PAD + idx as i32 * (DOCK_ICON_SIZE + DOCK_GAP);
    (item_x, y + DOCK_VPAD, DOCK_ICON_SIZE, DOCK_ICON_SIZE)
}

pub fn hit_dock_item(screen_w: i32, screen_h: i32, mx: i32, my: i32) -> Option<usize> {
    for i in 0..DOCK_ITEMS {
        let (ix, iy, iw, ih) = dock_item_rect(screen_w, screen_h, i);
        if mx >= ix && mx < ix + iw && my >= iy && my < iy + ih {
            return Some(i);
        }
    }
    None
}
