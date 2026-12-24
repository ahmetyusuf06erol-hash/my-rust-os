#[allow(warnings)]
#[path = "../src/subsystems/ui_progress_ring.rs"]
mod target;

#[test]
fn test_pct_to_angle_deg() {
    assert!(target::pct_to_angle_deg(0) == 0);
    assert!(target::pct_to_angle_deg(50) == 180);
    assert!(target::pct_to_angle_deg(100) == 360);
}

#[test]
fn test_is_complete() {
    assert!(target::is_complete(100));
    assert!(!target::is_complete(50));
    assert!(!target::is_complete(0));
}

#[test]
fn test_remaining_pct() {
    assert!(target::remaining_pct(0) == 100);
    assert!(target::remaining_pct(50) == 50);
    assert!(target::remaining_pct(100) == 0);
}

#[test]
fn test_progress_fraction() {
    assert!(target::progress_fraction(0) == 0.0);
    assert!(target::progress_fraction(50) == 0.5);
    assert!(target::progress_fraction(100) == 1.0);
}
