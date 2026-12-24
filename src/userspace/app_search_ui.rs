#![allow(dead_code)]
pub struct SearchUiState {
    pub query: [u8; 28],
    pub qlen: usize,
    pub cat: u8,
}

impl SearchUiState {
    pub const fn new() -> Self {
        Self {
            query: [0; 28],
            qlen: 0,
            cat: 0,
        }
    }

    pub fn query_str(&self) -> &str {
        core::str::from_utf8(&self.query[..self.qlen]).unwrap_or("")
    }

    pub fn push_char(&mut self, b: u8) {
        if b >= 32 && b <= 126 && self.qlen < 27 {
            self.query[self.qlen] = b;
            self.qlen += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.qlen > 0 {
            self.qlen -= 1;
        }
    }

    pub fn clear(&mut self) {
        self.qlen = 0;
    }

    pub fn set_cat(&mut self, c: u8) {
        self.cat = c % 5;
    }
}
