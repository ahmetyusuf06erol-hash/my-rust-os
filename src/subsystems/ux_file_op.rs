pub struct ProgressTracker {
    total_bytes: u64,
    done_bytes: u64,
}

impl ProgressTracker {
    /// Creates a new `ProgressTracker` with the specified total bytes.
    pub fn new(total_bytes: u64) -> Self {
        ProgressTracker {
            total_bytes,
            done_bytes: 0,
        }
    }

    /// Updates the progress by adding the specified number of bytes.
    pub fn update(&mut self, bytes: u64) {
        self.done_bytes += bytes;
    }

    /// Returns the percentage of completion as a `u32`.
    pub fn pct_complete(&self) -> u32 {
        if self.total_bytes == 0 {
            0
        } else {
            (self.done_bytes * 100 / self.total_bytes).try_into().unwrap_or(100)
        }
    }

    /// Checks if the progress has reached or exceeded the total bytes.
    pub fn is_finished(&self) -> bool {
        self.done_bytes >= self.total_bytes
    }
}
