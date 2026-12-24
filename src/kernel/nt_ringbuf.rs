pub struct ByteRing {
    buf: [u8; 128],
    head: usize,
    tail: usize,
    len: usize,
}

impl ByteRing {
    pub const fn new() -> Self {
        ByteRing {
            buf: [0; 128],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, b: u8) -> bool {
        if self.len == 128 {
            false
        } else {
            self.buf[self.head] = b;
            self.head = (self.head + 1) % 128;
            self.len += 1;
            true
        }
    }

    pub fn pop(&mut self) -> Option<u8> {
        if self.len == 0 {
            None
        } else {
            let b = self.buf[self.tail];
            self.tail = (self.tail + 1) % 128;
            self.len -= 1;
            Some(b)
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }
}
