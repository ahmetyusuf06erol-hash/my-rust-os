pub const PIT_BASE_HZ: u32 = 1_193_182;

pub const fn calc_divisor(target_hz: u32) -> u16 {
    if target_hz == 0 {
        return 65535;
    }
    let d = PIT_BASE_HZ / target_hz;
    if d < 1 {
        1
    } else if d > 65535 {
        65535
    } else {
        d as u16
    }
}

pub struct PitState {
    pub hz: u32,
    pub divisor: u16,
    pub ticks: u64,
}

impl PitState {
    pub const fn new(hz: u32) -> Self {
        Self {
            hz,
            divisor: calc_divisor(hz),
            ticks: 0,
        }
    }

    pub fn on_tick(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
    }
}
