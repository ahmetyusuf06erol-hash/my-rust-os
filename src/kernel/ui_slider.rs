#[derive(Copy, Clone)]
pub struct UiSlider {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub value: u8,
}

impl UiSlider {
    pub const fn new(x: i32, y: i32, w: i32, value: u8) -> Self {
        UiSlider { x, y, w, value }
    }

    pub fn set_from_mouse(&mut self, mx: i32) {
        if mx >= self.x && mx < self.x + self.w {
            let pos = mx - self.x;
            self.value = (pos * 100 / self.w) as u8;
        } else {
            self.value = 0;
        }
    }
}
