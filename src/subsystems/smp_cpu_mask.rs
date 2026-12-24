pub struct CpuMask(u64);

impl CpuMask {
    /// Creates a new CPU mask with all bits set to 0.
    pub const fn new() -> Self {
        CpuMask(0)
    }

    /// Sets the bit corresponding to the given CPU.
    pub fn set(&mut self, cpu: u8) {
        self.0 |= 1 << cpu;
    }

    /// Clears the bit corresponding to the given CPU.
    pub fn clear(&mut self, cpu: u8) {
        self.0 &= !(1 << cpu);
    }

    /// Tests if the bit corresponding to the given CPU is set.
    pub fn test(&self, cpu: u8) -> bool {
        self.0 & (1 << cpu) != 0
    }

    /// Counts the number of CPUs set in the mask.
    pub fn count(&self) -> u32 {
        self.0.count_ones()
    }

    /// Returns the first CPU set in the mask, if any.
    pub fn first_cpu(&self) -> Option<u8> {
        self.0.trailing_zeros().try_into().ok()
    }

    /// Returns the last CPU set in the mask, if any.
    pub fn last_cpu(&self) -> Option<u8> {
        self.0.leading_zeros().checked_sub(64).and_then(|z| z.try_into().ok())
    }

    /// Returns the next CPU set after the given CPU, if any.
    pub fn next_cpu(&self, cpu: u8) -> Option<u8> {
        let next = self.0 & !(1 << cpu);
        next.trailing_zeros().try_into().ok()
    }
}
