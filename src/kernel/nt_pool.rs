#[derive(Copy, Clone)]
pub struct PoolEntry {
    pub used: bool,
    pub tag: u32,
    pub size: usize,
}

pub struct PoolTracker {
    entries: [PoolEntry; 16],
}

impl PoolTracker {
    pub const fn new() -> Self {
        PoolTracker {
            entries: [PoolEntry { used: false, tag: 0, size: 0 }; 16],
        }
    }

    pub fn record_alloc(&mut self, tag: u32, size: usize) -> bool {
        for entry in self.entries.iter_mut() {
            if !entry.used {
                entry.used = true;
                entry.tag = tag;
                entry.size = size;
                return true;
            }
        }
        false
    }

    pub fn total_bytes(&self) -> usize {
        self.entries.iter().filter(|e| e.used).map(|e| e.size).sum()
    }
}
