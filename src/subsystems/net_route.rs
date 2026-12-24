use core::cmp::Ordering;

const ROUTES: [(u32, u32, u32, u32, u32); 8] = [
    (0x0A000000, 0xFFFFFF00, 0x0A000001, 0, 0), // 10.0.0.0/24 via 10.0.0.1
    (0x0B000000, 0xFFFFFF00, 0x0B000001, 0, 1), // 11.0.0.0/24 via 11.0.0.1
    (0x0C000000, 0xFFFFFF00, 0x0C000001, 0, 2), // 12.0.0.0/24 via 12.0.0.1
    (0x0D000000, 0xFFFFFF00, 0x0D000001, 0, 3), // 13.0.0.0/24 via 13.0.0.1
    (0x0E000000, 0xFFFFFF00, 0x0E000001, 0, 4), // 14.0.0.0/24 via 14.0.0.1
    (0x0F000000, 0xFFFFFF00, 0x0F000001, 0, 5), // 15.0.0.0/24 via 15.0.0.1
    (0x10000000, 0xFFFFFF00, 0x10000001, 0, 6), // 16.0.0.0/24 via 16.0.0.1
    (0x11000000, 0xFFFFFF00, 0x11000001, 0, 7), // 17.0.0.0/24 via 17.0.0.1
];

/// Lookup the route for a given IP address.
///
/// # Arguments
///
/// * `ip` - The IP address to lookup.
///
/// # Returns
///
/// * `Option<(u32, u32)>` - The gateway and interface index if a route is found, otherwise `None`.
fn lookup(ip: u32) -> Option<(u32, u32)> {
    ROUTES.iter().max_by(|a, b| {
        let a_mask = a.1;
        let b_mask = b.1;
        let a_match = ip & a_mask;
        let b_match = ip & b_mask;
        match a_mask.cmp(&b_mask) {
            Ordering::Equal => a_match.cmp(&b_match),
            other => other,
        }
    }).map(|&(dest, _, gateway, _, iface)| (gateway, iface))
}

fn main() {
    let ip = 0x0A000002; // 10.0.0.2
    if let Some((gateway, iface)) = lookup(ip) {
        // println!("Gateway: {}, Interface: {}", gateway, iface);
    } else {
        // println!("No route found");
    }
}
