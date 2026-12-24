#[allow(warnings)]
#[path = "../src/subsystems/desk_hotcorner.rs"]
mod target;

use target::*;

#[test]
fn test_detect_hot_corner() {
    assert!(detect_hot_corner(10, 10, 100, 100) == Some("TopLeft"));
    assert!(detect_hot_corner(90, 10, 100, 100) == Some("TopRight"));
    assert!(detect_hot_corner(10, 90, 100, 100) == Some("BottomLeft"));
    assert!(detect_hot_corner(90, 90, 100, 100) == Some("BottomRight"));
    assert!(detect_hot_corner(50, 50, 100, 100) == None);
}

#[test]
fn test_hot_corner_to_direction() {
    assert!(hot_corner_to_direction("TopLeft") == Some("NorthWest"));
    assert!(hot_corner_to_direction("TopRight") == Some("NorthEast"));
    assert!(hot_corner_to_direction("BottomLeft") == Some("SouthWest"));
    assert!(hot_corner_to_direction("BottomRight") == Some("SouthEast"));
    assert!(hot_corner_to_direction("Invalid") == None);
}

#[test]
fn test_is_valid_hot_corner() {
    assert!(is_valid_hot_corner("TopLeft"));
    assert!(is_valid_hot_corner("TopRight"));
    assert!(is_valid_hot_corner("BottomLeft"));
    assert!(is_valid_hot_corner("BottomRight"));
    assert!(!is_valid_hot_corner("Invalid"));
}
