/// Parses the NAL unit header from a byte.
///
/// # Arguments
///
/// * `b` - A byte containing the NAL unit header.
///
/// # Returns
///
/// A tuple containing the NAL reference IDC and NAL unit type.
fn parse_nal_unit_header(b: u8) -> (u8, u8) {
    let nal_ref_idc = (b & 0b11100000) >> 5;
    let nal_unit_type = b & 0b00011111;
    (nal_ref_idc, nal_unit_type)
}

/// Checks if the NAL unit type indicates a keyframe (IDR).
///
/// # Arguments
///
/// * `nal_unit_type` - The NAL unit type to check.
///
/// # Returns
///
/// `true` if the NAL unit type is 5 (IDR), `false` otherwise.
fn is_keyframe_idr(nal_unit_type: u8) -> bool {
    nal_unit_type == 5
}

/// Extracts the NAL unit type from a byte.
///
/// # Arguments
///
/// * `b` - A byte containing the NAL unit header.
///
/// # Returns
///
/// The NAL unit type.
fn extract_nal_unit_type(b: u8) -> u8 {
    b & 0b00011111
}

/// Checks if the NAL unit type indicates a slice.
///
/// # Arguments
///
/// * `nal_unit_type` - The NAL unit type to check.
///
/// # Returns
///
/// `true` if the NAL unit type is a slice, `false` otherwise.
fn is_slice(nal_unit_type: u8) -> bool {
    (nal_unit_type >= 1 && nal_unit_type <= 2) || (nal_unit_type >= 4 && nal_unit_type <= 23)
}
