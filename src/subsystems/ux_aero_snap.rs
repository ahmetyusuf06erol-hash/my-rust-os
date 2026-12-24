use core::cmp::{max, min};

/// Snaps the left edge of a rectangle to the nearest grid line.
///
/// # Arguments
///
/// * `x` - The x-coordinate of the rectangle.
/// * `y` - The y-coordinate of the rectangle.
/// * `w` - The width of the rectangle.
/// * `h` - The height of the rectangle.
/// * `sw` - The width of the screen.
/// * `sh` - The height of the screen.
///
/// # Returns
///
/// A tuple representing the new position and size of the rectangle.
pub fn snap_left_rect(x: u32, y: u32, w: u32, h: u32, sw: u32, sh: u32) -> (u32, u32, u32, u32) {
    let snap_width = sw / 10;
    let new_x = if x < snap_width { 0 } else { (x / snap_width) * snap_width };
    (new_x, y, w, h)
}

/// Snaps the right edge of a rectangle to the nearest grid line.
///
/// # Arguments
///
/// * `x` - The x-coordinate of the rectangle.
/// * `y` - The y-coordinate of the rectangle.
/// * `w` - The width of the rectangle.
/// * `h` - The height of the rectangle.
/// * `sw` - The width of the screen.
/// * `sh` - The height of the screen.
///
/// # Returns
///
/// A tuple representing the new position and size of the rectangle.
pub fn snap_right_rect(x: u32, y: u32, w: u32, h: u32, sw: u32, sh: u32) -> (u32, u32, u32, u32) {
    let snap_width = sw / 10;
    let new_x = if x + w > sw - snap_width { sw - w } else { ((x + w) / snap_width) * snap_width };
    (new_x, y, w, h)
}

/// Snaps the rectangle to the nearest grid lines.
///
/// # Arguments
///
/// * `x` - The x-coordinate of the rectangle.
/// * `y` - The y-coordinate of the rectangle.
/// * `w` - The width of the rectangle.
/// * `h` - The height of the rectangle.
/// * `sw` - The width of the screen.
/// * `sh` - The height of the screen.
///
/// # Returns
///
/// A tuple representing the new position and size of the rectangle.
pub fn snap_max_rect(x: u32, y: u32, w: u32, h: u32, sw: u32, sh: u32) -> (u32, u32, u32, u32) {
    let snap_width = sw / 10;
    let snap_height = sh / 10;
    let new_x = if x < snap_width { 0 } else { (x / snap_width) * snap_width };
    let new_y = if y < snap_height { 0 } else { (y / snap_height) * snap_height };
    let new_w = if x + w > sw - snap_width { sw - x } else { w };
    let new_h = if y + h > sh - snap_height { sh - y } else { h };
    (new_x, new_y, new_w, new_h)
}

/// Helper method to snap a value to the nearest grid line.
///
/// # Arguments
///
/// * `value` - The value to snap.
/// * `grid_size` - The size of the grid.
///
/// # Returns
///
/// The snapped value.
fn snap_to_grid(value: u32, grid_size: u32) -> u32 {
    if value < grid_size { 0 } else { (value / grid_size) * grid_size }
}

/// Helper method to snap a value to the nearest grid line, considering the screen size.
///
/// # Arguments
///
/// * `value` - The value to snap.
/// * `grid_size` - The size of the grid.
/// * `max_value` - The maximum value for the grid.
///
/// # Returns
///
/// The snapped value.
fn snap_to_grid_with_max(value: u32, grid_size: u32, max_value: u32) -> u32 {
    if value < grid_size { 0 } else { min(((value / grid_size) * grid_size), max_value - grid_size) }
}
