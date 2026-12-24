/// Checks if the first byte of a QUIC header indicates a long header.
///
/// # Arguments
///
/// * `first_byte` - The first byte of the QUIC header.
///
/// # Returns
///
/// * `true` if the header is a long header, `false` otherwise.
pub fn is_long_header(first_byte: u8) -> bool {
    (first_byte & 0x80) != 0
}

/// Checks if the fixed bit in the first byte of a QUIC header is set to 0.
///
/// # Arguments
///
/// * `first_byte` - The first byte of the QUIC header.
///
/// # Returns
///
/// * `true` if the fixed bit is 0, `false` otherwise.
pub fn fixed_bit_ok(first_byte: u8) -> bool {
    (first_byte & 0x40) == 0
}

/// Extracts the version number from the first byte of a QUIC header.
///
/// # Arguments
///
/// * `first_byte` - The first byte of the QUIC header.
///
/// # Returns
///
/// * The version number extracted from the header.
pub fn extract_version(first_byte: u8) -> u8 {
    first_byte & 0x3F
}

/// Checks if the first byte of a QUIC header is a valid version.
///
/// # Arguments
///
/// * `first_byte` - The first byte of the QUIC header.
///
/// # Returns
///
/// * `true` if the version is valid, `false` otherwise.
pub fn is_valid_version(first_byte: u8) -> bool {
    extract_version(first_byte) == 0x01
}
