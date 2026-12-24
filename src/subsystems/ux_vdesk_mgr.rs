// desktop.rs
#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU8, Ordering};

static WINDOW_WS: AtomicU8 = AtomicU8::new(0);

/// Switches to the specified workspace.
///
/// # Arguments
///
/// * `new_ws` - The new workspace to switch to.
pub fn switch_workspace(new_ws: u8) {
    WINDOW_WS.store(new_ws, Ordering::SeqCst);
}

/// Moves a window to a new workspace.
///
/// # Arguments
///
/// * `window_id` - The ID of the window to move.
/// * `new_ws` - The new workspace to move the window to.
pub fn move_window_to_ws(window_id: u8, new_ws: u8) {
    if window_id < 6 {
        let mut current_ws = WINDOW_WS.load(Ordering::SeqCst);
        if current_ws != new_ws {
            WINDOW_WS.store(new_ws, Ordering::SeqCst);
        }
    }
}

/// Gets the currently active workspace.
///
/// # Returns
///
/// * The currently active workspace.
pub fn get_active_workspace() -> u8 {
    WINDOW_WS.load(Ordering::SeqCst)
}

/// Helper method to check if a workspace is valid.
///
/// # Arguments
///
/// * `ws` - The workspace to check.
///
/// # Returns
///
/// * `true` if the workspace is valid, `false` otherwise.
pub fn is_workspace_valid(ws: u8) -> bool {
    ws < 6
}

/// Helper method to switch to the next workspace.
///
/// # Arguments
///
/// * `current_ws` - The current workspace.
///
/// # Returns
///
/// * The next workspace.
pub fn switch_to_next_workspace(current_ws: u8) -> u8 {
    if current_ws < 5 {
        current_ws + 1
    } else {
        0
    }
}
