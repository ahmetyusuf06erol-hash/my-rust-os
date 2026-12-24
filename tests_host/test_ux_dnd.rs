#[allow(warnings)]
#[path = "../src/subsystems/ux_dnd.rs"]
mod target;

use target::PayloadState;

#[test]
fn test_payload_state_active() {
    let state = PayloadState::Active;
    assert!(state.is_active());
}

#[test]
fn test_payload_state_begin() {
    let state = PayloadState::Begin;
    assert!(state.is_begin());
}
