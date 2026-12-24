#[derive(Copy, Clone)]
pub struct Symlink {
    pub drive: u8,
    pub vol_id: u32,
    pub active: bool,
}

pub struct SymlinkTable {
    links: [Symlink; 8],
}

impl SymlinkTable {
    pub const fn new() -> Self {
        SymlinkTable {
            links: [Symlink { drive: 0, vol_id: 0, active: false }; 8],
        }
    }

    pub fn mount(&mut self, drive: u8, vol_id: u32) -> bool {
        for link in self.links.iter_mut() {
            if !link.active {
                *link = Symlink { drive, vol_id, active: true };
                return true;
            }
        }
        false
    }

    pub fn resolve(&self, drive: u8) -> Option<u32> {
        for link in self.links.iter() {
            if link.active && link.drive == drive {
                return Some(link.vol_id);
            }
        }
        None
    }
}
