#[derive(Copy, Clone)]
pub struct Fiber {
    pub id: u32,
    pub rsp: u64,
    pub rip: u64,
    pub active: bool,
}

pub struct FiberTable {
    items: [Fiber; 8],
}

impl FiberTable {
    pub const fn new() -> Self {
        FiberTable {
            items: [Fiber { id: 0, rsp: 0, rip: 0, active: false }; 8],
        }
    }

    pub fn create(&mut self, rip: u64, rsp: u64) -> Option<u32> {
        for (i, item) in self.items.iter_mut().enumerate() {
            if !item.active {
                item.id = i as u32;
                item.rsp = rsp;
                item.rip = rip;
                item.active = true;
                return Some(item.id);
            }
        }
        None
    }
}
