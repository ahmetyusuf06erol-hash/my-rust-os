pub struct Notepad {
    buf: [u8; 256],
    len: usize,
    pub dirty: bool,
}

impl Notepad {
    pub const fn new() -> Self {
        Notepad {
            buf: [0; 256],
            len: 0,
            dirty: false,
        }
    }

    pub fn insert_byte(&mut self, b: u8) {
        if self.len < self.buf.len() {
            self.buf[self.len] = b;
            self.len += 1;
            self.dirty = true;
        }
    }

    pub fn backspace(&mut self) {
        if self.len > 0 {
            self.len -= 1;
            self.dirty = true;
        }
    }

    pub fn text(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }
}
