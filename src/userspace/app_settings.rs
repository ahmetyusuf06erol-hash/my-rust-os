pub struct SystemSettings {
    pub theme_idx: u8,
    pub volume: u8,
    pub brightness: u8,
    pub aero_snap: bool,
    pub glass_blur: bool,
}

impl SystemSettings {
    pub const fn defaults() -> Self {
        SystemSettings {
            theme_idx: 0,
            volume: 50,
            brightness: 70,
            aero_snap: true,
            glass_blur: true,
        }
    }

    pub fn cycle_theme(&mut self) {
        self.theme_idx = self.theme_idx.wrapping_add(1);
    }

    pub fn set_volume(&mut self, v: u8) {
        self.volume = v.clamp(0, 100);
    }
}
