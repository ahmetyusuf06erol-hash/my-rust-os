#[allow(warnings)]
#[path = "../src/subsystems/ui_keyboard_nav.rs"]
mod target;

#[test]
fn test_next_focus() {
    assert!(target::next_focus(0, 3) == 1);
    assert!(target::next_focus(2, 3) == 0);
}

#[test]
fn test_prev_focus() {
    assert!(target::prev_focus(0, 3) == 2);
    assert!(target::prev_focus(1, 3) == 0);
}

#[test]
fn test_safe_next_focus() {
    assert!(target::safe_next_focus(0, 3) == Some(1));
    assert!(target::safe_next_focus(2, 3) == Some(0));
    assert!(target::safe_next_focus(0, 0).is_none());
}

#[test]
fn test_safe_prev_focus() {
    assert!(target::safe_prev_focus(0, 3) == Some(2));
    assert!(target::safe_prev_focus(1, 3) == Some(0));
    assert!(target::safe_prev_focus(0, 0).is_none());
}
