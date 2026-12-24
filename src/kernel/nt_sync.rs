use core::sync::atomic::{AtomicBool, Ordering};

pub struct EventObject {
    signaled: AtomicBool,
    manual_reset: bool,
}

impl EventObject {
    pub const fn new(manual_reset: bool, initial: bool) -> Self {
        EventObject {
            signaled: AtomicBool::new(initial),
            manual_reset,
        }
    }

    pub fn set_event(&self) {
        self.signaled.store(true, Ordering::SeqCst);
    }

    pub fn reset_event(&self) {
        if !self.manual_reset {
            self.signaled.store(false, Ordering::SeqCst);
        }
    }

    pub fn is_signaled(&self) -> bool {
        self.signaled.load(Ordering::SeqCst)
    }

    pub fn try_wait(&self) -> bool {
        if self.signaled.compare_exchange(true, false, Ordering::SeqCst, Ordering::Relaxed).is_ok() {
            if !self.manual_reset {
                self.signaled.store(false, Ordering::SeqCst);
            }
            true
        } else {
            false
        }
    }
}
