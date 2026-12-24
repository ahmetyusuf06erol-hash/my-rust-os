pub const INTEL_GTT_BASE_OFFSET: usize = 0x800000;
pub const INTEL_RCS0_RING_HEAD: usize = 0x02034;
pub const INTEL_RCS0_RING_TAIL: usize = 0x02030;

#[derive(Copy, Clone)]
pub struct IntelGpuInfo {
    pub device_id: u16,
    pub bar0: u64,
    pub bar2_vram: u64,
}

impl IntelGpuInfo {
    pub const fn empty() -> Self {
        IntelGpuInfo {
            device_id: 0,
            bar0: 0,
            bar2_vram: 0,
        }
    }
}
