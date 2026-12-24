#[derive(Copy, Clone)]
pub struct LaunchRecord {
    pub used: bool,
    pub is_64bit: bool,
    pub exit_code: u32,
}

pub struct Win32RunnerLog {
    records: [LaunchRecord; 8],
    count: usize,
}

impl Win32RunnerLog {
    pub const fn new() -> Self {
        Win32RunnerLog {
            records: [LaunchRecord { used: false, is_64bit: false, exit_code: 0 }; 8],
            count: 0,
        }
    }

    pub fn record(&mut self, is_64bit: bool, exit_code: u32) {
        if self.count < self.records.len() {
            self.records[self.count] = LaunchRecord {
                used: true,
                is_64bit,
                exit_code,
            };
            self.count += 1;
        }
    }

    pub fn total_launched(&self) -> usize {
        self.count
    }
}
