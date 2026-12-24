#[derive(Copy, Clone)]
pub struct CacheSlot {
    pub valid: bool,
    pub lba: u64,
    pub age: u32,
    pub tag: u32,
}

pub struct SectorCache {
    slots: [CacheSlot; 8],
    tick: u32,
}

impl SectorCache {
    pub const fn new() -> Self {
        SectorCache {
            slots: [CacheSlot { valid: false, lba: 0, age: 0, tag: 0 }; 8],
            tick: 0,
        }
    }

    pub fn lookup(&mut self, lba: u64) -> Option<usize> {
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.valid && slot.lba == lba {
                self.tick += 1;
                self.slots[i].age = self.tick;
                return Some(i);
            }
        }
        None
    }

    pub fn insert(&mut self, lba: u64, tag: u32) -> usize {
        let mut oldest = 0;
        for (i, slot) in self.slots.iter().enumerate() {
            if !slot.valid || slot.age < self.slots[oldest].age {
                oldest = i;
            }
        }
        self.tick += 1;
        self.slots[oldest] = CacheSlot {
            valid: true,
            lba,
            age: self.tick,
            tag,
        };
        oldest
    }

    pub fn invalidate(&mut self, lba: u64) {
        for slot in self.slots.iter_mut() {
            if slot.valid && slot.lba == lba {
                slot.valid = false;
            }
        }
    }
}
