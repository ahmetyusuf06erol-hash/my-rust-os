/// Converts a logical block address (LBA) shift value to the number of bytes per block.
///
/// # Arguments
///
/// * `shift` - The LBA shift value, which determines the block size.
///
/// # Returns
///
/// The number of bytes per block.
pub fn lba_bytes(shift: u8) -> usize {
    1 << shift
}

/// Calculates the number of blocks required to store a given number of bytes.
///
/// # Arguments
///
/// * `bytes` - The total number of bytes to store.
/// * `shift` - The LBA shift value, which determines the block size.
///
/// # Returns
///
/// The number of blocks required.
pub fn blocks_for_bytes(bytes: usize, shift: u8) -> usize {
    (bytes + (1 << shift) - 1) >> shift
}

/// Helper method to calculate the total size in bytes for a given number of blocks.
///
/// # Arguments
///
/// * `blocks` - The number of blocks.
/// * `shift` - The LBA shift value, which determines the block size.
///
/// # Returns
///
/// The total size in bytes.
pub fn total_size_in_bytes(blocks: usize, shift: u8) -> usize {
    blocks * lba_bytes(shift)
}

/// Helper method to calculate the number of blocks that can fit within a given size in bytes.
///
/// # Arguments
///
/// * `size` - The total size in bytes.
/// * `shift` - The LBA shift value, which determines the block size.
///
/// # Returns
///
/// The number of blocks that can fit within the given size.
pub fn blocks_for_size(size: usize, shift: u8) -> usize {
    blocks_for_bytes(size, shift)
}
