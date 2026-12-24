use core::net::{Ipv4Addr, SocketAddrV4};
use core::str::FromStr;

/// MDNS port used for multicast DNS queries and responses.
pub const MDNS_PORT: u16 = 5353;

/// Multicast IPv4 address for MDNS.
pub const MDNS_MCAST_IPV4: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);

/// Local domain suffix used in MDNS.
pub const IS_LOCAL_DOMAIN: &str = ".local";

/// Checks if a given domain name is a local domain.
///
/// # Arguments
///
/// * `domain` - A string slice that holds the domain name.
///
/// # Returns
///
/// * `bool` - `true` if the domain is a local domain, `false` otherwise.
pub fn is_local_domain(domain: &str) -> bool {
    domain.ends_with(IS_LOCAL_DOMAIN)
}

/// Constructs a multicast socket address for MDNS.
///
/// # Returns
///
/// * `SocketAddrV4` - The multicast socket address.
pub fn mdns_multicast_addr() -> SocketAddrV4 {
    SocketAddrV4::new(MDNS_MCAST_IPV4, MDNS_PORT)
}
