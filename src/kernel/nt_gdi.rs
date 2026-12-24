pub type Hdc = u64;
pub type ColorRef = u32;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Rect { left: l, top: t, right: r, bottom: b }
    }

    pub const fn width(&self) -> i32 {
        self.right - self.left
    }

    pub const fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> ColorRef {
    (r as ColorRef) | ((g as ColorRef) << 8) | ((b as ColorRef) << 16)
}
