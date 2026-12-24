/// Determines if the mouse position is within the resize grip area of a window.
///
/// # Arguments
///
/// * `wx` - The x-coordinate of the window.
/// * `wy` - The y-coordinate of the window.
/// * `ww` - The width of the window.
/// * `wh` - The height of the window.
/// * `mx` - The x-coordinate of the mouse.
/// * `my` - The y-coordinate of the mouse.
///
/// # Returns
///
/// * `true` if the mouse is within the resize grip area, `false` otherwise.
pub const fn hit_br_grip(wx: i32, wy: i32, ww: i32, wh: i32, mx: i32, my: i32) -> bool {
    mx >= wx + ww - 14 && my >= wy + wh - 14
}

/// Calculates the new width of the window based on the mouse movement.
///
/// # Arguments
///
/// * `ww` - The current width of the window.
/// * `mx` - The x-coordinate of the mouse.
/// * `last_mx` - The x-coordinate of the mouse in the previous frame.
///
/// # Returns
///
/// * The new width of the window.
pub const fn calculate_new_width(ww: i32, mx: i32, last_mx: i32) -> i32 {
    if mx > last_mx {
        ww + (mx - last_mx)
    } else {
        ww - (last_mx - mx)
    }
}

/// Calculates the new height of the window based on the mouse movement.
///
/// # Arguments
///
/// * `wh` - The current height of the window.
/// * `my` - The y-coordinate of the mouse.
/// * `last_my` - The y-coordinate of the mouse in the previous frame.
///
/// # Returns
///
/// * The new height of the window.
pub const fn calculate_new_height(wh: i32, my: i32, last_my: i32) -> i32 {
    if my > last_my {
        wh + (my - last_my)
    } else {
        wh - (last_my - my)
    }
}
