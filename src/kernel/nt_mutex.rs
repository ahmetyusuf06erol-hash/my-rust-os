pub struct NtMutex {
    pub owner_tid: u32,
    pub count: u32,
}

impl NtMutex {
    pub const fn new() -> Self {
        NtMutex {
            owner_tid: 0,
            count: 0,
        }
    }

    pub fn try_acquire(&mut self, tid: u32) -> bool {
        if self.owner_tid == tid {
            self.count += 1;
            true
        } else if self.owner_tid == 0 {
            self.owner_tid = tid;
            self.count = 1;
            true
        } else {
            false
        }
    }

    pub fn release(&mut self, tid: u32) -> bool {
        if self.owner_tid == tid {
            self.count -= 1;
            if self.count == 0 {
                self.owner_tid = 0;
            }
            true
        } else {
            false
        }
    }

    pub fn is_locked(&self) -> bool {
        self.owner_tid != 0
    }
}
