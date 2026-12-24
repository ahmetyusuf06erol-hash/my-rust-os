/// Estimates the VRAM usage in megabytes for a given number of parameters.
///
/// # Arguments
///
/// * `params_b_x10` - Number of parameters, multiplied by 10.
///
/// # Returns
///
/// * Estimated VRAM usage in megabytes.
pub fn est_q4_vram_mb(params_b_x10: usize) -> usize {
    const TOKENS_PER_PARAM: usize = 4;
    const VRAM_PER_TOKEN: usize = 4;
    const VRAM_PER_MB: usize = 1024 * 1024;

    (params_b_x10 * TOKENS_PER_PARAM * VRAM_PER_TOKEN) / VRAM_PER_MB
}

/// Converts bytes to megabytes.
///
/// # Arguments
///
/// * `bytes` - Number of bytes.
///
/// # Returns
///
/// * Number of megabytes.
pub fn bytes_to_mb(bytes: usize) -> usize {
    bytes / (1024 * 1024)
}

/// Converts megabytes to bytes.
///
/// # Arguments
///
/// * `mb` - Number of megabytes.
///
/// # Returns
///
/// * Number of bytes.
pub fn mb_to_bytes(mb: usize) -> usize {
    mb * (1024 * 1024)
}
