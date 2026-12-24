pub struct VfAllocator {
    total_vfs: u32,
    active_mask: u32,
}

impl VfAllocator {
    /// Creates a new `VfAllocator` with the specified total number of VFs.
    pub const fn new(total_vfs: u32) -> Self {
        VfAllocator {
            total_vfs,
            active_mask: 0,
        }
    }

    /// Allocates a virtual function (VF) and returns its index if available.
    pub fn alloc_vf(&mut self) -> Option<u32> {
        for i in 0..self.total_vfs {
            if self.active_mask & (1 << i) == 0 {
                self.active_mask |= 1 << i;
                return Some(i);
            }
        }
        None
    }

    /// Frees the specified virtual function (VF).
    pub fn free_vf(&mut self, vf: u32) {
        if vf < self.total_vfs {
            self.active_mask &= !(1 << vf);
        }
    }

    /// Checks if a virtual function (VF) is currently allocated.
    pub fn is_vf_allocated(&self, vf: u32) -> bool {
        if vf < self.total_vfs {
            self.active_mask & (1 << vf) != 0
        } else {
            false
        }
    }

    /// Returns the total number of virtual functions.
    pub fn total_vfs(&self) -> u32 {
        self.total_vfs
    }

    /// Returns the number of currently allocated virtual functions.
    pub fn allocated_vfs(&self) -> u32 {
        self.active_mask.count_ones()
    }
}
