/// Checks if a physical address requires a bounce buffer.
///
/// # Arguments
///
/// * `phys` - The physical address to check.
/// * `mask` - The mask to apply to the physical address.
///
/// # Returns
///
/// * `true` if the physical address requires a bounce buffer.
/// * `false` otherwise.
pub fn needs_bounce(phys: u64, mask: u64) -> bool {
    (phys & mask) != 0
}

/// Calculates the bounce buffer address for a given physical address.
///
/// # Arguments
///
/// * `phys` - The physical address to calculate the bounce buffer address for.
/// * `bounce_base` - The base address of the bounce buffer.
/// * `mask` - The mask to apply to the physical address.
///
/// # Returns
///
/// * The bounce buffer address.
pub fn bounce_address(phys: u64, bounce_base: u64, mask: u64) -> u64 {
    if needs_bounce(phys, mask) {
        bounce_base | (phys & mask)
    } else {
        phys
    }
}

/// Calculates the physical address from a bounce buffer address.
///
/// # Arguments
///
/// * `bounce_addr` - The bounce buffer address to calculate the physical address from.
/// * `bounce_base` - The base address of the bounce buffer.
/// * `mask` - The mask to apply to the bounce buffer address.
///
/// # Returns
///
/// * The physical address.
pub fn phys_address(bounce_addr: u64, bounce_base: u64, mask: u64) -> u64 {
    if bounce_addr >= bounce_base {
        bounce_addr & !mask
    } else {
        bounce_addr
    }
}
