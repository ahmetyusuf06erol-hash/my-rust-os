/// Checks if the provided data is a valid Zstandard frame header.
///
/// # Arguments
///
/// * `data` - A slice of bytes to be checked.
///
/// # Returns
///
/// * `true` if the data starts with the Zstandard frame header, `false` otherwise.
fn is_zstd_frame(data: &[u8]) -> bool {
    data.len() >= 4 && data[0] == 0xFD && data[1] == 0x2F && data[2] == 0xB5 && data[3] == 0x28
}

/// Extracts the uncompressed size from a Zstandard frame header.
///
/// # Arguments
///
/// * `data` - A slice of bytes containing the Zstandard frame header.
///
/// # Returns
///
/// * `Some(u64)` containing the uncompressed size if the header is valid, `None` otherwise.
fn get_uncompressed_size(data: &[u8]) -> Option<u64> {
    if data.len() >= 12 && is_zstd_frame(data) {
        let size = u64::from_le_bytes([data[4], data[5], data[6], data[7], data[8], data[9], data[10], data[11]]);
        Some(size)
    } else {
        None
    }
}

/// Checks if the Zstandard frame header indicates a dictionary is used.
///
/// # Arguments
///
/// * `data` - A slice of bytes containing the Zstandard frame header.
///
/// # Returns
///
/// * `true` if the header indicates a dictionary is used, `false` otherwise.
fn uses_dictionary(data: &[u8]) -> bool {
    if data.len() >= 12 && is_zstd_frame(data) {
        data[11] & 0x01 != 0
    } else {
        false
    }
}
