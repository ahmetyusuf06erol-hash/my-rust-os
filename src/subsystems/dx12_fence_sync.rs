use core::sync::atomic::{AtomicU64, Ordering};

pub struct Fence {
    current: AtomicU64,
    target: AtomicU64,
}

impl Fence {
    /// Creates a new fence with an initial value of 0 for both current and target.
    pub const fn new() -> Self {
        Fence {
            current: AtomicU64::new(0),
            target: AtomicU64::new(0),
        }
    }

    /// Signals the fence with a new value, ensuring it is greater than the current value.
    pub fn signal(&self, value: u64) {
        assert!(value > self.current.load(Ordering::Acquire), "Signal value must be greater than current value");
        self.current.store(value, Ordering::Release);
    }

    /// Checks if the current value of the fence has reached or exceeded the specified value.
    pub fn is_reached(&self, value: u64) -> bool {
        self.current.load(Ordering::Acquire) >= value
    }

    /// Waits until the current value of the fence reaches or exceeds the specified value.
    pub fn wait(&self, value: u64) {
        while !self.is_reached(value) {
            core::hint::spin_loop();
        }
    }
}
