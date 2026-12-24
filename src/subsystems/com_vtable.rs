use core::sync::atomic::{AtomicUsize, Ordering};

/// A reference counting mechanism for managing object lifetimes.
pub struct RefCount {
    count: AtomicUsize,
}

impl RefCount {
    /// Creates a new `RefCount` with an initial count of 1.
    pub const fn new() -> Self {
        RefCount {
            count: AtomicUsize::new(1),
        }
    }

    /// Adds a reference to the count and returns the new count.
    pub fn add_ref(&self) -> usize {
        self.count.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Releases a reference and returns the new count.
    pub fn release(&self) -> usize {
        self.count.fetch_sub(1, Ordering::Release) - 1
    }

    /// Returns the current count of references.
    pub fn count(&self) -> usize {
        self.count.load(Ordering::Acquire)
    }
}

impl RefCount {
    /// Checks if the reference count is zero.
    pub fn is_zero(&self) -> bool {
        self.count.load(Ordering::Acquire) == 0
    }

    /// Checks if the reference count is one.
    pub fn is_one(&self) -> bool {
        self.count.load(Ordering::Acquire) == 1
    }
}
