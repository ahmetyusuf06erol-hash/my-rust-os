pub const PAGE_READONLY: u32 = 0x02;
pub const PAGE_READWRITE: u32 = 0x04;
pub const PAGE_EXECUTE_READ: u32 = 0x20;
pub const PAGE_EXECUTE_READWRITE: u32 = 0x40;

#[derive(Copy, Clone)]
pub struct VadRegion {
    pub base: u64,
    pub size: u64,
    pub protect: u32,
    pub in_use: bool,
}

pub struct VadTable {
    pub regions: [VadRegion; 32],
}

impl VadTable {
    pub const fn new() -> VadTable {
        VadTable {
            regions: [VadRegion {
                base: 0,
                size: 0,
                protect: 0,
                in_use: false,
            }; 32],
        }
    }

    pub fn insert(&mut self, base: u64, size: u64, protect: u32) -> bool {
        for region in self.regions.iter_mut() {
            if !region.in_use {
                region.base = base;
                region.size = size;
                region.protect = protect;
                region.in_use = true;
                return true;
            }
        }
        false
    }

    pub fn remove(&mut self, base: u64) -> bool {
        for region in self.regions.iter_mut() {
            if region.in_use && region.base == base {
                region.in_use = false;
                return true;
            }
        }
        false
    }

    pub fn total_bytes(&self) -> u64 {
        self.regions
            .iter()
            .filter(|r| r.in_use)
            .map(|r| r.size)
            .sum()
    }
}
