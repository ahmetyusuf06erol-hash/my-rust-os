#[derive(Copy, Clone)]
pub struct RegEntry {
    pub used: bool,
    pub key: [u8; 32],
    pub key_len: usize,
    pub dword: u32,
}

pub struct RegistryHive {
    pub items: [RegEntry; 16],
}

impl RegistryHive {
    pub const fn new() -> Self {
        RegistryHive {
            items: [RegEntry {
                used: false,
                key: [0; 32],
                key_len: 0,
                dword: 0,
            }; 16],
        }
    }

    pub fn set_dword(&mut self, key: &str, val: u32) -> bool {
        let key_bytes = key.as_bytes();
        let key_len = key_bytes.len().min(32);
        for item in self.items.iter_mut() {
            if !item.used {
                item.used = true;
                item.key[..key_len].copy_from_slice(&key_bytes[..key_len]);
                item.key_len = key_len;
                item.dword = val;
                return true;
            }
        }
        false
    }

    pub fn get_dword(&self, key: &str) -> Option<u32> {
        let key_bytes = key.as_bytes();
        let key_len = key_bytes.len().min(32);
        for item in &self.items {
            if item.used && item.key_len == key_len && &item.key[..key_len] == key_bytes {
                return Some(item.dword);
            }
        }
        None
    }

    pub fn count(&self) -> usize {
        self.items.iter().filter(|item| item.used).count()
    }
}
