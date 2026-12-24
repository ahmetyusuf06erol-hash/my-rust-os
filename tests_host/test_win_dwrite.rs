#[allow(warnings)]
#[path = "../src/subsystems/win_dwrite.rs"]
mod target;

use target::{is_bold, weight_to_string, closest_weight, THIN, NORMAL, BOLD};

#[test]
fn test_is_bold() {
    assert!(is_bold(BOLD));
    assert!(!is_bold(NORMAL));
    assert!(!is_bold(THIN));
}

#[test]
fn test_weight_to_string() {
    assert_eq!(weight_to_string(BOLD), "Bold");
    assert_eq!(weight_to_string(NORMAL), "Normal");
    assert_eq!(weight_to_string(THIN), "Thin");
    assert_eq!(weight_to_string(500), "Unknown");
}

#[test]
fn test_closest_weight() {
    assert_eq!(closest_weight(0), THIN);
    assert_eq!(closest_weight(300), NORMAL);
    assert_eq!(closest_weight(700), BOLD);
    assert_eq!(closest_weight(1000), BOLD);
}
