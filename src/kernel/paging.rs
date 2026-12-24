#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct PageTableEntry(pub u64);

pub const PRESENT: u64 = 1;
pub const WRITABLE: u64 = 2;
pub const USER: u64 = 4;
pub const NO_EXECUTE: u64 = 1 << 63;

impl PageTableEntry {
    pub fn new(phys: u64, flags: u64) -> Self {
        PageTableEntry(phys | flags)
    }

    pub fn addr(&self) -> u64 {
        self.0 & 0x000F_FFFF_FFFF_F000
    }

    pub fn is_present(&self) -> bool {
        self.0 & PRESENT != 0
    }
}

pub const fn vaddr_indices(vaddr: u64) -> (usize, usize, usize, usize) {
    let pml4 = (vaddr >> 39) as usize & 0x1FF;
    let pdpt = (vaddr >> 30) as usize & 0x1FF;
    let pd = (vaddr >> 21) as usize & 0x1FF;
    let pt = (vaddr >> 12) as usize & 0x1FF;
    (pml4, pdpt, pd, pt)
}
