use core::ptr::read_volatile;
use core::ptr::write_volatile;

pub const LAPIC_DEFAULT_BASE: u64 = 0xFEE0_0000;
pub const REG_ID: u32 = 0x20;
pub const REG_VER: u32 = 0x30;
pub const REG_EOI: u32 = 0xB0;
pub const REG_SVR: u32 = 0xF0;

pub struct LocalApic {
    pub base: u64,
}

impl LocalApic {
    pub const fn new(base: u64) -> Self {
        LocalApic { base }
    }

    pub unsafe fn read_reg(&self, off: u32) -> u32 {
        read_volatile((self.base + off as u64) as *const u32)
    }

    pub unsafe fn write_reg(&self, off: u32, val: u32) {
        write_volatile((self.base + off as u64) as *mut u32, val)
    }
}
