pub struct RtlBitmap {
    words: [u64; 4],
}

impl RtlBitmap {
    pub const fn new() -> Self {
        RtlBitmap { words: [0; 4] }
    }

    pub fn set_bit(&mut self, idx: usize) {
        let word_idx = idx / 64;
        let bit_idx = idx % 64;
        self.words[word_idx] |= 1 << bit_idx;
    }

    pub fn clear_bit(&mut self, idx: usize) {
        let word_idx = idx / 64;
        let bit_idx = idx % 64;
        self.words[word_idx] &= !(1 << bit_idx);
    }

    pub fn test_bit(&self, idx: usize) -> bool {
        let word_idx = idx / 64;
        let bit_idx = idx % 64;
        (self.words[word_idx] & (1 << bit_idx)) != 0
    }

    pub fn count_set(&self) -> usize {
        self.words.iter().map(|&word| word.count_ones() as usize).sum()
    }
}
