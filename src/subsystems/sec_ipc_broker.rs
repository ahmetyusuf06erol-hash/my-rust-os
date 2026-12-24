use core::sync::atomic::{AtomicUsize, Ordering};

static CAP_MASK: AtomicUsize = AtomicUsize::new(0);

/// Allows IPC between two processes if the capability mask is set.
///
/// # Arguments
///
/// * `src_pid` - The source process ID.
/// * `dst_pid` - The destination process ID.
/// * `cap_mask` - The capability mask to set.
///
/// # Returns
///
/// * `true` if the capability mask was set successfully.
/// * `false` if the capability mask was already set.
pub fn allow_ipc(src_pid: usize, dst_pid: usize, cap_mask: usize) -> bool {
    let current_mask = CAP_MASK.load(Ordering::Relaxed);
    if (current_mask & cap_mask) != 0 {
        CAP_MASK.store(current_mask | cap_mask, Ordering::Relaxed);
        true
    } else {
        false
    }
}

/// Checks if a capability mask is already set.
///
/// # Arguments
///
/// * `cap_mask` - The capability mask to check.
///
/// # Returns
///
/// * `true` if the capability mask is set.
/// * `false` if the capability mask is not set.
pub fn is_cap_set(cap_mask: usize) -> bool {
    CAP_MASK.load(Ordering::Relaxed) & cap_mask != 0
}

/// Sets a capability mask.
///
/// # Arguments
///
/// * `cap_mask` - The capability mask to set.
///
/// # Returns
///
/// * `true` if the capability mask was set successfully.
/// * `false` if the capability mask was already set.
pub fn set_cap(cap_mask: usize) -> bool {
    let current_mask = CAP_MASK.load(Ordering::Relaxed);
    if (current_mask & cap_mask) == 0 {
        CAP_MASK.store(current_mask | cap_mask, Ordering::Relaxed);
        true
    } else {
        false
    }
}
