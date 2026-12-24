use core::sync::atomic::{AtomicU64, Ordering};

static NEXT_DEADLINE: AtomicU64 = AtomicU64::new(0);

/// Returns the next scheduled deadline in microseconds.
pub fn next_deadline_us() -> u64 {
    NEXT_DEADLINE.load(Ordering::Relaxed)
}

/// Arms the timer with a new deadline in microseconds.
pub fn arm(deadline_us: u64) {
    NEXT_DEADLINE.store(deadline_us, Ordering::Relaxed);
}

/// Checks if the scheduled deadline has been reached.
pub fn is_due() -> bool {
    let now = get_current_time_us();
    next_deadline_us() <= now
}

/// Clears the scheduled deadline.
pub fn clear() {
    NEXT_DEADLINE.store(0, Ordering::Relaxed);
}

/// Placeholder for actual time retrieval.
/// Replace with actual time source.
fn get_current_time_us() -> u64 {
    0
}

/// Helper method to calculate the time remaining until the next deadline.
pub fn time_remaining_us() -> u64 {
    let now = get_current_time_us();
    if is_due() {
        0
    } else {
        next_deadline_us().saturating_sub(now)
    }
}

/// Helper method to check if the deadline is within a given time window.
pub fn is_due_within_window(window_us: u64) -> bool {
    let now = get_current_time_us();
    next_deadline_us() <= now + window_us
}
