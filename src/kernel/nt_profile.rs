pub struct PerfCounter {
    pub samples: u64,
    pub min_cycles: u64,
    pub max_cycles: u64,
    pub total_cycles: u64,
}

impl PerfCounter {
    pub const fn new() -> Self {
        PerfCounter {
            samples: 0,
            min_cycles: u64::MAX,
            max_cycles: 0,
            total_cycles: 0,
        }
    }

    pub fn record(&mut self, cycles: u64) {
        self.samples += 1;
        if cycles < self.min_cycles {
            self.min_cycles = cycles;
        }
        if cycles > self.max_cycles {
            self.max_cycles = cycles;
        }
        self.total_cycles += cycles;
    }

    pub fn avg_cycles(&self) -> u64 {
        if self.samples == 0 {
            0
        } else {
            self.total_cycles / self.samples
        }
    }
}
