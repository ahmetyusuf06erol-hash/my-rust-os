pub const CTX_ITEMS: usize = 6;
pub const CTX_W: i32 = 164;
pub const CTX_ITEM_H: i32 = 26;

pub struct DeskCtxMenu {
    pub open: bool,
    pub x: i32,
    pub y: i32,
}

impl DeskCtxMenu {
    pub const fn new() -> Self {
        Self { open: false, x: 0, y: 0 }
    }

    pub fn show(&mut self, x: i32, y: i32, sw: i32, sh: i32) {
        let h = CTX_ITEMS as i32 * CTX_ITEM_H + 8;
        self.x = x.clamp(8, (sw - CTX_W - 8).max(8));
        self.y = y.clamp(34, (sh - h - 8).max(34));
        self.open = true;
    }

    pub fn hide(&mut self) {
        self.open = false;
    }

    pub fn hit_item(&self, mx: i32, my: i32) -> Option<usize> {
        if !self.open {
            return None;
        }
        if mx >= self.x && mx < self.x + CTX_W && my >= self.y + 4 {
            let idx = (my - (self.y + 4)) / CTX_ITEM_H;
            if idx >= 0 && (idx as usize) < CTX_ITEMS {
                return Some(idx as usize);
            }
        }
        None
    }

    pub fn item_label(idx: usize) -> &'static str {
        match idx {
            0 => "Open Terminal",
            1 => "Open Calculator",
            2 => "Open Notepad",
            3 => "System Settings",
            4 => "Next Wallpaper",
            _ => "Switch Theme",
        }
    }
}
