/// Calculates the number of bytes required to store `elems` in a Q4 format.
/// Rounds up to the nearest multiple of 4.
pub fn q4_block_bytes(elems: usize) -> usize {
    (elems + 3) / 4 * 4
}

/// Calculates the number of bytes required to store `elems` in a Q8 format.
/// Rounds up to the nearest multiple of 8.
pub fn q8_block_bytes(elems: usize) -> usize {
    (elems + 7) / 8 * 8
}

/// Calculates the compression ratio of Q4 to Q8 formats for `elems`.
/// Returns the ratio multiplied by 10 for easier interpretation.
pub fn compression_ratio_x10(elems: usize) -> usize {
    let q4 = q4_block_bytes(elems);
    let q8 = q8_block_bytes(elems);
    (q4 * 10) / q8
}

/// Converts a Q4 value to a Q8 value.
/// Assumes `q4_val` is within the valid range for Q4.
pub fn q4_to_q8(q4_val: u8) -> u8 {
    q4_val * 2
}

/// Converts a Q8 value to a Q4 value.
/// Assumes `q8_val` is within the valid range for Q8.
pub fn q8_to_q4(q8_val: u8) -> u8 {
    q8_val / 2
}
