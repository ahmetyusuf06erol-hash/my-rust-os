use core::time::Duration;

/// RateLimiter restricts the number of calls within a minute.
pub struct RateLimiter {
    max_calls_per_min: u32,
    calls_used: u32,
    last_reset: Duration,
}

impl RateLimiter {
    /// Creates a new RateLimiter with the specified maximum calls per minute.
    pub fn new(max_calls_per_min: u32) -> Self {
        RateLimiter {
            max_calls_per_min,
            calls_used: 0,
            last_reset: Duration::from_secs(0),
        }
    }

    /// Checks if a call is allowed based on the rate limit.
    pub fn allow_call(&mut self) -> bool {
        let now = Duration::from_secs(0); // Simulate current time
        if now - self.last_reset >= Duration::from_secs(60) {
            self.calls_used = 0;
            self.last_reset = now;
        }
        if self.calls_used < self.max_calls_per_min {
            self.calls_used += 1;
            true
        } else {
            false
        }
    }

    /// Resets the rate limit window.
    pub fn reset_window(&mut self) {
        self.calls_used = 0;
        self.last_reset = Duration::from_secs(0); // Simulate current time
    }

    /// Helper method to get the remaining calls in the current window.
    pub fn remaining_calls(&self) -> u32 {
        if self.last_reset + Duration::from_secs(60) > Duration::from_secs(0) {
            self.max_calls_per_min - self.calls_used
        } else {
            self.max_calls_per_min
        }
    }

    /// Helper method to check if the rate limit window has been reset.
    pub fn is_window_reset(&self) -> bool {
        self.last_reset + Duration::from_secs(60) <= Duration::from_secs(0)
    }
}
