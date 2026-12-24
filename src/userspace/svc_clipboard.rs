pub struct ClipHistory {
    slots: [[u8; 32]; 4],
    lens: [usize; 4],
    head: usize,
}

impl ClipHistory {
    pub const fn new() -> Self {
        ClipHistory {
            slots: [[0; 32]; 4],
            lens: [0; 4],
            head: 0,
        }
    }

    pub fn push(&mut self, s: &str) {
        let len = s.len().min(32);
        self.slots[self.head].copy_from_slice(&s.as_bytes()[..len]);
        self.lens[self.head] = len;
        self.head = (self.head + 1) % 4;
    }

    pub fn latest(&self) -> &str {
        let index = (self.head + 3) % 4;
        let len = self.lens[index];
        core::str::from_utf8(&self.slots[index][..len]).unwrap()
    }
}
