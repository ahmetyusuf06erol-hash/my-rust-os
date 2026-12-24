pub struct MultiNotes {
    pub lines: [[u8; 44]; 6],
    pub lens: [usize; 6],
    pub cur_line: usize,
}

impl MultiNotes {
    pub const fn new() -> Self {
        MultiNotes {
            lines: [[0; 44]; 6],
            lens: [0; 6],
            cur_line: 0,
        }
    }

    pub fn push_char(&mut self, b: u8) {
        if self.lens[self.cur_line] < 44 {
            self.lines[self.cur_line][self.lens[self.cur_line]] = b;
            self.lens[self.cur_line] += 1;
        }
    }

    pub fn newline(&mut self) {
        if self.cur_line < 5 {
            self.cur_line += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.lens[self.cur_line] > 0 {
            self.lens[self.cur_line] -= 1;
        }
    }

    pub fn line_str(&self, row: usize) -> &str {
        core::str::from_utf8(&self.lines[row][..self.lens[row]]).unwrap_or("")
    }

    pub fn total_chars(&self) -> usize {
        self.lens.iter().sum()
    }
}
