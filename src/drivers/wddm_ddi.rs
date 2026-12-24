pub const WDDM_VER_2_0: u32 = 0x2000;
pub const WDDM_VER_3_0: u32 = 0x3000;

#[derive(Copy, Clone)]
pub struct WddmAdapter {
    pub vendor_id: u16,
    pub device_id: u16,
    pub vram_mb: u32,
    pub wddm_ver: u32,
}

impl WddmAdapter {
    pub const fn new(vendor_id: u16, device_id: u16, vram_mb: u32) -> Self {
        WddmAdapter {
            vendor_id,
            device_id,
            vram_mb,
            wddm_ver: WDDM_VER_2_0,
        }
    }
}
