pub struct SrwLock {
    readers: u32,
    writer: bool,
}

impl SrwLock {
    pub const fn new() -> Self {
        SrwLock {
            readers: 0,
            writer: false,
        }
    }

    pub fn try_read(&mut self) -> bool {
        if !self.writer {
            self.readers += 1;
            true
        } else {
            false
        }
    }

    pub fn release_read(&mut self) {
        self.readers -= 1;
    }

    pub fn try_write(&mut self) -> bool {
        if self.readers == 0 && !self.writer {
            self.writer = true;
            true
        } else {
            false
        }
    }

    pub fn release_write(&mut self) {
        self.writer = false;
    }
}
