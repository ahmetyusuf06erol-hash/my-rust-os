use core::slice;

/// Validates the header of a Git packfile.
///
/// # Arguments
///
/// * `data` - A slice containing the data of the packfile.
///
/// # Returns
///
/// * `bool` - `true` if the header is valid, `false` otherwise.
pub fn validate_packfile_header(data: &[u8]) -> bool {
    if data.len() < 12 {
        return false;
    }
    if &data[0..4] != b"PACK" {
        return false;
    }
    let version = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
    let object_count = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);
    version == 2 && object_count > 0
}

/// Extracts the version from a Git packfile header.
///
/// # Arguments
///
/// * `data` - A slice containing the data of the packfile.
///
/// # Returns
///
/// * `Option<u32>` - The version if the header is valid, `None` otherwise.
pub fn extract_version(data: &[u8]) -> Option<u32> {
    if data.len() < 12 {
        return None;
    }
    if &data[0..4] != b"PACK" {
        return None;
    }
    Some(u32::from_be_bytes([data[4], data[5], data[6], data[7]]))
}

/// Extracts the object count from a Git packfile header.
///
/// # Arguments
///
/// * `data` - A slice containing the data of the packfile.
///
/// # Returns
///
/// * `Option<u32>` - The object count if the header is valid, `None` otherwise.
pub fn extract_object_count(data: &[u8]) -> Option<u32> {
    if data.len() < 12 {
        return None;
    }
    if &data[0..4] != b"PACK" {
        return None;
    }
    Some(u32::from_be_bytes([data[8], data[9], data[10], data[11]]))
}
