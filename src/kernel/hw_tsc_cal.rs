pub struct TscClock {
    pub mhz: u64,
}

impl TscClock {
    pub const fn new(mhz: u64) -> Self {
        TscClock { mhz }
    }

    pub const fn cycles_to_us(&self, cycles: u64) -> u64 {
        cycles * 1_000_000 / self.mhz
    }

    pub const fn cycles_to_ms(&self, cycles: u64) -> u64 {
        cycles * 1_000 / self.mhz
    }
}
