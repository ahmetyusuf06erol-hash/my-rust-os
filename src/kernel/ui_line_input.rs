pub struct GuiLineInput {
    buf: [u8; 48],
    len: usize,
}

impl GuiLineInput {
    pub const fn new() -> Self {
        GuiLineInput {
            buf: [0; 48],
            len: 0,
        }
    }

    pub fn push(&mut self, b: u8) {
        if self.len < self.buf.len() {
            self.buf[self.len] = b;
            self.len += 1;
        }
    }

    pub fn pop(&mut self) {
        if self.len > 0 {
            self.len -= 1;
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}
