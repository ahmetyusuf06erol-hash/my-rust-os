use core::sync::atomic::{AtomicU32, Ordering};

/// Represents a futex key with an address and a waiters counter.
pub struct FutexKey {
    addr: u64,
    waiters: AtomicU32,
}

impl FutexKey {
    /// Creates a new futex key with the given address.
    pub const fn new(addr: u64) -> Self {
        FutexKey {
            addr,
            waiters: AtomicU32::new(0),
        }
    }

    /// Atomically increments the waiters counter and returns the old value.
    pub fn wait_add(&self) -> u32 {
        self.waiters.fetch_add(1, Ordering::SeqCst)
    }

    /// Atomically decrements the waiters counter and returns the old value.
    pub fn wake_one(&self) -> u32 {
        self.waiters.fetch_sub(1, Ordering::SeqCst)
    }

    /// Atomically sets the waiters counter to 0 and returns the old value.
    pub fn wake_all(&self) -> u32 {
        self.waiters.swap(0, Ordering::SeqCst)
    }
}

/// Represents a futex table with a fixed number of keys.
pub struct FutexTable {
    keys: [FutexKey; 8],
}

impl FutexTable {
    /// Creates a new futex table with all keys initialized to 0.
    pub const fn new() -> Self {
        FutexTable {
            keys: [const { FutexKey::new(0) }; 8],
        }
    }

    /// Returns a reference to the futex key for the given address.
    pub fn get_key(&self, addr: u64) -> &FutexKey {
        &self.keys[(addr % 8) as usize]
    }
}

fn main() {
    let table = FutexTable::new();
    let key = table.get_key(0x1234567890ABCDEF);
    key.wait_add();
    key.wake_one();
    key.wake_all();
}
