/// Converts a drive letter (A-Z) to a VFS prefix index (0-25).
///
/// # Arguments
///
/// * `drive_letter` - A byte representing a drive letter (e.g., b'A').
///
/// # Returns
///
/// * `Some(u8)` - The corresponding VFS prefix index if the input is a valid drive letter.
/// * `None` - If the input is not a valid drive letter.
pub fn drive_to_vfs_prefix(drive_letter: u8) -> Option<u8> {
    if drive_letter >= b'A' && drive_letter <= b'Z' {
        Some(drive_letter - b'A')
    } else {
        None
    }
}

/// Converts a VFS prefix index (0-25) to a drive letter (A-Z).
///
/// # Arguments
///
/// * `prefix_index` - A u8 representing a VFS prefix index (e.g., 0).
///
/// # Returns
///
/// * `Some(u8)` - The corresponding drive letter if the input is a valid prefix index.
/// * `None` - If the input is not a valid prefix index.
pub fn vfs_prefix_to_drive_letter(prefix_index: u8) -> Option<u8> {
    if prefix_index < 26 {
        Some(prefix_index + b'A')
    } else {
        None
    }
}

/// Checks if a byte is a valid drive letter (A-Z).
///
/// # Arguments
///
/// * `byte` - A byte to check.
///
/// # Returns
///
/// * `bool` - `true` if the byte is a valid drive letter, `false` otherwise.
pub fn is_valid_drive_letter(byte: u8) -> bool {
    byte >= b'A' && byte <= b'Z'
}
