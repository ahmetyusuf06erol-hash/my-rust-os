use core::cmp::{max, min};

/// Represents a viewport with x, y, width, and height.
pub struct Viewport {
    /// X coordinate of the viewport.
    pub x: f32,
    /// Y coordinate of the viewport.
    pub y: f32,
    /// Width of the viewport.
    pub w: f32,
    /// Height of the viewport.
    pub h: f32,
}

/// Clamps the scissor rectangle based on the given viewport.
///
/// # Arguments
///
/// * `viewport` - A reference to the viewport.
/// * `scissor` - A mutable slice of 4 u32 values representing the scissor rectangle.
pub fn clamp_scissor(viewport: &Viewport, scissor: &mut [u32; 4]) {
    scissor[0] = max(scissor[0], viewport.x as u32);
    scissor[1] = max(scissor[1], viewport.y as u32);
    scissor[2] = min(scissor[2], (viewport.x + viewport.w) as u32);
    scissor[3] = min(scissor[3], (viewport.y + viewport.h) as u32);
}

/// Converts a viewport to a scissor rectangle.
///
/// # Arguments
///
/// * `viewport` - A reference to the viewport.
///
/// # Returns
///
/// A tuple of 4 u32 values representing the scissor rectangle.
pub fn viewport_to_scissor(viewport: &Viewport) -> (u32, u32, u32, u32) {
    (
        viewport.x as u32,
        viewport.y as u32,
        viewport.w as u32,
        viewport.h as u32,
    )
}

/// Checks if a point is within the viewport.
///
/// # Arguments
///
/// * `viewport` - A reference to the viewport.
/// * `x` - The x coordinate of the point.
/// * `y` - The y coordinate of the point.
///
/// # Returns
///
/// `true` if the point is within the viewport, `false` otherwise.
pub fn is_point_in_viewport(viewport: &Viewport, x: f32, y: f32) -> bool {
    x >= viewport.x && x <= viewport.x + viewport.w && y >= viewport.y && y <= viewport.y + viewport.h
}
