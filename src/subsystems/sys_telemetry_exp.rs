/// Calculates the health score based on CPU usage, memory usage, and temperature.
///
/// # Arguments
///
/// * `cpu_pct` - CPU usage percentage.
/// * `mem_pct` - Memory usage percentage.
/// * `temp_c` - Temperature in Celsius.
///
/// # Returns
///
/// * Health score as a u8.
pub fn calculate_health_score(cpu_pct: u8, mem_pct: u8, temp_c: u8) -> u8 {
    const MAX_CPU_PCT: u8 = 100;
    const MAX_MEM_PCT: u8 = 100;
    const MAX_TEMP_C: u8 = 100;

    const CPU_WEIGHT: u32 = 40;
    const MEM_WEIGHT: u32 = 30;
    const TEMP_WEIGHT: u32 = 30;

    let cpu_score = (cpu_pct as u32 * CPU_WEIGHT) / MAX_CPU_PCT as u32;
    let mem_score = (mem_pct as u32 * MEM_WEIGHT) / MAX_MEM_PCT as u32;
    let temp_score = (temp_c as u32 * TEMP_WEIGHT) / MAX_TEMP_C as u32;

    (cpu_score + mem_score + temp_score) as u8
}

/// Converts a temperature in Celsius to a health score component.
///
/// # Arguments
///
/// * `temp_c` - Temperature in Celsius.
///
/// # Returns
///
/// * Health score component as a u8.
fn temp_to_health_score(temp_c: u8) -> u8 {
    const MAX_TEMP_C: u8 = 100;
    const TEMP_WEIGHT: u32 = 30;

    let temp_score = (temp_c as u32 * TEMP_WEIGHT) / MAX_TEMP_C as u32;
    temp_score as u8
}

/// Converts a memory usage percentage to a health score component.
///
/// # Arguments
///
/// * `mem_pct` - Memory usage percentage.
///
/// # Returns
///
/// * Health score component as a u8.
fn mem_to_health_score(mem_pct: u8) -> u8 {
    const MAX_MEM_PCT: u8 = 100;
    const MEM_WEIGHT: u32 = 30;

    let mem_score = (mem_pct as u32 * MEM_WEIGHT) / MAX_MEM_PCT as u32;
    mem_score as u8
}
