#[derive(Copy, Clone)]
pub struct WinFileSlot {
    pub used: bool,
    pub handle: u64,
    pub size: u32,
    pub pos: u32,
}

pub struct WinFileTable {
    slots: [WinFileSlot; 8],
    next_h: u64,
}

impl WinFileTable {
    pub const fn new() -> Self {
        WinFileTable {
            slots: [WinFileSlot { used: false, handle: 0, size: 0, pos: 0 }; 8],
            next_h: 0x100,
        }
    }

    pub fn open(&mut self, size: u32) -> u64 {
        for slot in self.slots.iter_mut() {
            if !slot.used {
                slot.used = true;
                slot.handle = self.next_h;
                slot.size = size;
                slot.pos = 0;
                self.next_h += 1;
                return slot.handle;
            }
        }
        0
    }

    pub fn close(&mut self, h: u64) -> bool {
        for slot in self.slots.iter_mut() {
            if slot.used && slot.handle == h {
                slot.used = false;
                return true;
            }
        }
        false
    }

    pub fn get_size(&self, h: u64) -> u32 {
        for slot in self.slots.iter() {
            if slot.used && slot.handle == h {
                return slot.size;
            }
        }
        0
    }
}
