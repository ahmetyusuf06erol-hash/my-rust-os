use core::cmp::Ordering;

/// Compares two version numbers represented as slices of u32.
///
/// # Arguments
///
/// * `a` - A slice of u32 representing the first version number.
/// * `b` - A slice of u32 representing the second version number.
///
/// # Returns
///
/// * `Ordering::Less` if `a` is less than `b`.
/// * `Ordering::Equal` if `a` is equal to `b`.
/// * `Ordering::Greater` if `a` is greater than `b`.
///
/// # Examples
///
/// ```
/// assert_eq!(cmp_ver(&[1, 2, 3], &[1, 2, 4]), Ordering::Less);
/// assert_eq!(cmp_ver(&[1, 2, 3], &[1, 2, 3]), Ordering::Equal);
/// assert_eq!(cmp_ver(&[1, 2, 3], &[1, 2]), Ordering::Greater);
/// ```
fn cmp_ver(a: &[u32], b: &[u32]) -> Ordering {
    let mut i = 0;
    while i < a.len() && i < b.len() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => i += 1,
            other => return other,
        }
    }
    a.len().cmp(&b.len())
}

/// Checks if a version number is less than another.
///
/// # Arguments
///
/// * `a` - A slice of u32 representing the first version number.
/// * `b` - A slice of u32 representing the second version number.
///
/// # Returns
///
/// * `true` if `a` is less than `b`.
/// * `false` otherwise.
///
/// # Examples
///
/// ```
/// assert!(is_less_ver(&[1, 2, 3], &[1, 2, 4]));
/// assert!(!is_less_ver(&[1, 2, 3], &[1, 2, 3]));
/// assert!(!is_less_ver(&[1, 2, 3], &[1, 2]));
/// ```
fn is_less_ver(a: &[u32], b: &[u32]) -> bool {
    cmp_ver(a, b) == Ordering::Less
}

/// Checks if a version number is greater than another.
///
/// # Arguments
///
/// * `a` - A slice of u32 representing the first version number.
/// * `b` - A slice of u32 representing the second version number.
///
/// # Returns
///
/// * `true` if `a` is greater than `b`.
/// * `false` otherwise.
///
/// # Examples
///
/// ```
/// assert!(is_greater_ver(&[1, 2, 4], &[1, 2, 3]));
/// assert!(!is_greater_ver(&[1, 2, 3], &[1, 2, 3]));
/// assert!(!is_greater_ver(&[1, 2], &[1, 2, 3]));
/// ```
fn is_greater_ver(a: &[u32], b: &[u32]) -> bool {
    cmp_ver(a, b) == Ordering::Greater
}
