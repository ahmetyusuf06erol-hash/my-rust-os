use core::slice;

/// Parses the PNG signature and dimensions from the given data.
///
/// # Arguments
///
/// * `data` - A slice of bytes containing the PNG data.
///
/// # Returns
///
/// * `Some((u32, u32))` - The width and height of the PNG image if the signature is valid.
/// * `None` - If the data is too short or the signature is invalid.
pub fn parse_png_signature_and_dimensions(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 24 {
        return None;
    }

    let signature = &data[..8];
    if signature != b"\x89PNG\r\n\x1a\n" {
        return None;
    }

    let width = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let height = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);

    Some((width, height))
}

/// Checks if the given data starts with the PNG signature.
///
/// # Arguments
///
/// * `data` - A slice of bytes containing the PNG data.
///
/// # Returns
///
/// * `bool` - `true` if the data starts with the PNG signature, `false` otherwise.
pub fn has_png_signature(data: &[u8]) -> bool {
    data.len() >= 8 && &data[..8] == b"\x89PNG\r\n\x1a\n"
}

/// Extracts the dimensions from the PNG data.
///
/// # Arguments
///
/// * `data` - A slice of bytes containing the PNG data.
///
/// # Returns
///
/// * `Option<(u32, u32)>` - The width and height of the PNG image if the dimensions are valid.
/// * `None` - If the data is too short or the dimensions are invalid.
pub fn extract_dimensions(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 24 {
        return None;
    }

    let width = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let height = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);

    Some((width, height))
}
