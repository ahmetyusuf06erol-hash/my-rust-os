pub struct Stopwatch {
    pub running: bool,
    pub elapsed_ms: u64,
}

impl Stopwatch {
    pub const fn new() -> Self {
        Stopwatch {
            running: false,
            elapsed_ms: 0,
        }
    }

    pub fn toggle(&mut self) {
        self.running = !self.running;
    }

    pub fn tick(&mut self, dt_ms: u64) {
        if self.running {
            self.elapsed_ms += dt_ms;
        }
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.elapsed_ms = 0;
    }
}
