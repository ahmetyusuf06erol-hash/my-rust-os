pub const fn make_hda_verb(codec: u8, node: u8, verb: u16, payload: u8) -> u32 {
    ((codec as u32 & 0xF) << 28) | ((node as u32) << 20) | ((verb as u32 & 0xFFF) << 8) | (payload as u32)
}
