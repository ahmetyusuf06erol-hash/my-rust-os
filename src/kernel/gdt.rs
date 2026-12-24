#[repr(C, packed)]
pub struct Gdtr {
    pub limit: u16,
    pub base: u64,
}

pub const KERNEL_CS: u16 = 0x08;
pub const KERNEL_DS: u16 = 0x10;
pub const USER32_CS: u16 = 0x1B;
pub const USER_DS: u16 = 0x23;
pub const USER64_CS: u16 = 0x2B;

pub struct GdtTable {
    pub entries: [u64; 6],
}

impl GdtTable {
    pub const fn default_aurora() -> Self {
        GdtTable {
            entries: [
                0, // Null descriptor
                0x00AF_9A00_0000_FFFF, // Kernel code 64-bit (DPL=0, L=1)
                0x00CF_9200_0000_FFFF, // Kernel data 64-bit (DPL=0)
                0x00CF_FA00_0000_FFFF, // User code 32-bit WoW64 compat (DPL=3, D=1)
                0x00CF_F200_0000_FFFF, // User data (DPL=3)
                0x00AF_FA00_0000_FFFF, // User code 64-bit (DPL=3, L=1)
            ],
        }
    }
}
