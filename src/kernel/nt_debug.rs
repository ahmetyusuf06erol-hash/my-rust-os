pub struct DebugLog {
    buf: [u8; 256],
    len: usize,
}

impl DebugLog {
    pub const fn new() -> Self {
        DebugLog {
            buf: [0; 256],
            len: 0,
        }
    }

    pub fn append(&mut self, msg: &str) {
        if self.len + msg.len() > self.buf.len() {
            return;
        }
        self.buf[self.len..self.len + msg.len()].copy_from_slice(msg.as_bytes());
        self.len += msg.len();
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }
}
