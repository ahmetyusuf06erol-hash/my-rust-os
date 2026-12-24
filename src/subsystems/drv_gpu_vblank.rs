use core::sync::atomic::{AtomicUsize, Ordering};

static VBLANK_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Increments the vblank count atomically.
pub fn on_vblank() {
    VBLANK_COUNT.fetch_add(1, Ordering::Relaxed);
}

/// Calculates the elapsed time in milliseconds based on the vblank count at 60Hz.
pub fn elapsed_ms_60hz() -> usize {
    VBLANK_COUNT.load(Ordering::Relaxed) * 16
}

/// Resets the vblank count to zero.
pub fn reset_vblank_count() {
    VBLANK_COUNT.store(0, Ordering::Relaxed);
}

/// Returns the current vblank count.
pub fn get_vblank_count() -> usize {
    VBLANK_COUNT.load(Ordering::Relaxed)
}
