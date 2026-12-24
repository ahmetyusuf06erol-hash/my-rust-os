#[derive(Copy, Clone)]
pub struct VramAlloc {
    pub used: bool,
    pub offset: u64,
    pub size: u64,
}

pub struct VramManager {
    allocs: [VramAlloc; 16],
    total: u64,
    cursor: u64,
}

impl VramManager {
    pub const fn new(total_bytes: u64) -> Self {
        VramManager {
            allocs: [VramAlloc { used: false, offset: 0, size: 0 }; 16],
            total: total_bytes,
            cursor: 0,
        }
    }

    pub fn alloc(&mut self, size: u64) -> Option<u64> {
        for alloc in self.allocs.iter_mut() {
            if !alloc.used && alloc.size >= size {
                alloc.used = true;
                alloc.offset = self.cursor;
                alloc.size = size;
                self.cursor += size;
                return Some(alloc.offset);
            }
        }
        None
    }

    pub fn used_bytes(&self) -> u64 {
        self.allocs.iter().filter(|a| a.used).map(|a| a.size).sum()
    }
}
