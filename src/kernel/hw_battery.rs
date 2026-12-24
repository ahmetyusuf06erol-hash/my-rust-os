#[derive(Copy, Clone)]
pub struct BatteryInfo {
    pub present: bool,
    pub charging: bool,
    pub percent: u8,
}

impl BatteryInfo {
    pub const fn desktop_ac() -> Self {
        BatteryInfo {
            present: true,
            charging: true,
            percent: 100,
        }
    }

    pub const fn is_low(&self) -> bool {
        self.percent < 20
    }
}
