use core::sync::atomic::{AtomicUsize, Ordering};

static APARTMENT_STATE: AtomicUsize = AtomicUsize::new(0);

/// Initializes the COM library with the specified apartment state.
///
/// # Arguments
///
/// * `state` - The apartment state to initialize with.
///
/// # Returns
///
/// The previous apartment state.
pub fn co_initialize_ex(state: usize) -> usize {
    APARTMENT_STATE.fetch_add(state, Ordering::SeqCst)
}

/// Uninitializes the COM library.
///
/// # Notes
///
/// This function decrements the apartment state by 1.
pub fn co_uninitialize() {
    APARTMENT_STATE.fetch_sub(1, Ordering::SeqCst);
}

/// Retrieves the current apartment state.
///
/// # Returns
///
/// The current apartment state.
pub fn co_get_apartment_state() -> usize {
    APARTMENT_STATE.load(Ordering::SeqCst)
}

/// Checks if the COM library is initialized.
///
/// # Returns
///
/// `true` if the COM library is initialized, `false` otherwise.
pub fn is_com_initialized() -> bool {
    co_get_apartment_state() > 0
}

/// Helper method to safely initialize the COM library if not already initialized.
///
/// # Arguments
///
/// * `state` - The apartment state to initialize with.
///
/// # Returns
///
/// The previous apartment state.
pub fn safe_co_initialize_ex(state: usize) -> usize {
    if !is_com_initialized() {
        co_initialize_ex(state)
    } else {
        state
    }
}

/// Helper method to safely uninitialize the COM library if initialized.
///
/// # Notes
///
/// This function does nothing if the COM library is not initialized.
pub fn safe_co_uninitialize() {
    if is_com_initialized() {
        co_uninitialize();
    }
}
