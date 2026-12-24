pub struct GpuFence {
    pub completed: u64,
    pub submitted: u64,
}

impl GpuFence {
    pub const fn new() -> Self {
        GpuFence {
            completed: 0,
            submitted: 0,
        }
    }

    pub fn next_signal(&mut self) -> u64 {
        self.submitted += 1;
        self.submitted
    }

    pub fn mark_completed(&mut self, val: u64) {
        self.completed = val;
    }

    pub fn is_signaled(&self, val: u64) -> bool {
        self.completed >= val
    }
}
