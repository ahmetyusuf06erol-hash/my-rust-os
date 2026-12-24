use core::hash::{Hash, Hasher};

/// A simple Xorshift64 random number generator.
pub struct Xorshift64 {
    state: u64,
}

impl Xorshift64 {
    /// Creates a new Xorshift64 instance with the given seed.
    pub fn new(seed: u64) -> Self {
        Xorshift64 { state: seed }
    }

    /// Fills the provided buffer with random bytes.
    pub fn fill_bytes(&mut self, out: &mut [u8]) {
        for byte in out.iter_mut() {
            *byte = self.next();
        }
    }

    /// Generates the next random byte.
    fn next(&mut self) -> u8 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        (x as u8)
    }
}

impl Xorshift64 {
    /// Generates a random u32.
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x as u32
    }

    /// Generates a random u64.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}
