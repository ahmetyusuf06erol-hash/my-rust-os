pub struct SystemClock {
    pub boot_tsc: u64,
    pub tsc_mhz: u64,
}

impl SystemClock {
    pub const fn new(boot_tsc: u64, tsc_mhz: u64) -> Self {
        SystemClock { boot_tsc, tsc_mhz }
    }

    pub fn elapsed_ticks(&self, now_tsc: u64) -> u64 {
        if self.tsc_mhz == 0 {
            0
        } else {
            now_tsc - self.boot_tsc
        }
    }

    pub fn uptime_ms(&self, now_tsc: u64) -> u64 {
        if self.tsc_mhz == 0 {
            0
        } else {
            (self.elapsed_ticks(now_tsc) * 1000) / self.tsc_mhz
        }
    }
}
