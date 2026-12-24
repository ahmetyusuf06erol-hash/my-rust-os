#[allow(warnings)]
#[path = "../src/subsystems/shell_start_menu.rs"]
mod target;

use target::OverlayState;

#[test]
fn test_overlay_state_new() {
    let state = OverlayState::new(5);
    assert!(state.open == false);
    assert!(state.selected_idx == 0);
    assert!(state.max_items == 5);
}

#[test]
fn test_overlay_state_toggle() {
    let mut state = OverlayState::new(5);
    state.toggle();
    assert!(state.open == true);
    state.toggle();
    assert!(state.open == false);
}

#[test]
fn test_overlay_state_move_next() {
    let mut state = OverlayState::new(5);
    state.open = true;
    state.move_next();
    assert!(state.selected_idx == 1);
    state.selected_idx = 4;
    state.move_next();
    assert!(state.selected_idx == 4);
}
