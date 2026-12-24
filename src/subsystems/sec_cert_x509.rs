use core::mem::size_of;

const TAG_MASK: u8 = 0x1F;
const LENGTH_MASK: u8 = 0x80;

/// Parses the ASN.1 DER tag and length from the given data.
///
/// # Returns
///
/// - `Some((tag, length, header_bytes, is_sequence))` if successful.
/// - `None` if the data is empty or invalid.
fn parse_asn1_der_tag_length(data: &[u8]) -> Option<(u8, usize, usize, bool)> {
    if data.is_empty() {
        return None;
    }

    let tag = data[0] & TAG_MASK;
    let mut length = data[0] & LENGTH_MASK;
    let mut header_bytes = 1;

    if length == 0x80 {
        return None;
    } else if length < 0x80 {
        return Some((tag, length as usize, header_bytes, tag == 0x30));
    } else {
        length &= 0x7F;
        if data.len() < header_bytes + length as usize {
            return None;
        }
        header_bytes += length as usize;
        return Some((tag, length as usize, header_bytes, tag == 0x30));
    }
}

/// Checks if the given tag is a sequence.
fn is_sequence(tag: u8) -> bool {
    tag == 0x30
}

/// Extracts the value from an ASN.1 DER encoded sequence.
///
/// # Returns
///
/// - `Some(value)` if successful.
/// - `None` if the data is empty or invalid.
fn extract_sequence_value(data: &[u8]) -> Option<&[u8]> {
    if data.is_empty() {
        return None;
    }

    let (tag, length, header_bytes, _) = parse_asn1_der_tag_length(data)?;
    if !is_sequence(tag) {
        return None;
    }

    if data.len() < header_bytes + length {
        return None;
    }

    Some(&data[header_bytes..header_bytes + length])
}

/// Parses the integer value from an ASN.1 DER encoded integer.
///
/// # Returns
///
/// - `Some(value)` if successful.
/// - `None` if the data is empty or invalid.
fn parse_integer_value(data: &[u8]) -> Option<i32> {
    if data.is_empty() {
        return None;
    }

    let (tag, length, header_bytes, _) = parse_asn1_der_tag_length(data)?;
    if tag != 0x02 {
        return None;
    }

    if data.len() < header_bytes + length {
        return None;
    }

    let value = &data[header_bytes..header_bytes + length];
    if value.len() > 4 {
        return None;
    }

    let mut result = 0;
    for byte in value {
        result = (result << 8) | *byte as i32;
    }

    Some(result)
}
