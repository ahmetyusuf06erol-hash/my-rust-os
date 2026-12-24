#[derive(Copy, Clone)]
pub struct DpcItem {
    pub used: bool,
    pub priority: u8,
    pub handler: u64,
}

pub struct DpcQueue {
    items: [DpcItem; 8],
}

impl DpcQueue {
    pub const fn new() -> Self {
        DpcQueue {
            items: [DpcItem { used: false, priority: 0, handler: 0 }; 8],
        }
    }

    pub fn insert(&mut self, priority: u8, handler: u64) -> bool {
        for item in self.items.iter_mut() {
            if !item.used {
                *item = DpcItem { used: true, priority, handler };
                return true;
            }
        }
        false
    }

    pub fn pop_highest(&mut self) -> Option<DpcItem> {
        let mut highest_priority = 255;
        let mut highest_index = None;

        for (i, item) in self.items.iter().enumerate() {
            if item.used && item.priority < highest_priority {
                highest_priority = item.priority;
                highest_index = Some(i);
            }
        }

        highest_index.map(|i| {
            let item = self.items[i];
            self.items[i].used = false;
            item
        })
    }
}
