/// Converts a size in bytes to the corresponding order.
///
/// # Arguments
///
/// * `bytes` - The size in bytes.
///
/// # Returns
///
/// The order as a usize.
pub fn size_to_order(bytes: usize) -> usize {
    (bytes + (1 << 12) - 1) >> 12
}

/// Converts an order to the number of pages.
///
/// # Arguments
///
/// * `order` - The order as a usize.
///
/// # Returns
///
/// The number of pages as a usize.
pub fn order_to_pages(order: usize) -> usize {
    1 << order
}

/// Calculates the buddy index for a given index and order.
///
/// # Arguments
///
/// * `idx` - The index as a usize.
/// * `order` - The order as a usize.
///
/// # Returns
///
/// The buddy index as a usize.
pub fn buddy_index(idx: usize, order: usize) -> usize {
    idx ^ (1 << order)
}

/// Checks if a given index is a power of two.
///
/// # Arguments
///
/// * `idx` - The index as a usize.
///
/// # Returns
///
/// true if `idx` is a power of two, false otherwise.
pub fn is_power_of_two(idx: usize) -> bool {
    idx != 0 && (idx & (idx - 1)) == 0
}

/// Aligns a given address up to the nearest power of two.
///
/// # Arguments
///
/// * `addr` - The address as a usize.
///
/// # Returns
///
/// The aligned address as a usize.
pub fn align_up(addr: usize) -> usize {
    (addr + (1 << 12) - 1) & !(1 << 12)
}
