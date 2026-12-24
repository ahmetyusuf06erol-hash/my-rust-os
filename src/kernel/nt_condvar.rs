pub struct CondVar {
    waiters: u32,
    seq: u64,
}

impl CondVar {
    pub const fn new() -> Self {
        CondVar {
            waiters: 0,
            seq: 0,
        }
    }

    pub fn wake_one(&mut self) -> bool {
        if self.waiters > 0 {
            self.waiters -= 1;
            true
        } else {
            false
        }
    }

    pub fn wake_all(&mut self) -> u32 {
        let count = self.waiters;
        self.waiters = 0;
        count
    }

    pub fn add_waiter(&mut self) {
        self.waiters += 1;
        self.seq += 1;
    }
}
