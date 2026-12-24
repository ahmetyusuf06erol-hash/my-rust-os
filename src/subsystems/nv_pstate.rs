/// Represents the performance states of the CPU.
enum PState {
    /// Maximum performance state, used when load is very high.
    P0Max,
    /// Compute performance state, used for moderate load.
    P2Compute,
    /// Balanced performance state, used for low to moderate load.
    P5Balanced,
    /// Idle performance state, used when load is very low.
    P8Idle,
}

/// Selects the appropriate PState based on the current load percentage.
///
/// # Arguments
///
/// * `load_pct` - The current load percentage (0-100).
///
/// # Returns
///
/// * `PState` - The selected performance state.
fn select_pstate(load_pct: u8) -> PState {
    if load_pct >= 90 {
        PState::P0Max
    } else if load_pct >= 50 {
        PState::P2Compute
    } else if load_pct >= 10 {
        PState::P5Balanced
    } else {
        PState::P8Idle
    }
}

/// Converts a PState to its corresponding load percentage.
///
/// # Arguments
///
/// * `pstate` - The performance state.
///
/// # Returns
///
/// * `u8` - The load percentage (0-100).
fn pstate_to_load_pct(pstate: PState) -> u8 {
    match pstate {
        PState::P0Max => 100,
        PState::P2Compute => 75,
        PState::P5Balanced => 50,
        PState::P8Idle => 0,
    }
}

/// Converts a load percentage to its corresponding PState.
///
/// # Arguments
///
/// * `load_pct` - The load percentage (0-100).
///
/// # Returns
///
/// * `PState` - The selected performance state.
fn load_pct_to_pstate(load_pct: u8) -> PState {
    select_pstate(load_pct)
}
