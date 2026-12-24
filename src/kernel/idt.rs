#[repr(C)]
#[derive(Copy, Clone)]
pub struct IdtEntry {
    pub offset_low: u16,
    pub selector: u16,
    pub ist: u8,
    pub type_attr: u8,
    pub offset_mid: u16,
    pub offset_high: u32,
    pub zero: u32,
}

#[repr(C, packed)]
pub struct Idtr {
    pub limit: u16,
    pub base: u64,
}

pub struct IdtTable {
    pub entries: [IdtEntry; 256],
}

impl IdtTable {
    pub const fn new() -> Self {
        IdtTable {
            entries: [IdtEntry {
                offset_low: 0,
                selector: 0,
                ist: 0,
                type_attr: 0,
                offset_mid: 0,
                offset_high: 0,
                zero: 0,
            }; 256],
        }
    }

    pub fn set_handler(&mut self, vec: u8, addr: u64, selector: u16) {
        let entry = &mut self.entries[vec as usize];
        entry.offset_low = addr as u16;
        entry.selector = selector;
        entry.ist = 0; // Interrupt stack table index, set to 0 for simplicity
        entry.type_attr = 0x8E; // 0x8E for interrupt gate, DPL=0
        entry.offset_mid = (addr >> 16) as u16;
        entry.offset_high = (addr >> 32) as u32;
        entry.zero = 0;
    }
}
