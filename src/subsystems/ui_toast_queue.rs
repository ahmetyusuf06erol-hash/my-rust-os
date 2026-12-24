pub struct ToastQueue {
    codes: [u8; 4],
    ttls: [u16; 4],
}

impl ToastQueue {
    /// Creates a new empty ToastQueue.
    pub const fn new() -> Self {
        ToastQueue {
            codes: [0; 4],
            ttls: [0; 4],
        }
    }

    /// Adds a new toast with the given code and time-to-live (ttl).
    /// If the queue is full, the oldest toast is replaced.
    pub fn push(&mut self, code: u8, ttl: u16) {
        for i in 0..4 {
            if self.ttls[i] == 0 {
                self.codes[i] = code;
                self.ttls[i] = ttl;
                return;
            }
        }
    }

    /// Decrements the time-to-live for all toasts.
    /// If a toast's ttl reaches zero, it is removed.
    pub fn tick(&mut self) {
        for i in 0..4 {
            if self.ttls[i] > 0 {
                self.ttls[i] -= 1;
                if self.ttls[i] == 0 {
                    self.codes[i] = 0;
                }
            }
        }
    }

    /// Returns the current active toast code, if any.
    pub fn active_code(&self) -> Option<u8> {
        self.codes.iter().find(|&&code| code != 0).copied()
    }
}
