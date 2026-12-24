pub struct TelemetryRing {
    cpu: [u8; 32],
    mem: [u8; 32],
    idx: usize,
}

impl TelemetryRing {
    pub const fn new() -> Self {
        TelemetryRing {
            cpu: [0; 32],
            mem: [0; 32],
            idx: 0,
        }
    }

    pub fn sample(&mut self, cpu_pct: u8, mem_pct: u8) {
        self.cpu[self.idx] = cpu_pct;
        self.mem[self.idx] = mem_pct;
        self.idx = (self.idx + 1) % 32;
    }

    pub fn avg_cpu(&self) -> u8 {
        let mut sum = 0;
        for &value in &self.cpu {
            sum += value as u16;
        }
        (sum / 32) as u8
    }
}
