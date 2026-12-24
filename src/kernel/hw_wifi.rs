#[derive(Copy, Clone)]
pub struct WifiAp {
    pub rssi: i8,
    pub channel: u8,
    pub encrypted: bool,
}

impl WifiAp {
    pub const fn signal_bars(&self) -> u8 {
        if self.rssi <= -100 {
            0
        } else if self.rssi <= -80 {
            1
        } else if self.rssi <= -60 {
            2
        } else if self.rssi <= -40 {
            3
        } else {
            4
        }
    }
}
