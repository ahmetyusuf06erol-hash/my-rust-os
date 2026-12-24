#[derive(Copy, Clone)]
pub struct ModuleEntry {
    pub used: bool,
    pub name: [u8; 24],
    pub name_len: usize,
    pub base: u64,
    pub size: usize,
}

pub struct ModuleTable {
    pub mods: [ModuleEntry; 16],
}

impl ModuleTable {
    pub const fn new() -> Self {
        ModuleTable {
            mods: [
                ModuleEntry {
                    used: false,
                    name: [0; 24],
                    name_len: 0,
                    base: 0,
                    size: 0,
                };
                16
            ],
        }
    }

    pub fn register(&mut self, name: &str, base: u64, size: usize) -> bool {
        if name.len() > 24 {
            return false;
        }
        for entry in self.mods.iter_mut() {
            if !entry.used {
                entry.used = true;
                entry.name[..name.len()].copy_from_slice(name.as_bytes());
                entry.name_len = name.len();
                entry.base = base;
                entry.size = size;
                return true;
            }
        }
        false
    }

    pub fn find_base(&self, name: &str) -> Option<u64> {
        for entry in self.mods.iter() {
            if entry.used && entry.name[..entry.name_len].eq_ignore_ascii_case(name.as_bytes()) {
                return Some(entry.base);
            }
        }
        None
    }

    pub fn count(&self) -> usize {
        self.mods.iter().filter(|entry| entry.used).count()
    }
}
