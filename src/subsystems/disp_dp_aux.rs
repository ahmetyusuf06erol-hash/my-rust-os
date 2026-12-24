/// Calculates the bandwidth in Mbps based on the number of lanes and rate code.
///
/// # Arguments
///
/// * `lanes` - The number of lanes.
/// * `rate_code` - The rate code.
///
/// # Returns
///
/// The bandwidth in Mbps.
pub fn bandwidth_mbps(lanes: u8, rate_code: u8) -> u32 {
    match rate_code {
        0x01 => lanes as u32 * 160,  // 1.6 Gbps per lane
        0x02 => lanes as u32 * 200,  // 2.0 Gbps per lane
        0x03 => lanes as u32 * 240,  // 2.4 Gbps per lane
        0x04 => lanes as u32 * 280,  // 2.8 Gbps per lane
        0x05 => lanes as u32 * 320,  // 3.2 Gbps per lane
        0x06 => lanes as u32 * 400,  // 4.0 Gbps per lane
        0x07 => lanes as u32 * 480,  // 4.8 Gbps per lane
        0x08 => lanes as u32 * 560,  // 5.6 Gbps per lane
        0x09 => lanes as u32 * 640,  // 6.4 Gbps per lane
        0x0A => lanes as u32 * 800,  // 8.0 Gbps per lane
        0x0B => lanes as u32 * 880,  // 8.8 Gbps per lane
        0x0C => lanes as u32 * 1040, // 10.4 Gbps per lane
        0x0D => lanes as u32 * 1280, // 12.8 Gbps per lane
        0x0E => lanes as u32 * 1360, // 13.6 Gbps per lane
        0x0F => lanes as u32 * 1600, // 16.0 Gbps per lane
        _ => 0,
    }
}

/// Converts a rate code to a Gbps value.
///
/// # Arguments
///
/// * `rate_code` - The rate code.
///
/// # Returns
///
/// The Gbps value.
pub fn rate_code_to_gbps(rate_code: u8) -> u32 {
    match rate_code {
        0x01 => 160,
        0x02 => 200,
        0x03 => 240,
        0x04 => 280,
        0x05 => 320,
        0x06 => 400,
        0x07 => 480,
        0x08 => 560,
        0x09 => 640,
        0x0A => 800,
        0x0B => 880,
        0x0C => 1040,
        0x0D => 1280,
        0x0E => 1360,
        0x0F => 1600,
        _ => 0,
    }
}

/// Converts a Gbps value to a bandwidth in Mbps.
///
/// # Arguments
///
/// * `gbps` - The Gbps value.
///
/// # Returns
///
/// The bandwidth in Mbps.
pub fn gbps_to_bandwidth_mbps(gbps: u32) -> u32 {
    gbps * 1000
}
