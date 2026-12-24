#[derive(Copy, Clone, PartialEq, Eq)]
pub enum HandleKind {
    Free,
    File,
    Process,
    Thread,
    Window,
    Event,
}

#[derive(Copy, Clone)]
pub struct HandleEntry {
    pub kind: HandleKind,
    pub object_id: u64,
    pub access_mask: u32,
}

pub struct HandleTable {
    pub entries: [HandleEntry; 64],
}

impl HandleTable {
    pub const fn new() -> Self {
        HandleTable {
            entries: [HandleEntry {
                kind: HandleKind::Free,
                object_id: 0,
                access_mask: 0,
            }; 64],
        }
    }

    pub fn alloc(&mut self, kind: HandleKind, object_id: u64, access_mask: u32) -> Option<u64> {
        for (idx, entry) in self.entries.iter_mut().enumerate() {
            if entry.kind == HandleKind::Free {
                entry.kind = kind;
                entry.object_id = object_id;
                entry.access_mask = access_mask;
                return Some((idx as u64 + 1) * 4);
            }
        }
        None
    }

    pub fn get(&self, handle: u64) -> Option<HandleEntry> {
        if handle % 4 != 0 {
            return None;
        }
        let idx = (handle / 4) as usize;
        if idx < self.entries.len() {
            return Some(self.entries[idx]);
        }
        None
    }

    pub fn close(&mut self, handle: u64) -> bool {
        if handle % 4 != 0 {
            return false;
        }
        let idx = (handle / 4) as usize;
        if idx < self.entries.len() {
            self.entries[idx].kind = HandleKind::Free;
            self.entries[idx].object_id = 0;
            self.entries[idx].access_mask = 0;
            return true;
        }
        false
    }
}
