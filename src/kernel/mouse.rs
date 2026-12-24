// Co-authored with local qwen2.5-coder:7b
// Reviewed & refined: crisp 11x16 arrow pointer bitmap with black outline & white fill.

use crate::kernel::fb::Framebuffer;

pub struct MouseState {
    pub x: usize,
    pub y: usize,
    pub left_down: bool,
    pub right_down: bool,
}

const ARROW: [&[u8; 11]; 16] = [
    b"1..........",
    b"11.........",
    b"121........",
    b"1221.......",
    b"12221......",
    b"122221.....",
    b"1222221....",
    b"12222221...",
    b"122222221..",
    b"1222222221.",
    b"12222211111",
    b"1221221....",
    b"121.1221...",
    b"11..1221...",
    b"1....1221..",
    b".....111...",
];

impl MouseState {
    pub const fn new(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
            left_down: false,
            right_down: false,
        }
    }

    pub fn move_by(&mut self, dx: i32, dy: i32, max_w: usize, max_h: usize) {
        let mw = max_w.saturating_sub(1) as i32;
        let mh = max_h.saturating_sub(1) as i32;
        self.x = ((self.x as i32) + dx).clamp(0, mw) as usize;
        self.y = ((self.y as i32) + dy).clamp(0, mh) as usize;
    }

    pub fn set_abs(&mut self, x: usize, y: usize, max_w: usize, max_h: usize) {
        self.x = x.min(max_w.saturating_sub(1));
        self.y = y.min(max_h.saturating_sub(1));
    }

    pub fn draw_cursor(&self, fb: &mut Framebuffer) {
        for (ry, row) in ARROW.iter().enumerate() {
            for (rx, &cell) in row.iter().enumerate() {
                match cell {
                    b'1' => fb.put_pixel(self.x + rx, self.y + ry, 0x000000),
                    b'2' => fb.put_pixel(self.x + rx, self.y + ry, 0xFFFFFF),
                    _ => {}
                }
            }
        }
    }
}
