pub struct ToastState {
    pub active: bool,
    pub ttl: u32,
    pub code: u8,
}

impl ToastState {
    pub const fn new() -> Self {
        ToastState {
            active: false,
            ttl: 0,
            code: 0,
        }
    }

    pub fn show(&mut self, code: u8, ttl: u32) {
        self.active = true;
        self.code = code;
        self.ttl = ttl;
    }

    pub fn tick(&mut self) {
        if self.active {
            self.ttl -= 1;
            if self.ttl == 0 {
                self.active = false;
            }
        }
    }

    pub fn label(&self) -> &'static str {
        match self.code {
            0 => "",
            1 => "Theme Switched",
            2 => "Win64 App Executed",
            3 => "WoW64 32-bit Executed",
            _ => "AuroraOS Ready",
        }
    }
}
