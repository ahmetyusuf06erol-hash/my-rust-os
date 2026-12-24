/// Tracks memory allocations and deallocations to detect leaks.
pub struct AllocTracker {
    allocs: u64,
    frees: u64,
    bytes_live: u64,
}

impl AllocTracker {
    /// Creates a new `AllocTracker`.
    pub fn new() -> Self {
        AllocTracker {
            allocs: 0,
            frees: 0,
            bytes_live: 0,
        }
    }

    /// Records an allocation of `size` bytes.
    pub fn on_alloc(&mut self, size: usize) {
        self.allocs += 1;
        self.bytes_live += size as u64;
    }

    /// Records a deallocation of `size` bytes.
    pub fn on_free(&mut self, size: usize) {
        self.frees += 1;
        self.bytes_live -= size as u64;
    }

    /// Returns the number of allocations that have not been freed.
    pub fn leaked_count(&self) -> u64 {
        self.allocs - self.frees
    }

    /// Returns the total number of bytes currently allocated.
    pub fn bytes_live(&self) -> u64 {
        self.bytes_live
    }
}
