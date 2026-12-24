use core::convert::TryFrom;

/// Represents the power states of a PCIe device.
#[derive(Debug, PartialEq, Eq)]
enum PciePowerState {
    D0,
    D1,
    D2,
    D3hot,
    D3cold,
}

impl TryFrom<u8> for PciePowerState {
    type Error = &'static str;

    /// Converts a u8 value to a PciePowerState.
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(PciePowerState::D0),
            1 => Ok(PciePowerState::D1),
            2 => Ok(PciePowerState::D2),
            3 => Ok(PciePowerState::D3hot),
            4 => Ok(PciePowerState::D3cold),
            _ => Err("Invalid PCIe power state"),
        }
    }
}

/// Validates if a transition from the current state to the target state is allowed.
fn validate_transition(current_state: PciePowerState, target_state: PciePowerState) -> bool {
    match (current_state, target_state) {
        (PciePowerState::D0, _) | (_, PciePowerState::D0) => true,
        _ => false,
    }
}

/// Converts a PciePowerState to a u8 value.
fn power_state_to_u8(state: PciePowerState) -> u8 {
    match state {
        PciePowerState::D0 => 0,
        PciePowerState::D1 => 1,
        PciePowerState::D2 => 2,
        PciePowerState::D3hot => 3,
        PciePowerState::D3cold => 4,
    }
}

/// Checks if a power state is valid.
fn is_valid_power_state(state: PciePowerState) -> bool {
    matches!(state, PciePowerState::D0 | PciePowerState::D1 | PciePowerState::D2 | PciePowerState::D3hot | PciePowerState::D3cold)
}

fn main() {
    let current_state = PciePowerState::D0;
    let target_state = PciePowerState::D3hot;

    if validate_transition(current_state, target_state) {
        // No println in no_std
    } else {
        // No println in no_std
    }
}
