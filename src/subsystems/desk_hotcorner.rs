/// Detects the hot corner of the screen based on mouse position.
///
/// # Arguments
///
/// * `mx` - The x-coordinate of the mouse.
/// * `my` - The y-coordinate of the mouse.
/// * `sw` - The width of the screen.
/// * `sh` - The height of the screen.
///
/// # Returns
///
/// * `Some(&'static str)` - The name of the hot corner if detected.
/// * `None` - If no hot corner is detected.
pub fn detect_hot_corner(mx: u32, my: u32, sw: u32, sh: u32) -> Option<&'static str> {
    if mx < sw / 4 && my < sh / 4 {
        Some("TopLeft")
    } else if mx > sw * 3 / 4 && my < sh / 4 {
        Some("TopRight")
    } else if mx < sw / 4 && my > sh * 3 / 4 {
        Some("BottomLeft")
    } else if mx > sw * 3 / 4 && my > sh * 3 / 4 {
        Some("BottomRight")
    } else {
        None
    }
}

/// Converts a hot corner name to a direction.
///
/// # Arguments
///
/// * `corner` - The name of the hot corner.
///
/// # Returns
///
/// * `Some(&'static str)` - The direction of the hot corner if valid.
/// * `None` - If the hot corner name is invalid.
pub fn hot_corner_to_direction(corner: &str) -> Option<&'static str> {
    match corner {
        "TopLeft" => Some("NorthWest"),
        "TopRight" => Some("NorthEast"),
        "BottomLeft" => Some("SouthWest"),
        "BottomRight" => Some("SouthEast"),
        _ => None,
    }
}

/// Checks if a hot corner name is valid.
///
/// # Arguments
///
/// * `corner` - The name of the hot corner.
///
/// # Returns
///
/// * `bool` - True if the hot corner name is valid, false otherwise.
pub fn is_valid_hot_corner(corner: &str) -> bool {
    matches!(corner, "TopLeft" | "TopRight" | "BottomLeft" | "BottomRight")
}
