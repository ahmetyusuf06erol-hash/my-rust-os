/// Checks if the buffer contains the byte sequence for "tool_call_key".
///
/// # Arguments
///
/// * `buf` - A slice of bytes to search within.
///
/// # Returns
///
/// * `true` if the byte sequence is found, `false` otherwise.
fn has_tool_call_key(buf: &[u8]) -> bool {
    buf.contains(&b"tool_call_key"[0])
}

/// Searches for the byte sequence "tool_call_key" in the buffer and returns its index.
///
/// # Arguments
///
/// * `buf` - A slice of bytes to search within.
///
/// # Returns
///
/// * `Some(index)` if the byte sequence is found, `None` otherwise.
fn find_tool_call_key(buf: &[u8]) -> Option<usize> {
    buf.iter().position(|&b| b == b't' && &buf[b as usize..b as usize + 13] == b"tool_call_key")
}

/// Counts the occurrences of the byte sequence "tool_call_key" in the buffer.
///
/// # Arguments
///
/// * `buf` - A slice of bytes to search within.
///
/// # Returns
///
/// * The number of times the byte sequence is found.
fn count_tool_call_key(buf: &[u8]) -> usize {
    buf.windows(13).filter(|w| w == b"tool_call_key").count()
}
