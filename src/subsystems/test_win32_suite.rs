/// Checks if the provided handle is valid.
///
/// A valid handle is any non-zero value except for 1, 2, 4, 5, 6, 7, 8, 9, and 10.
pub fn is_valid_handle(h: u64) -> bool {
    h != 0 && h != 1 && h != 2 && h != 4 && h != 5 && h != 6 && h != 7 && h != 8 && h != 9 && h != 10
}

/// Converts a handle to a string representation.
///
/// # Safety
///
/// This function assumes that the handle is valid and does not perform any bounds checks.
pub unsafe fn handle_to_string(h: u64) -> &'static str {
    match h {
        1 => "STDIN",
        2 => "STDOUT",
        3 => "STDERR",
        _ => "UNKNOWN",
    }
}

/// Converts a string representation to a handle.
///
/// # Safety
///
/// This function assumes that the string is valid and does not perform any bounds checks.
pub unsafe fn string_to_handle(s: &str) -> u64 {
    match s {
        "STDIN" => 1,
        "STDOUT" => 2,
        "STDERR" => 3,
        _ => 0,
    }
}
