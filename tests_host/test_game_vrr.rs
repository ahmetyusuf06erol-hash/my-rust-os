#[allow(warnings)]
#[path = "../src/subsystems/game_vrr.rs"]
mod target;

#[test]
fn test_clamp_hz() {
    assert!(target::clamp_hz(29) == 30);
    assert!(target::clamp_hz(30) == 30);
    assert!(target::clamp_hz(75) == 75);
    assert!(target::clamp_hz(144) == 144);
    assert!(target::clamp_hz(145) == 144);
}

#[test]
fn test_in_vrr_range() {
    assert!(target::in_vrr_range(29) == false);
    assert!(target::in_vrr_range(30) == true);
    assert!(target::in_vrr_range(75) == true);
    assert!(target::in_vrr_range(144) == true);
    assert!(target::in_vrr_range(145) == false);
}

#[test]
fn test_validate_refresh_rate() {
    assert!(target::validate_refresh_rate(30, 144, 29) == 30);
    assert!(target::validate_refresh_rate(30, 144, 30) == 30);
    assert!(target::validate_refresh_rate(30, 144, 75) == 75);
    assert!(target::validate_refresh_rate(30, 144, 144) == 144);
    assert!(target::validate_refresh_rate(30, 144, 145) == 144);
}
