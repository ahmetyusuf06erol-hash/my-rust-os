pub struct KernelSpinLock {
    locked: core::sync::atomic::AtomicBool,
}

impl KernelSpinLock {
    pub const fn new() -> Self {
        KernelSpinLock {
            locked: core::sync::atomic::AtomicBool::new(false),
        }
    }

    pub fn try_lock(&self) -> bool {
        self.locked.compare_exchange(false, true, core::sync::atomic::Ordering::Acquire, core::sync::atomic::Ordering::Relaxed).is_ok()
    }

    pub fn unlock(&self) {
        self.locked.store(false, core::sync::atomic::Ordering::Release);
    }

    pub fn is_locked(&self) -> bool {
        self.locked.load(core::sync::atomic::Ordering::Relaxed)
    }
}
