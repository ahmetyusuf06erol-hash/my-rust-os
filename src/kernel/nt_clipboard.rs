pub struct Clipboard {
    buf: [u8; 128],
    len: usize,
}

impl Clipboard {
    pub const fn new() -> Self {
        Clipboard { buf: [0; 128], len: 0 }
    }

    pub fn set_text(&mut self, text: &str) -> usize {
        let bytes = text.as_bytes();
        if bytes.len() > 128 {
            self.len = 128;
        } else {
            self.len = bytes.len();
        }
        self.buf[..self.len].copy_from_slice(&bytes[..self.len]);
        self.len
    }

    pub fn get_text(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}
