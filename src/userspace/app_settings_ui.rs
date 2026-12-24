pub struct SettingsUi {
    pub blur_enabled: bool,
    pub volume: u8,
    pub show_fps: bool,
    pub auto_snap: bool,
}

impl SettingsUi {
    pub const fn defaults() -> Self {
        SettingsUi {
            blur_enabled: true,
            volume: 75,
            show_fps: true,
            auto_snap: true,
        }
    }

    pub fn toggle_blur(&mut self) {
        self.blur_enabled = !self.blur_enabled;
    }

    pub fn vol_up(&mut self) {
        if self.volume < 100 {
            self.volume += 1;
        }
    }

    pub fn vol_down(&mut self) {
        if self.volume > 0 {
            self.volume -= 1;
        }
    }

    pub fn toggle_snap(&mut self) {
        self.auto_snap = !self.auto_snap;
    }
}
