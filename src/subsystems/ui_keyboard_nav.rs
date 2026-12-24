/// Returns the next focus index in a circular manner.
///
/// # Arguments
///
/// * `cur` - The current focus index.
/// * `count` - The total number of focusable elements.
///
/// # Returns
///
/// * The next focus index.
pub fn next_focus(cur: usize, count: usize) -> usize {
    (cur + 1) % count
}

/// Returns the previous focus index in a circular manner.
///
/// # Arguments
///
/// * `cur` - The current focus index.
/// * `count` - The total number of focusable elements.
///
/// # Returns
///
/// * The previous focus index.
pub fn prev_focus(cur: usize, count: usize) -> usize {
    if cur == 0 {
        count - 1
    } else {
        cur - 1
    }
}

/// Helper method to safely get the next focus index.
///
/// # Arguments
///
/// * `cur` - The current focus index.
/// * `count` - The total number of focusable elements.
///
/// # Returns
///
/// * The next focus index, or `None` if `count` is 0.
pub fn safe_next_focus(cur: usize, count: usize) -> Option<usize> {
    if count == 0 {
        None
    } else {
        Some((cur + 1) % count)
    }
}

/// Helper method to safely get the previous focus index.
///
/// # Arguments
///
/// * `cur` - The current focus index.
/// * `count` - The total number of focusable elements.
///
/// # Returns
///
/// * The previous focus index, or `None` if `count` is 0.
pub fn safe_prev_focus(cur: usize, count: usize) -> Option<usize> {
    if count == 0 {
        None
    } else if cur == 0 {
        Some(count - 1)
    } else {
        Some(cur - 1)
    }
}
