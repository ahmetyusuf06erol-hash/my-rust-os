/// Calculates the percentage of free memory.
///
/// # Arguments
///
/// * `free` - The amount of free memory.
/// * `total` - The total amount of memory.
///
/// # Returns
///
/// * The percentage of free memory as a `u8`.
pub fn free_pct(free: usize, total: usize) -> u8 {
    if total == 0 {
        return 0;
    }
    let free_pct = (free as f32 / total as f32) * 100.0;
    (100.0 - free_pct) as u8
}

/// Determines the memory pressure level based on the free memory percentage.
///
/// # Arguments
///
/// * `free_pct` - The percentage of free memory.
///
/// # Returns
///
/// * The memory pressure level as a `u8`.
pub fn pressure_level(free_pct: u8) -> u8 {
    match free_pct {
        0..=10 => 5,
        11..=20 => 4,
        21..=30 => 3,
        31..=40 => 2,
        41..=50 => 1,
        _ => 0,
    }
}

/// Converts a percentage to a memory pressure level.
///
/// # Arguments
///
/// * `free_pct` - The percentage of free memory.
///
/// # Returns
///
/// * The memory pressure level as a `u8`.
pub fn pressure_level_from_free_pct(free_pct: u8) -> u8 {
    pressure_level(free_pct)
}

/// Calculates the memory pressure level based on the amount of free and total memory.
///
/// # Arguments
///
/// * `free` - The amount of free memory.
/// * `total` - The total amount of memory.
///
/// # Returns
///
/// * The memory pressure level as a `u8`.
pub fn pressure_level_from_free_and_total(free: usize, total: usize) -> u8 {
    free_pct(free, total)
}
