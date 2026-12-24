#[derive(Copy, Clone)]
pub struct WmiSystemInfo {
    pub cpu_cores: u16,
    pub ram_mb: u32,
    pub os_build: u32,
}

impl WmiSystemInfo {
    pub const fn aurora_default() -> Self {
        WmiSystemInfo {
            cpu_cores: 4,
            ram_mb: 8192,
            os_build: 19041,
        }
    }
}
