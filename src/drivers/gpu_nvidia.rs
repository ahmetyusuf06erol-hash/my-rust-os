pub const NV_PMC_BOOT_0: usize = 0x000000;
pub const NV_PBUS_PCI_NV_0: usize = 0x001800;
pub const NV_PFB_CSTATUS: usize = 0x10020C;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum NvArch {
    Turing,
    Ampere,
    Ada,
    Blackwell,
    Legacy,
}

pub const fn decode_nv_arch(device_id: u16) -> NvArch {
    match device_id {
        0x2B00..=0x2CFF => NvArch::Blackwell,
        0x2680..=0x28FF => NvArch::Ada,
        0x2200..=0x25FF => NvArch::Ampere, // includes RTX 3060 Ti (0x2486/0x2489)
        0x1E00..=0x21FF => NvArch::Turing,
        _ => NvArch::Legacy,
    }
}
