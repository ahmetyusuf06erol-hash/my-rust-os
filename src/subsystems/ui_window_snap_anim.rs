/// Represents a rectangle with x, y coordinates and width and height.
pub struct WindowRect {
    /// X coordinate of the rectangle.
    pub x: u32,
    /// Y coordinate of the rectangle.
    pub y: u32,
    /// Width of the rectangle.
    pub w: u32,
    /// Height of the rectangle.
    pub h: u32,
}

/// Linearly interpolates between two `WindowRect` values.
///
/// # Arguments
///
/// * `a` - The starting rectangle.
/// * `b` - The ending rectangle.
/// * `step` - The current step in the interpolation process.
/// * `total` - The total number of steps in the interpolation process.
///
/// # Returns
///
/// A new `WindowRect` that is a linear interpolation between `a` and `b`.
pub fn lerp_rect(a: WindowRect, b: WindowRect, step: u32, total: u32) -> WindowRect {
    WindowRect {
        x: lerp(a.x, b.x, step, total),
        y: lerp(a.y, b.y, step, total),
        w: lerp(a.w, b.w, step, total),
        h: lerp(a.h, b.h, step, total),
    }
}

/// Linearly interpolates between two values.
///
/// # Arguments
///
/// * `a` - The starting value.
/// * `b` - The ending value.
/// * `step` - The current step in the interpolation process.
/// * `total` - The total number of steps in the interpolation process.
///
/// # Returns
///
/// A new value that is a linear interpolation between `a` and `b`.
fn lerp(a: u32, b: u32, step: u32, total: u32) -> u32 {
    (a as f32 * (total - step) as f32 + b as f32 * step as f32) as u32
}

/// Helper method to calculate the center of a `WindowRect`.
///
/// # Arguments
///
/// * `rect` - The rectangle to calculate the center of.
///
/// # Returns
///
/// A tuple containing the x and y coordinates of the center of the rectangle.
pub fn rect_center(rect: &WindowRect) -> (u32, u32) {
    (rect.x + rect.w / 2, rect.y + rect.h / 2)
}

/// Helper method to calculate the area of a `WindowRect`.
///
/// # Arguments
///
/// * `rect` - The rectangle to calculate the area of.
///
/// # Returns
///
/// The area of the rectangle.
pub fn rect_area(rect: &WindowRect) -> u32 {
    rect.w * rect.h
}
