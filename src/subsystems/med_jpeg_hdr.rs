/// Checks if the provided data starts with the JPEG SOI marker.
///
/// # Arguments
///
/// * `data` - A slice of bytes to check.
///
/// # Returns
///
/// * `true` if the data starts with the JPEG SOI marker (0xFFD8).
/// * `false` otherwise.
pub fn is_jpeg_soi(data: &[u8]) -> bool {
    data.len() >= 2 && data[0] == 0xFF && data[1] == 0xD8
}

/// Extracts the JPEG segment length from the given segment header.
///
/// # Arguments
///
/// * `segment_header` - A slice of bytes representing the JPEG segment header.
///
/// # Returns
///
/// * The length of the JPEG segment if the header is valid.
/// * `0` if the header is invalid.
pub fn extract_segment_length(segment_header: &[u8]) -> u16 {
    if segment_header.len() >= 2 {
        u16::from_be_bytes([segment_header[0], segment_header[1]])
    } else {
        0
    }
}

/// Checks if the provided data starts with the JPEG EOI marker.
///
/// # Arguments
///
/// * `data` - A slice of bytes to check.
///
/// # Returns
///
/// * `true` if the data starts with the JPEG EOI marker (0xFFD9).
/// * `false` otherwise.
pub fn is_jpeg_eoi(data: &[u8]) -> bool {
    data.len() >= 2 && data[0] == 0xFF && data[1] == 0xD9
}
