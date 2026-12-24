pub struct CommandPoolAllocator {
    used_mask: u32,
    alloc_buf: [u32; 32],
}

impl CommandPoolAllocator {
    /// Creates a new `CommandPoolAllocator` with all resources available.
    pub const fn new() -> Self {
        CommandPoolAllocator {
            used_mask: 0,
            alloc_buf: [0; 32],
        }
    }

    /// Allocates a new resource, returning its index if available.
    pub fn alloc(&mut self) -> Option<usize> {
        for i in 0..32 {
            if self.used_mask & (1 << i) == 0 {
                self.used_mask |= 1 << i;
                self.alloc_buf[i] += 1;
                return Some(i);
            }
        }
        None
    }

    /// Resets all resources, making them available again.
    pub fn reset_all(&mut self) {
        self.used_mask = 0;
        for i in 0..32 {
            self.alloc_buf[i] = 0;
        }
    }

    /// Returns the number of currently active resources.
    pub fn active_count(&self) -> usize {
        self.alloc_buf.iter().map(|&x| x as usize).sum()
    }

    /// Checks if a specific resource is currently allocated.
    pub fn is_allocated(&self, index: usize) -> bool {
        index < 32 && self.used_mask & (1 << index) != 0
    }

    /// Frees a specific resource if it is currently allocated.
    pub fn free(&mut self, index: usize) {
        if index < 32 && self.used_mask & (1 << index) != 0 {
            self.used_mask &= !(1 << index);
            self.alloc_buf[index] -= 1;
        }
    }
}
