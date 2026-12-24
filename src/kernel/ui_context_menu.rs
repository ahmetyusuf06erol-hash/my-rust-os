pub struct ContextMenu {
    pub open: bool,
    pub x: i32,
    pub y: i32,
    pub item_count: usize,
}

impl ContextMenu {
    pub const fn new() -> Self {
        ContextMenu {
            open: false,
            x: 0,
            y: 0,
            item_count: 0,
        }
    }

    pub fn show(&mut self, x: i32, y: i32) {
        self.open = true;
        self.x = x;
        self.y = y;
    }

    pub fn hide(&mut self) {
        self.open = false;
    }

    pub fn hit_item(&self, mx: i32, my: i32) -> Option<usize> {
        if self.open && mx >= self.x && mx < self.x + 140 && my >= self.y && my < self.y + 24 * self.item_count as i32 {
            Some(((my - self.y) / 24) as usize)
        } else {
            None
        }
    }
}
