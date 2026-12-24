pub struct ThemeEngine {
    pub accent: u32,
    pub glass_alpha: u8,
    pub dark: bool,
}

impl ThemeEngine {
    pub const fn glass_default() -> Self {
        ThemeEngine {
            accent: 0xFFFFFF,
            glass_alpha: 128,
            dark: false,
        }
    }

    pub fn set_accent(&mut self, rgb: u32) {
        self.accent = rgb;
    }

    pub fn set_glass_alpha(&mut self, a: u8) {
        self.glass_alpha = a;
    }
}
