use core::cmp;

/// Zooms the given coordinates by a factor of 10.
///
/// # Arguments
///
/// * `x` - The x-coordinate to zoom.
/// * `y` - The y-coordinate to zoom.
/// * `zoom_level` - The zoom level to apply.
///
/// # Returns
///
/// A tuple containing the zoomed x and y coordinates.
pub fn zoom_x10(x: u32, y: u32, zoom_level: u32) -> (u32, u32) {
    (x * zoom_level, y * zoom_level)
}

/// Calculates the source rectangle for a cursor at the given coordinates with the specified zoom level.
///
/// # Arguments
///
/// * `cursor_x` - The x-coordinate of the cursor.
/// * `cursor_y` - The y-coordinate of the cursor.
/// * `zoom_level` - The zoom level to apply.
/// * `screen_width` - The width of the screen.
/// * `screen_height` - The height of the screen.
///
/// # Returns
///
/// A tuple containing the x, y, width, and height of the source rectangle.
pub fn src_rect_for_cursor(cursor_x: u32, cursor_y: u32, zoom_level: u32, screen_width: u32, screen_height: u32) -> (u32, u32, u32, u32) {
    let (zoom_x, zoom_y) = zoom_x10(cursor_x, cursor_y, zoom_level);
    let (x, y) = (zoom_x / 10, zoom_y / 10);
    let width = cmp::min(screen_width, zoom_x / 10);
    let height = cmp::min(screen_height, zoom_y / 10);
    (x, y, width, height)
}

/// Helper method to calculate the zoomed x-coordinate.
///
/// # Arguments
///
/// * `x` - The x-coordinate to zoom.
/// * `zoom_level` - The zoom level to apply.
///
/// # Returns
///
/// The zoomed x-coordinate.
pub fn zoomed_x(x: u32, zoom_level: u32) -> u32 {
    x * zoom_level
}

/// Helper method to calculate the zoomed y-coordinate.
///
/// # Arguments
///
/// * `y` - The y-coordinate to zoom.
/// * `zoom_level` - The zoom level to apply.
///
/// # Returns
///
/// The zoomed y-coordinate.
pub fn zoomed_y(y: u32, zoom_level: u32) -> u32 {
    y * zoom_level
}
