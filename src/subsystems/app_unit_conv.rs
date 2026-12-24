/// Converts Celsius to Fahrenheit.
///
/// # Arguments
///
/// * `c` - Temperature in Celsius.
///
/// # Returns
///
/// Temperature in Fahrenheit.
pub fn c_to_f(c: i32) -> i32 {
    (c * 9 / 5) + 32
}

/// Converts kilometers to miles (multiplied by 10).
///
/// # Arguments
///
/// * `km` - Distance in kilometers.
///
/// # Returns
///
/// Distance in miles (multiplied by 10).
pub fn km_to_miles_x10(km: u32) -> u32 {
    km * 62
}

/// Converts megabytes to kilobytes.
///
/// # Arguments
///
/// * `mb` - Storage in megabytes.
///
/// # Returns
///
/// Storage in kilobytes.
pub fn mb_to_kb(mb: u64) -> u64 {
    mb * 1024
}

/// Converts Celsius to Fahrenheit safely.
///
/// # Arguments
///
/// * `c` - Temperature in Celsius.
///
/// # Returns
///
/// Temperature in Fahrenheit if within safe bounds, otherwise `None`.
pub fn c_to_f_safe(c: i32) -> Option<i32> {
    if c > i32::MAX / 9 * 5 - 32 {
        None
    } else {
        Some((c * 9 / 5) + 32)
    }
}

/// Converts kilometers to miles (multiplied by 10) safely.
///
/// # Arguments
///
/// * `km` - Distance in kilometers.
///
/// # Returns
///
/// Distance in miles (multiplied by 10) if within safe bounds, otherwise `None`.
pub fn km_to_miles_x10_safe(km: u32) -> Option<u32> {
    if km > u32::MAX / 62 {
        None
    } else {
        Some(km * 62)
    }
}
