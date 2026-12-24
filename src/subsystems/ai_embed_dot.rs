/// Computes the dot product of two slices of i8, returning an i32.
///
/// # Safety
///
/// Both slices must have the same length.
///
/// # Examples
///
/// ```
/// let a = [1, 2, 3];
/// let b = [4, 5, 6];
/// assert_eq!(dot_i8(&a, &b), 32);
/// ```
pub fn dot_i8(a: &[i8], b: &[i8]) -> i32 {
    assert!(a.len() == b.len(), "Slices must have the same length");
    a.iter().zip(b.iter()).map(|(&x, &y)| (x as i32) * (y as i32)).sum()
}

/// Computes the dot product of two slices of i8, returning an i32.
///
/// # Safety
///
/// Both slices must have the same length.
///
/// # Examples
///
/// ```
/// let a = [1, 2, 3];
/// let b = [4, 5, 6];
/// assert_eq!(dot_i8_safe(&a, &b), 32);
/// ```
pub fn dot_i8_safe(a: &[i8], b: &[i8]) -> Option<i32> {
    if a.len() != b.len() {
        None
    } else {
        Some(a.iter().zip(b.iter()).map(|(&x, &y)| (x as i32) * (y as i32)).sum())
    }
}

/// Computes the dot product of two slices of i8, returning an i32.
///
/// # Safety
///
/// Both slices must have the same length.
///
/// # Examples
///
/// ```
/// let a = [1, 2, 3];
/// let b = [4, 5, 6];
/// assert_eq!(dot_i8_unsafe(a, b), 32);
/// ```
pub unsafe fn dot_i8_unsafe(a: &[i8], b: &[i8]) -> i32 {
    debug_assert!(a.len() == b.len(), "Slices must have the same length");
    a.iter().zip(b.iter()).map(|(&x, &y)| (x as i32) * (y as i32)).sum()
}
