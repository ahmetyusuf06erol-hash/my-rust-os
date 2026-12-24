#[repr(C)]
#[derive(Copy, Clone)]
pub struct Wow64Context32 {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
    pub esi: u32,
    pub edi: u32,
    pub ebp: u32,
    pub esp: u32,
    pub eip: u32,
    pub eflags: u32,
}

pub const WOW64_CS: u16 = 0x1B;
pub const WOW64_DS: u16 = 0x23;

impl Wow64Context32 {
    pub const fn new(entry_eip: u32, stack_esp: u32) -> Self {
        Wow64Context32 {
            eax: 0,
            ebx: 0,
            ecx: 0,
            edx: 0,
            esi: 0,
            edi: 0,
            ebp: 0,
            esp: stack_esp,
            eip: entry_eip,
            eflags: 0x246,
        }
    }
}

pub fn is_valid_user32_addr(addr: u32) -> bool {
    addr >= 0x0001_0000 && addr < 0x7FFF_0000
}
