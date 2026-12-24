use core::cmp;

/// Calculates the rectangle for a tab at a given index.
///
/// # Arguments
///
/// * `idx` - The index of the tab.
/// * `bar_x` - The x-coordinate of the tab bar.
/// * `bar_y` - The y-coordinate of the tab bar.
/// * `tab_w` - The width of each tab.
///
/// # Returns
///
/// A tuple representing the (x, y, width, height) of the tab.
fn tab_rect(idx: usize, bar_x: usize, bar_y: usize, tab_w: usize) -> (usize, usize, usize, usize) {
    let x = bar_x + idx * tab_w;
    (x, bar_y, tab_w, 20)
}

/// Determines if a given point is within any of the tabs.
///
/// # Arguments
///
/// * `x` - The x-coordinate of the point.
/// * `y` - The y-coordinate of the point.
/// * `bar_x` - The x-coordinate of the tab bar.
/// * `bar_y` - The y-coordinate of the tab bar.
/// * `tab_w` - The width of each tab.
/// * `tab_count` - The total number of tabs.
///
/// # Returns
///
/// The index of the tab if the point is within it, otherwise `None`.
fn hit_tab(x: usize, y: usize, bar_x: usize, bar_y: usize, tab_w: usize, tab_count: usize) -> Option<usize> {
    for idx in 0..tab_count {
        let (tx, ty, tw, th) = tab_rect(idx, bar_x, bar_y, tab_w);
        if x >= tx && x < tx + tw && y >= ty && y < ty + th {
            return Some(idx);
        }
    }
    None
}

/// Helper method to get the width of a tab.
///
/// # Arguments
///
/// * `tab_count` - The total number of tabs.
/// * `bar_width` - The total width of the tab bar.
///
/// # Returns
///
/// The width of each tab.
fn tab_width(tab_count: usize, bar_width: usize) -> usize {
    if tab_count == 0 {
        0
    } else {
        bar_width / tab_count
    }
}

/// Helper method to get the x-coordinate of a tab.
///
/// # Arguments
///
/// * `idx` - The index of the tab.
/// * `bar_x` - The x-coordinate of the tab bar.
/// * `tab_w` - The width of each tab.
///
/// # Returns
///
/// The x-coordinate of the tab.
fn tab_x(idx: usize, bar_x: usize, tab_w: usize) -> usize {
    bar_x + idx * tab_w
}
