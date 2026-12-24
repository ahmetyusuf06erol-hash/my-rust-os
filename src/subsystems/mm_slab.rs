/// Returns the size class for a given slot size.
///
/// # Arguments
///
/// * `slot_size` - The size of a slot in bytes.
///
/// # Returns
///
/// * The size class as a usize.
///
/// # Safety
///
/// * This function is safe as it only contains a match statement with known values.
pub fn slab_size_class(slot_size: usize) -> usize {
    match slot_size {
        32 => 0,
        64 => 1,
        128 => 2,
        256 => 3,
        512 => 4,
        1024 => 5,
        2048 => 6,
        4096 => 7,
        _ => panic!("Unsupported slot size"),
    }
}

/// Calculates the number of slots for a given size class.
///
/// # Arguments
///
/// * `size_class` - The size class.
///
/// # Returns
///
/// * The number of slots as a usize.
///
/// # Safety
///
/// * This function is safe as it only contains a left shift operation with known values.
pub fn slots_per_class(size_class: usize) -> usize {
    1 << size_class
}

/// Returns the slot size for a given size class.
///
/// # Arguments
///
/// * `size_class` - The size class.
///
/// # Returns
///
/// * The slot size as a usize.
///
/// # Safety
///
/// * This function is safe as it only contains a match statement with known values.
pub fn slot_size_for_class(size_class: usize) -> usize {
    match size_class {
        0 => 32,
        1 => 64,
        2 => 128,
        3 => 256,
        4 => 512,
        5 => 1024,
        6 => 2048,
        7 => 4096,
        _ => panic!("Invalid size class"),
    }
}

/// Returns the size class for a given slot size, if supported.
///
/// # Arguments
///
/// * `slot_size` - The size of a slot in bytes.
///
/// # Returns
///
/// * Some(size_class) if the slot size is supported, None otherwise.
///
/// # Safety
///
/// * This function is safe as it only contains a match statement with known values.
pub fn try_slab_size_class(slot_size: usize) -> Option<usize> {
    match slot_size {
        32 => Some(0),
        64 => Some(1),
        128 => Some(2),
        256 => Some(3),
        512 => Some(4),
        1024 => Some(5),
        2048 => Some(6),
        4096 => Some(7),
        _ => None,
    }
}
