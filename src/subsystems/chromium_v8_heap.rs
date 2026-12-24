/// Represents the budget for the JavaScript heap in AuroraOS.
pub struct JSHeapBudget {
    /// Memory allocated in the young generation in kilobytes.
    young_kb: u32,
    /// Memory allocated in the old generation in kilobytes.
    old_kb: u32,
    /// Total memory limit for the heap in kilobytes.
    limit_kb: u32,
}

impl JSHeapBudget {
    /// Creates a new `JSHeapBudget` with the specified limit.
    pub fn new(limit_kb: u32) -> Self {
        JSHeapBudget {
            young_kb: 0,
            old_kb: 0,
            limit_kb,
        }
    }

    /// Checks if garbage collection is needed based on the current allocation.
    pub fn needs_gc(&self) -> bool {
        self.young_kb + self.old_kb > self.limit_kb
    }

    /// Records the allocation of memory in the heap.
    pub fn record_alloc(&mut self, size_kb: u32, is_young: bool) {
        if is_young {
            self.young_kb += size_kb;
        } else {
            self.old_kb += size_kb;
        }
    }

    /// Resets the allocation counters.
    pub fn reset(&mut self) {
        self.young_kb = 0;
        self.old_kb = 0;
    }

    /// Calculates the remaining memory in the heap.
    pub fn remaining_memory(&self) -> u32 {
        self.limit_kb - (self.young_kb + self.old_kb)
    }
}
