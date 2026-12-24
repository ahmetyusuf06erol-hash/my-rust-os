pub struct NtSemaphore {
    pub count: i32,
    pub max_count: i32,
}

impl NtSemaphore {
    pub const fn new(initial: i32, max_count: i32) -> Self {
        NtSemaphore {
            count: initial,
            max_count,
        }
    }

    pub fn try_wait(&mut self) -> bool {
        if self.count > 0 {
            self.count -= 1;
            true
        } else {
            false
        }
    }

    pub fn release(&mut self, delta: i32) -> bool {
        if self.count + delta <= self.max_count {
            self.count += delta;
            true
        } else {
            false
        }
    }
}
