pub const MOD_ALT: u32 = 1;
pub const MOD_CONTROL: u32 = 2;
pub const MOD_SHIFT: u32 = 4;

#[derive(Copy, Clone)]
pub struct HotKey {
    pub used: bool,
    pub id: u32,
    pub mods: u32,
    pub vk: u16,
}

pub struct HotKeyTable {
    keys: [HotKey; 8],
}

impl HotKeyTable {
    pub const fn new() -> Self {
        HotKeyTable {
            keys: [HotKey { used: false, id: 0, mods: 0, vk: 0 }; 8],
        }
    }

    pub fn register(&mut self, id: u32, mods: u32, vk: u16) -> bool {
        for key in self.keys.iter_mut() {
            if !key.used {
                *key = HotKey { used: true, id, mods, vk };
                return true;
            }
        }
        false
    }

    pub fn match_key(&self, mods: u32, vk: u16) -> Option<u32> {
        for key in self.keys.iter() {
            if key.used && key.mods == mods && key.vk == vk {
                return Some(key.id);
            }
        }
        None
    }
}
