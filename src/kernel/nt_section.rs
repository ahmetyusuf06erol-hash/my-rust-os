#[derive(Copy, Clone)]
pub struct SectionObj {
    pub used: bool,
    pub id: u32,
    pub base: u64,
    pub size: usize,
    pub writable: bool,
}

pub struct SectionTable {
    items: [SectionObj; 16],
    next_id: u32,
}

impl SectionTable {
    pub const fn new() -> Self {
        SectionTable {
            items: [SectionObj { used: false, id: 0, base: 0, size: 0, writable: false }; 16],
            next_id: 1,
        }
    }

    pub fn create(&mut self, base: u64, size: usize, writable: bool) -> Option<u32> {
        for item in self.items.iter_mut() {
            if !item.used {
                item.used = true;
                item.id = self.next_id;
                item.base = base;
                item.size = size;
                item.writable = writable;
                self.next_id += 1;
                return Some(item.id);
            }
        }
        None
    }

    pub fn get(&self, id: u32) -> Option<SectionObj> {
        self.items.iter().find(|item| item.id == id && item.used).cloned()
    }

    pub fn close(&mut self, id: u32) -> bool {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id && item.used) {
            item.used = false;
            true
        } else {
            false
        }
    }
}
