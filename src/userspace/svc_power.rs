pub struct PowerSvc {
    pub idle_secs: u32,
    pub sleep_after_secs: u32,
    pub screen_dim: bool,
    last_activity: u32,
}

impl PowerSvc {
    pub const fn new() -> Self {
        PowerSvc {
            idle_secs: 0,
            sleep_after_secs: 0,
            screen_dim: false,
            last_activity: 0,
        }
    }

    pub fn tick_sec(&mut self) {
        if self.idle_secs < self.sleep_after_secs {
            self.idle_secs += 1;
        }
    }

    pub fn user_activity(&mut self) {
        self.idle_secs = 0;
        self.last_activity = 0;
    }
}
