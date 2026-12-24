pub struct PassGraph {
    done_mask: u8,
    total: u8,
}

impl PassGraph {
    /// Creates a new `PassGraph` with the specified total number of passes.
    pub const fn new(total: u8) -> Self {
        PassGraph {
            done_mask: 0,
            total,
        }
    }

    /// Marks the pass at the given index as done.
    pub fn mark_done(&mut self, idx: u8) {
        if idx < self.total {
            self.done_mask |= 1 << idx;
        }
    }

    /// Checks if all passes have been marked as done.
    pub fn all_done(&self) -> bool {
        self.done_mask == (1 << self.total) - 1
    }

    /// Returns the total number of passes.
    pub fn total_passes(&self) -> u8 {
        self.total
    }

    /// Returns the number of passes that have been marked as done.
    pub fn done_passes(&self) -> u8 {
        self.done_mask.count_ones() as u8
    }
}
