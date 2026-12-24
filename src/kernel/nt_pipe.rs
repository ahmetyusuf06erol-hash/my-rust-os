pub struct NamedPipe {
    buf: [u8; 256],
    head: usize,
    tail: usize,
    len: usize,
}

impl NamedPipe {
    pub const fn new() -> Self {
        NamedPipe {
            buf: [0; 256],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, data: &[u8]) -> usize {
        let mut written = 0;
        for &byte in data {
            if self.len < self.buf.len() {
                self.buf[(self.head + self.len) % self.buf.len()] = byte;
                self.len += 1;
                written += 1;
            } else {
                break;
            }
        }
        written
    }

    pub fn read(&mut self, out: &mut [u8]) -> usize {
        let mut read = 0;
        while self.len > 0 && read < out.len() {
            out[read] = self.buf[self.tail];
            self.tail = (self.tail + 1) % self.buf.len();
            self.len -= 1;
            read += 1;
        }
        read
    }

    pub fn available(&self) -> usize {
        self.len
    }
}
