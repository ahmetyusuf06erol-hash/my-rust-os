use core::sync::atomic::{AtomicU64, Ordering};

static ENTROPY_POOL: AtomicU64 = AtomicU64::new(0);

/// Mixes a sample into the entropy pool.
///
/// # Arguments
///
/// * `sample` - The sample to mix into the entropy pool.
pub fn mix_sample(sample: u64) {
    let mut pool = ENTROPY_POOL.load(Ordering::Relaxed);
    pool ^= sample;
    pool = pool.wrapping_add(sample);
    pool = pool.rotate_left(32);
    pool = pool.wrapping_add(sample);
    ENTROPY_POOL.store(pool, Ordering::Relaxed);
}

/// Extracts a 64-bit value from the entropy pool.
///
/// # Returns
///
/// * A 64-bit value extracted from the entropy pool.
pub fn extract_u64() -> u64 {
    let mut pool = ENTROPY_POOL.load(Ordering::Relaxed);
    pool = pool.wrapping_add(pool.rotate_right(32));
    pool = pool.wrapping_add(pool.rotate_left(16));
    pool = pool.wrapping_add(pool.rotate_right(8));
    pool = pool.wrapping_add(pool.rotate_left(4));
    pool = pool.wrapping_add(pool.rotate_right(2));
    pool = pool.wrapping_add(pool.rotate_left(1));
    ENTROPY_POOL.store(pool, Ordering::Relaxed);
    pool
}

/// Rotates a 64-bit value left by a specified number of bits.
///
/// # Arguments
///
/// * `value` - The value to rotate.
/// * `bits` - The number of bits to rotate left.
///
/// # Returns
///
/// * The rotated value.
fn rotate_left(value: u64, bits: u32) -> u64 {
    value.rotate_left(bits)
}

/// Rotates a 64-bit value right by a specified number of bits.
///
/// # Arguments
///
/// * `value` - The value to rotate.
/// * `bits` - The number of bits to rotate right.
///
/// # Returns
///
/// * The rotated value.
fn rotate_right(value: u64, bits: u32) -> u64 {
    value.rotate_right(bits)
}
