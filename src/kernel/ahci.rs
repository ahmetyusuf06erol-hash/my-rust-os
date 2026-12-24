pub const PCI_CLASS_STORAGE: u8 = 0x01;
pub const AHCI_SIG_SATA: u32 = 0x0000_0101;
pub const AHCI_SIG_ATAPI: u32 = 0xEB14_0101;

#[repr(C)]
pub struct HbaPort {
    pub clb: u32,
    pub clbu: u32,
    pub fb: u32,
    pub fbu: u32,
    pub is: u32,
    pub ie: u32,
    pub cmd: u32,
    pub rsv0: u32,
    pub tfd: u32,
    pub sig: u32,
    pub ssts: u32,
}

pub fn count_active_ports(pi_bitmap: u32) -> u32 {
    pi_bitmap.count_ones()
}
