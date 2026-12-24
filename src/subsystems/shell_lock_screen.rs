use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static FAILED_ATTEMPTS: AtomicU32 = AtomicU32::new(0);
static IS_LOCKED_OUT: AtomicBool = AtomicBool::new(false);

/// Verifies the user's PIN against the correct PIN.
/// If the PIN is correct, resets failed attempts and unlocks the system.
/// If the PIN is incorrect, increments failed attempts and locks the system if attempts reach 3.
/// Returns true if the PIN is correct, false otherwise.
pub fn verify_pin(user_pin: u32, correct_pin: u32) -> bool {
    if user_pin == correct_pin {
        FAILED_ATTEMPTS.store(0, Ordering::SeqCst);
        IS_LOCKED_OUT.store(false, Ordering::SeqCst);
        true
    } else {
        let attempts = FAILED_ATTEMPTS.fetch_add(1, Ordering::SeqCst);
        if attempts >= 3 {
            IS_LOCKED_OUT.store(true, Ordering::SeqCst);
        }
        false
    }
}

/// Checks if the system is currently locked out due to too many failed PIN attempts.
/// Returns true if the system is locked out, false otherwise.
pub fn is_locked_out() -> bool {
    IS_LOCKED_OUT.load(Ordering::SeqCst)
}

/// Resets the failed attempts counter to zero.
pub fn reset_failed_attempts() {
    FAILED_ATTEMPTS.store(0, Ordering::SeqCst);
}

/// Locks the system immediately.
pub fn lock_system() {
    IS_LOCKED_OUT.store(true, Ordering::SeqCst);
}
