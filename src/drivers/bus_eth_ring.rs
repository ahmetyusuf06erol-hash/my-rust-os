#[derive(Copy, Clone)]
pub struct NicDesc {
    pub buf_phys: u64,
    pub len: u16,
    pub done: bool,
}

pub struct NicRing {
    descs: [NicDesc; 16],
    head: usize,
    tail: usize,
}

impl NicRing {
    pub const fn new() -> Self {
        NicRing {
            descs: [NicDesc { buf_phys: 0, len: 0, done: false }; 16],
            head: 0,
            tail: 0,
        }
    }

    pub fn push_tx(&mut self, phys: u64, len: u16) -> bool {
        if (self.tail + 1) % self.descs.len() == self.head {
            return false;
        }
        self.descs[self.tail].buf_phys = phys;
        self.descs[self.tail].len = len;
        self.descs[self.tail].done = false;
        self.tail = (self.tail + 1) % self.descs.len();
        true
    }
}
