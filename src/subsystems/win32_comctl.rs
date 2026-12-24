use core::ffi::c_void;
use core::mem::transmute;

extern "system" {
    fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
}

const PBM_SETPROGRESSPOS: u32 = 0x0400;
const PBM_SETPROGRESSSTATE: u32 = 0x0401;
const PBS_MARQUEE: u32 = 0x0002;
const TCM_SETCURSEL: u32 = 0x1300;

/// Sets the progress position of a progress bar control.
///
/// # Safety
///
/// The `hwnd` must be a valid handle to a progress bar control.
///
/// # Arguments
///
/// * `hwnd` - A handle to the progress bar control.
/// * `pct` - The percentage to set, which should be between 0 and 100.
pub unsafe fn progress_pct(hwnd: isize, pct: u32) {
    SendMessageW(hwnd, PBM_SETPROGRESSPOS, pct as usize, 0);
}

/// Selects a tab in a tab control.
///
/// # Safety
///
/// The `hwnd` must be a valid handle to a tab control.
///
/// # Arguments
///
/// * `hwnd` - A handle to the tab control.
/// * `index` - The zero-based index of the tab to select.
pub unsafe fn tab_select(hwnd: isize, index: u32) {
    SendMessageW(hwnd, TCM_SETCURSEL, index as usize, 0);
}

/// Helper method to safely set the progress position of a progress bar control.
///
/// # Arguments
///
/// * `hwnd` - A handle to the progress bar control.
/// * `pct` - The percentage to set, which should be between 0 and 100.
///
/// # Returns
///
/// * `Result<(), &'static str>` - Ok if successful, Err with a message if `pct` is out of bounds.
pub fn safe_progress_pct(hwnd: isize, pct: u32) -> Result<(), &'static str> {
    if pct > 100 {
        return Err("Progress percentage must be between 0 and 100");
    }
    unsafe {
        progress_pct(hwnd, pct);
    }
    Ok(())
}

/// Helper method to safely select a tab in a tab control.
///
/// # Arguments
///
/// * `hwnd` - A handle to the tab control.
/// * `index` - The zero-based index of the tab to select.
///
/// # Returns
///
/// * `Result<(), &'static str>` - Ok if successful, Err with a message if `index` is out of bounds.
pub fn safe_tab_select(hwnd: isize, index: u32) -> Result<(), &'static str> {
    if index as usize > 0 {
        return Err("Tab index must be zero-based");
    }
    unsafe {
        tab_select(hwnd, index);
    }
    Ok(())
}
