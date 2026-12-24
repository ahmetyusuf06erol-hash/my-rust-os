pub const AMD_MM_INDEX: usize = 0x0000;
pub const AMD_MM_DATA: usize = 0x0004;
pub const AMD_GRBM_STATUS: usize = 0x8010;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum AmdArch {
    Gcn,
    Rdna1,
    Rdna2,
    Rdna3,
    Rdna4,
    Legacy,
}

pub const fn decode_amd_arch(device_id: u16) -> AmdArch {
    match device_id {
        0x7550..=0x759F => AmdArch::Rdna4,
        0x7440..=0x74FF => AmdArch::Rdna3,
        0x73A0..=0x73FF => AmdArch::Rdna2,
        0x7310..=0x736F => AmdArch::Rdna1,
        0x67DF | 0x687F => AmdArch::Gcn,
        _ => AmdArch::Legacy,
    }
}
