/// Checks if the given address is 2MB aligned.
pub fn is_2m_aligned(addr: usize) -> bool {
    addr & 0x1FFFFF == 0
}

/// Aligns the given address up to the nearest 2MB boundary.
pub fn align_up_2m(addr: usize) -> usize {
    (addr + 0x1FFFFF) & !0x1FFFFF
}

/// Checks if the given address is 1GB aligned.
pub fn is_1g_aligned(addr: usize) -> bool {
    addr & 0x3FFFFFFF == 0
}

/// Rounds up the given address to the nearest 2MB boundary.
pub fn round_up_2m(addr: usize) -> usize {
    align_up_2m(addr)
}

/// Rounds up the given address to the nearest 1GB boundary.
pub fn round_up_1g(addr: usize) -> usize {
    (addr + 0x3FFFFFFF) & !0x3FFFFFFF
}
