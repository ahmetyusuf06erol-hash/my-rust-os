/// Computes the squared L2 distance between two 8-dimensional vectors of i16.
///
/// # Arguments
///
/// * `a` - A reference to an 8-element array of i16.
/// * `b` - A reference to an 8-element array of i16.
///
/// # Returns
///
/// * The squared L2 distance as a u64.
///
/// # Safety
///
/// This function assumes that both `a` and `b` have exactly 8 elements.
pub fn l2_sq_i16(a: &[i16; 8], b: &[i16; 8]) -> u64 {
    a.iter().zip(b.iter()).map(|(&ai, &bi)| (ai as i32 - bi as i32).saturating_mul(ai as i32 - bi as i32) as u64).sum()
}

/// Computes the squared L2 distance between two slices of i16.
///
/// # Arguments
///
/// * `a` - A reference to a slice of i16.
/// * `b` - A reference to a slice of i16.
///
/// # Returns
///
/// * The squared L2 distance as a u64, or None if the slices have different lengths.
///
/// # Safety
///
/// This function assumes that both slices have the same length.
pub fn l2_sq_i16_slice(a: &[i16], b: &[i16]) -> Option<u64> {
    if a.len() != b.len() {
        return None;
    }
    Some(a.iter().zip(b.iter()).map(|(&ai, &bi)| (ai as i32 - bi as i32).saturating_mul(ai as i32 - bi as i32) as u64).sum())
}

/// Computes the squared L2 distance between two arrays of i16.
///
/// # Arguments
///
/// * `a` - A reference to an array of i16.
/// * `b` - A reference to an array of i16.
///
/// # Returns
///
/// * The squared L2 distance as a u64.
///
/// # Safety
///
/// This function assumes that both arrays have the same length.
pub fn l2_sq_i16_array<const N: usize>(a: &[i16; N], b: &[i16; N]) -> u64 {
    a.iter().zip(b.iter()).map(|(&ai, &bi)| (ai as i32 - bi as i32).saturating_mul(ai as i32 - bi as i32) as u64).sum()
}
