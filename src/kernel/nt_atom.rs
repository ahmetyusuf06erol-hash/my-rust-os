#[derive(Copy, Clone)]
pub struct AtomEntry {
    pub used: bool,
    pub id: u16,
    pub hash: u32,
}

pub struct AtomTable {
    entries: [AtomEntry; 16],
    next_id: u16,
}

impl AtomTable {
    pub const fn new() -> Self {
        AtomTable {
            entries: [AtomEntry { used: false, id: 0, hash: 0 }; 16],
            next_id: 0xC000,
        }
    }

    pub fn add_atom(&mut self, name: &str) -> u16 {
        let hash = self.fnv1a_hash(name);
        for entry in &mut self.entries {
            if entry.hash == hash && entry.used {
                return entry.id;
            }
        }
        if self.next_id >= 0xFFFF {
            return 0;
        }
        let id = self.next_id;
        self.next_id += 1;
        for entry in &mut self.entries {
            if !entry.used {
                entry.used = true;
                entry.id = id;
                entry.hash = hash;
                return id;
            }
        }
        0
    }

    pub fn find_atom(&self, name: &str) -> Option<u16> {
        let hash = self.fnv1a_hash(name);
        for entry in &self.entries {
            if entry.hash == hash && entry.used {
                return Some(entry.id);
            }
        }
        None
    }

    fn fnv1a_hash(&self, name: &str) -> u32 {
        let mut hash = 0x811c9dc5;
        for byte in name.bytes() {
            hash ^= byte as u32;
            hash = hash.wrapping_mul(0x01000193);
        }
        hash
    }
}
