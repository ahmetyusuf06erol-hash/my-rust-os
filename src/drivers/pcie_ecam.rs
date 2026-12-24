pub const fn ecam_addr(base: u64, bus: u8, dev: u8, func: u8, offset: u16) -> u64 {
    base + ((bus as u64) << 20) + ((dev as u64) << 15) + ((func as u64) << 12) + (offset as u64 & 0xFFF)
}

pub const fn is_valid_vendor(v: u16) -> bool {
    v != 0 && v != 0xFFFF
}
