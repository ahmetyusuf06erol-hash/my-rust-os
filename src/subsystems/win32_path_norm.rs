use core::str::FromStr;

/// Converts forward slashes to backslashes in a path.
///
/// # Arguments
///
/// * `path` - A string slice that holds the path to be normalized.
///
/// # Returns
///
/// A byte array containing the normalized path.
///
/// # Safety
///
/// The caller must ensure that the input path is valid and does not exceed 64 characters.
pub unsafe fn slash_to_backslash(path: &str) -> [u8; 64] {
    let mut normalized = [0u8; 64];
    let mut i = 0;
    for c in path.chars() {
        if c == '/' {
            normalized[i] = b'\\';
        } else {
            normalized[i] = c as u8;
        }
        i += 1;
    }
    normalized
}

/// Checks if a path contains parent traversal components.
///
/// # Arguments
///
/// * `path` - A string slice that holds the path to be checked.
///
/// # Returns
///
/// A boolean indicating whether the path contains parent traversal components.
///
/// # Safety
///
/// The caller must ensure that the input path is valid and does not exceed 64 characters.
pub unsafe fn has_parent_traversal(path: &str) -> bool {
    path.contains("..")
}

/// Normalizes a path by converting forward slashes to backslashes and checking for parent traversal components.
///
/// # Arguments
///
/// * `path` - A string slice that holds the path to be normalized.
///
/// # Returns
///
/// A byte array containing the normalized path and a boolean indicating whether the path contains parent traversal components.
///
/// # Safety
///
/// The caller must ensure that the input path is valid and does not exceed 64 characters.
pub unsafe fn normalize_path(path: &str) -> ([u8; 64], bool) {
    let mut normalized = [0u8; 64];
    let mut i = 0;
    for c in path.chars() {
        if c == '/' {
            normalized[i] = b'\\';
        } else {
            normalized[i] = c as u8;
        }
        i += 1;
    }
    (normalized, path.contains(".."))
}

/// Converts a normalized path back to a string slice.
///
/// # Arguments
///
/// * `path` - A byte array containing the normalized path.
///
/// # Returns
///
/// A string slice containing the normalized path.
///
/// # Safety
///
/// The caller must ensure that the input byte array is a valid UTF-8 string and does not exceed 64 characters.
pub unsafe fn path_to_str(path: &[u8; 64]) -> &str {
    core::str::from_utf8_unchecked(path)
}
