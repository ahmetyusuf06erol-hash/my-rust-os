use core::slice;

/// Validates if the given data slice contains a valid ICC profile header.
///
/// The ICC profile header is considered valid if it is at least 128 bytes long
/// and the signature "acsp" is present at the 36th to 40th byte position.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the ICC profile data.
///
/// # Returns
///
/// * `bool` - `true` if the header is valid, `false` otherwise.
pub fn validate_icc_header(data: &[u8]) -> bool {
    data.len() >= 128 && &data[36..40] == b"acsp"
}

/// Extracts the profile description from the ICC profile header.
///
/// The profile description is located at the 12th to 79th byte position in the header.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the ICC profile data.
///
/// # Returns
///
/// * `Option<&str>` - A string slice of the profile description if valid, `None` otherwise.
pub fn extract_profile_description(data: &[u8]) -> Option<&str> {
    if data.len() >= 80 {
        core::str::from_utf8(&data[12..79]).ok()
    } else {
        None
    }
}

/// Retrieves the profile creator from the ICC profile header.
///
/// The profile creator is located at the 80th to 119th byte position in the header.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the ICC profile data.
///
/// # Returns
///
/// * `Option<&str>` - A string slice of the profile creator if valid, `None` otherwise.
pub fn extract_profile_creator(data: &[u8]) -> Option<&str> {
    if data.len() >= 120 {
        core::str::from_utf8(&data[80..119]).ok()
    } else {
        None
    }
}
