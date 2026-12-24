pub struct AgentMem {
    keys: [u64; 8],
    vals: [u64; 8],
    used: [bool; 8],
}

impl AgentMem {
    /// Creates a new instance of AgentMem with all entries unused.
    pub const fn new() -> Self {
        AgentMem {
            keys: [0; 8],
            vals: [0; 8],
            used: [false; 8],
        }
    }

    /// Sets the value for a given key if it is not already used.
    /// Returns true if the key was set, false otherwise.
    pub fn set(&mut self, k: u64, v: u64) -> bool {
        for i in 0..8 {
            if !self.used[i] {
                self.keys[i] = k;
                self.vals[i] = v;
                self.used[i] = true;
                return true;
            }
        }
        false
    }

    /// Retrieves the value for a given key if it is used.
    /// Returns Some(value) if the key is found, None otherwise.
    pub fn get(&self, k: u64) -> Option<u64> {
        for i in 0..8 {
            if self.used[i] && self.keys[i] == k {
                return Some(self.vals[i]);
            }
        }
        None
    }

    /// Clears the entry for a given key if it is used.
    /// Returns true if the key was cleared, false otherwise.
    pub fn clear(&mut self, k: u64) -> bool {
        for i in 0..8 {
            if self.used[i] && self.keys[i] == k {
                self.keys[i] = 0;
                self.vals[i] = 0;
                self.used[i] = false;
                return true;
            }
        }
        false
    }

    /// Checks if a key is currently used.
    /// Returns true if the key is used, false otherwise.
    pub fn is_used(&self, k: u64) -> bool {
        for i in 0..8 {
            if self.used[i] && self.keys[i] == k {
                return true;
            }
        }
        false
    }
}
