use core::time::Duration;

struct TokenRateGuard {
    max_per_min: u32,
    used: u32,
    last_reset: Duration,
}

impl TokenRateGuard {
    /// Creates a new `TokenRateGuard` with the specified maximum number of tokens allowed per minute.
    pub fn new(max_per_min: u32) -> Self {
        TokenRateGuard {
            max_per_min,
            used: 0,
            last_reset: Duration::from_secs(0),
        }
    }

    /// Checks if a token can be used and increments the usage count if allowed.
    pub fn allow(&mut self) -> bool {
        let now = Duration::from_secs_f64(unsafe { core::arch::x86_64::_rdtsc() as f64 / 1_000_000_000.0 });
        if now - self.last_reset > Duration::from_secs(60) {
            self.used = 0;
            self.last_reset = now;
        }
        if self.used < self.max_per_min {
            self.used += 1;
            true
        } else {
            false
        }
    }

    /// Resets the usage count and last reset time.
    pub fn reset(&mut self) {
        self.used = 0;
        self.last_reset = Duration::from_secs(0);
    }

    /// Returns the current usage count.
    pub fn used_count(&self) -> u32 {
        self.used
    }
}
