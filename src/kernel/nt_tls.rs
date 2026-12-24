pub const TLS_OUT_OF_INDEXES: u32 = 0xFFFF_FFFF;

pub struct TlsTable {
    used: [bool; 64],
    values: [u64; 64],
}

impl TlsTable {
    pub const fn new() -> Self {
        TlsTable {
            used: [false; 64],
            values: [0; 64],
        }
    }

    pub fn tls_alloc(&mut self) -> u32 {
        for (i, &used) in self.used.iter().enumerate() {
            if !used {
                self.used[i] = true;
                return i as u32;
            }
        }
        TLS_OUT_OF_INDEXES
    }

    pub fn tls_set(&mut self, idx: u32, val: u64) -> bool {
        if idx < 64 && self.used[idx as usize] {
            self.values[idx as usize] = val;
            true
        } else {
            false
        }
    }

    pub fn tls_get(&self, idx: u32) -> u64 {
        if idx < 64 && self.used[idx as usize] {
            self.values[idx as usize]
        } else {
            0
        }
    }

    pub fn tls_free(&mut self, idx: u32) -> bool {
        if idx < 64 && self.used[idx as usize] {
            self.used[idx as usize] = false;
            true
        } else {
            false
        }
    }
}
