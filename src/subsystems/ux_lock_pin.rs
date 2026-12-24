pub struct PinBuffer {
    digits: [u8; 4],
    len: usize,
}

impl PinBuffer {
    /// Creates a new empty PinBuffer.
    pub const fn new() -> Self {
        PinBuffer {
            digits: [0; 4],
            len: 0,
        }
    }

    /// Adds a digit to the PinBuffer if it has space.
    pub fn push(&mut self, digit: u8) {
        if self.len < 4 {
            self.digits[self.len] = digit;
            self.len += 1;
        }
    }

    /// Clears all digits from the PinBuffer.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Checks if the PinBuffer matches the expected 4-digit sequence.
    pub fn matches(&self, expected: &[u8; 4]) -> bool {
        self.len == 4 && self.digits == *expected
    }

    /// Returns the current length of the PinBuffer.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns a slice of the digits in the PinBuffer.
    pub fn as_slice(&self) -> &[u8] {
        &self.digits[..self.len]
    }
}
