#[derive(Copy, Clone)]
pub struct MmioWindow {
    pub base: u64,
    pub size: usize,
}

impl MmioWindow {
    pub const fn new(base: u64, size: usize) -> Self {
        MmioWindow { base, size }
    }

    pub const fn offset_addr(&self, off: usize) -> Option<u64> {
        if off + 4 <= self.size {
            Some(self.base + off as u64)
        } else {
            None
        }
    }
}
