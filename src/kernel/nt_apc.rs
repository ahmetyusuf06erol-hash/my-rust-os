#[derive(Copy, Clone)]
pub struct ApcEntry {
    pub used: bool,
    pub func_addr: u64,
    pub arg: u64,
}

pub struct ApcQueue {
    items: [ApcEntry; 8],
}

impl ApcQueue {
    pub const fn new() -> Self {
        ApcQueue {
            items: [ApcEntry { used: false, func_addr: 0, arg: 0 }; 8],
        }
    }

    pub fn enqueue(&mut self, func_addr: u64, arg: u64) -> bool {
        for item in self.items.iter_mut() {
            if !item.used {
                *item = ApcEntry { used: true, func_addr, arg };
                return true;
            }
        }
        false
    }

    pub fn dequeue(&mut self) -> Option<ApcEntry> {
        for item in self.items.iter_mut() {
            if item.used {
                let entry = *item;
                item.used = false;
                return Some(entry);
            }
        }
        None
    }
}
