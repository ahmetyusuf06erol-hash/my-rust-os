pub struct CriticalSection {
    pub owner_tid: u32,
    pub recursion: u32,
}

impl CriticalSection {
    pub const fn new() -> Self {
        CriticalSection {
            owner_tid: 0,
            recursion: 0,
        }
    }

    pub fn enter(&mut self, tid: u32) -> bool {
        if self.owner_tid == tid {
            self.recursion += 1;
            true
        } else if self.owner_tid == 0 {
            self.owner_tid = tid;
            self.recursion = 1;
            true
        } else {
            false
        }
    }

    pub fn leave(&mut self, tid: u32) -> bool {
        if self.owner_tid == tid {
            self.recursion -= 1;
            if self.recursion == 0 {
                self.owner_tid = 0;
            }
            true
        } else {
            false
        }
    }
}
