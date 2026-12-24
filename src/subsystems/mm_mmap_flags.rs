pub const PROT_READ: usize = 0x1;
pub const PROT_WRITE: usize = 0x2;
pub const PROT_EXEC: usize = 0x4;
pub const MAP_PRIVATE: usize = 0x2;
pub const MAP_SHARED: usize = 0x1;

/// Checks if the given memory protection flags include the executable flag.
///
/// # Arguments
///
/// * `flags` - The memory protection flags to check.
///
/// # Returns
///
/// * `true` if the executable flag is set, `false` otherwise.
pub fn is_executable(flags: usize) -> bool {
    flags & PROT_EXEC != 0
}

/// Checks if the given memory mapping flags include the private flag.
///
/// # Arguments
///
/// * `flags` - The memory mapping flags to check.
///
/// # Returns
///
/// * `true` if the private flag is set, `false` otherwise.
pub fn is_private(flags: usize) -> bool {
    flags & MAP_PRIVATE != 0
}

/// Checks if the given memory mapping flags include the shared flag.
///
/// # Arguments
///
/// * `flags` - The memory mapping flags to check.
///
/// # Returns
///
/// * `true` if the shared flag is set, `false` otherwise.
pub fn is_shared(flags: usize) -> bool {
    flags & MAP_SHARED != 0
}
