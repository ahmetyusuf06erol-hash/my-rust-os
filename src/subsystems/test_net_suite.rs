/// Checks if the given IPv4 address is in the private range (RFC 1918).
///
/// # Arguments
///
/// * `ip` - A 4-element array representing an IPv4 address.
///
/// # Returns
///
/// * `true` if the IP is in the private range, `false` otherwise.
pub fn is_rfc1918(ip: [u8; 4]) -> bool {
    (ip[0] == 10) ||
    (ip[0] == 172 && (ip[1] & 0xf0) == 16) ||
    (ip[0] == 192 && ip[1] == 168)
}

/// Checks if the given IPv4 address is a loopback address.
///
/// # Arguments
///
/// * `ip` - A 4-element array representing an IPv4 address.
///
/// # Returns
///
/// * `true` if the IP is a loopback address, `false` otherwise.
pub fn is_loopback(ip: [u8; 4]) -> bool {
    ip == [127, 0, 0, 1]
}

/// Checks if the given IPv4 address is a multicast address.
///
/// # Arguments
///
/// * `ip` - A 4-element array representing an IPv4 address.
///
/// # Returns
///
/// * `true` if the IP is a multicast address, `false` otherwise.
pub fn is_multicast(ip: [u8; 4]) -> bool {
    (ip[0] & 0xf0) == 0xe0
}

/// Checks if the given IPv4 address is a broadcast address.
///
/// # Arguments
///
/// * `ip` - A 4-element array representing an IPv4 address.
///
/// # Returns
///
/// * `true` if the IP is a broadcast address, `false` otherwise.
pub fn is_broadcast(ip: [u8; 4]) -> bool {
    ip[0] == 255 && ip[1] == 255 && ip[2] == 255 && ip[3] == 255
}
