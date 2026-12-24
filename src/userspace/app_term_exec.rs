pub struct DeskTerm {
    pub hist: [[u8; 48]; 6],
    pub hlens: [usize; 6],
    pub input: [u8; 36],
    pub ilen: usize,
}

impl DeskTerm {
    pub const fn new() -> Self {
        DeskTerm {
            hist: [[0; 48]; 6],
            hlens: [0; 6],
            input: [0; 36],
            ilen: 0,
        }
    }

    pub fn push_line(&mut self, s: &str) {
        for i in 0..5 {
            self.hist[i] = self.hist[i + 1];
            self.hlens[i] = self.hlens[i + 1];
        }
        let bytes = s.as_bytes();
        let n = bytes.len().min(48);
        self.hist[5] = [0u8; 48];
        self.hist[5][..n].copy_from_slice(&bytes[..n]);
        self.hlens[5] = n;
    }

    pub fn push_char(&mut self, b: u8) {
        if self.ilen < self.input.len() {
            self.input[self.ilen] = b;
            self.ilen += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.ilen > 0 {
            self.ilen -= 1;
        }
    }

    pub fn clear_input(&mut self) {
        self.input = [0; 36];
        self.ilen = 0;
    }

    pub fn input_str(&self) -> &str {
        core::str::from_utf8(&self.input[..self.ilen.min(36)]).unwrap_or("")
    }

    pub fn hist_str(&self, row: usize) -> &str {
        if row >= 6 {
            return "";
        }
        let n = self.hlens[row].min(48);
        core::str::from_utf8(&self.hist[row][..n]).unwrap_or("")
    }
}
