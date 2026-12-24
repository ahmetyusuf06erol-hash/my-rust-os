use core::sync::atomic::{AtomicU64, AtomicU32, Ordering};

pub struct EpochTracker {
    epoch: AtomicU64,
    readers: AtomicU32,
}

impl EpochTracker {
    /// Creates a new `EpochTracker` with an initial epoch of 0 and 0 readers.
    pub const fn new() -> Self {
        EpochTracker {
            epoch: AtomicU64::new(0),
            readers: AtomicU32::new(0),
        }
    }

    /// Acquires a read lock by incrementing the reader count.
    pub fn read_lock(&self) {
        self.readers.fetch_add(1, Ordering::Acquire);
    }

    /// Releases a read lock by decrementing the reader count.
    pub fn read_unlock(&self) {
        self.readers.fetch_sub(1, Ordering::Release);
    }

    /// Checks if it is safe to reclaim resources by verifying if there are no active readers.
    pub fn can_reclaim(&self) -> bool {
        self.readers.load(Ordering::Acquire) == 0
    }

    /// Updates the epoch, indicating a potential point for resource reclamation.
    pub fn update_epoch(&self) {
        self.epoch.fetch_add(1, Ordering::SeqCst);
    }
}
