const RAM_PATTERN: u32 = 0xAA55AA55;

/// Verifies that all elements in the provided mutable slice match the RAM_PATTERN.
///
/// # Safety
///
/// This function assumes that the slice is properly aligned and that the memory it points to is valid.
///
/// # Arguments
///
/// * `data` - A mutable slice of u32 to be verified.
///
/// # Returns
///
/// * `bool` - `true` if all elements match the RAM_PATTERN, `false` otherwise.
pub fn verify_ram_pattern(data: &mut [u32]) -> bool {
    data.iter_mut().all(|x| *x == RAM_PATTERN)
}

/// Fills the provided mutable slice with the RAM_PATTERN.
///
/// # Safety
///
/// This function assumes that the slice is properly aligned and that the memory it points to is valid.
///
/// # Arguments
///
/// * `data` - A mutable slice of u32 to be filled.
pub fn fill_ram_pattern(data: &mut [u32]) {
    data.iter_mut().for_each(|x| *x = RAM_PATTERN);
}

/// Clears the provided mutable slice by setting all elements to 0.
///
/// # Safety
///
/// This function assumes that the slice is properly aligned and that the memory it points to is valid.
///
/// # Arguments
///
/// * `data` - A mutable slice of u32 to be cleared.
pub fn clear_slice(data: &mut [u32]) {
    data.iter_mut().for_each(|x| *x = 0);
}
