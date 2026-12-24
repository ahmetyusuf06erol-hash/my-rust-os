use core::str::from_utf8;

const HTTP_VERSION: &[u8] = b"HTTP/1.1 ";
const CRLF: &[u8] = b"\r\n\r\n";

/// Parses the HTTP status code from the input bytes.
///
/// # Arguments
///
/// * `input` - A slice of bytes representing the HTTP response.
///
/// # Returns
///
/// * `Some(u16)` - The parsed HTTP status code if successful.
/// * `None` - If the input is invalid or does not contain a valid status code.
pub fn parse_http_status(input: &[u8]) -> Option<u16> {
    if input.len() < HTTP_VERSION.len() + 4 {
        return None;
    }

    if &input[0..HTTP_VERSION.len()] != HTTP_VERSION {
        return None;
    }

    let status_code_start = HTTP_VERSION.len();
    let status_code_end = status_code_start + 3;

    if status_code_end >= input.len() {
        return None;
    }

    let status_code_bytes = &input[status_code_start..status_code_end];
    if !status_code_bytes.iter().all(|&b| b.is_ascii_digit()) {
        return None;
    }

    let status_code_str = from_utf8(status_code_bytes).unwrap();
    let status_code = status_code_str.parse::<u16>().unwrap();

    if input.len() < status_code_end + CRLF.len() {
        return None;
    }

    if &input[status_code_end..status_code_end + CRLF.len()] != CRLF {
        return None;
    }

    Some(status_code)
}

/// Finds the offset of the end of the headers in the input bytes.
///
/// # Arguments
///
/// * `input` - A slice of bytes representing the HTTP response.
///
/// # Returns
///
/// * `Some(usize)` - The offset of the end of the headers if successful.
/// * `None` - If the input does not contain a valid CRLF sequence.
pub fn find_header_end_offset(input: &[u8]) -> Option<usize> {
    input.iter().position(|&b| b == CRLF[0] && input.get(input.iter().position(|&b| b == CRLF[1]).unwrap() + 1) == Some(&CRLF[2]))
}

/// Extracts the headers from the HTTP response.
///
/// # Arguments
///
/// * `input` - A slice of bytes representing the HTTP response.
///
/// # Returns
///
/// * `Option<&[u8]>` - The headers if successful.
pub fn extract_headers(input: &[u8]) -> Option<&[u8]> {
    find_header_end_offset(input).map(|offset| &input[0..offset])
}

/// Extracts the body from the HTTP response.
///
/// # Arguments
///
/// * `input` - A slice of bytes representing the HTTP response.
///
/// # Returns
///
/// * `Option<&[u8]>` - The body if successful.
pub fn extract_body(input: &[u8]) -> Option<&[u8]> {
    find_header_end_offset(input).map(|offset| &input[offset + CRLF.len()..])
}
