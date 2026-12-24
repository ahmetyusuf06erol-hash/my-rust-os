use core::slice;

/// Checks if the provided data is a valid DWARF debug information header.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the DWARF data.
///
/// # Returns
///
/// * `bool` - `true` if the data is a valid DWARF header, `false` otherwise.
pub fn is_valid_dwarf(data: &[u8]) -> bool {
    if data.len() < 4 {
        return false;
    }
    let unit_len = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if unit_len < 4 {
        return false;
    }
    let version = u16::from_le_bytes([data[4], data[5]]);
    version >= 2 && version <= 5
}

/// Extracts the length of the DWARF unit from the header.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the DWARF data.
///
/// # Returns
///
/// * `Option<u32>` - The length of the DWARF unit if valid, `None` otherwise.
pub fn get_dwarf_unit_length(data: &[u8]) -> Option<u32> {
    if data.len() < 4 {
        return None;
    }
    Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]]))
}

/// Extracts the version of the DWARF debug information from the header.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the DWARF data.
///
/// # Returns
///
/// * `Option<u16>` - The version of the DWARF debug information if valid, `None` otherwise.
pub fn get_dwarf_version(data: &[u8]) -> Option<u16> {
    if data.len() < 6 {
        return None;
    }
    Some(u16::from_le_bytes([data[4], data[5]]))
}
