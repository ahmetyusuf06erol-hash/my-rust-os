/// Represents the VRAM model with total VRAM and used VRAM in MB.
pub struct VRAMModel {
    vram_mb: u32,
    used_mb: u32,
}

impl VRAMModel {
    /// Creates a new VRAM model with the specified total VRAM in MB.
    pub fn new(vram_mb: u32) -> Self {
        VRAMModel { vram_mb, used_mb: 0 }
    }

    /// Checks if the model can fit the specified amount of VRAM in MB.
    pub fn can_fit(&self, mb: u32) -> bool {
        self.used_mb + mb <= self.vram_mb
    }

    /// Calculates the amount of VRAM that needs to be evicted to fit the specified amount of VRAM in MB.
    pub fn need_evict_mb(&self, mb: u32) -> u32 {
        self.used_mb + mb - self.vram_mb
    }

    /// Allocates the specified amount of VRAM in MB if possible.
    pub fn allocate(&mut self, mb: u32) -> bool {
        if self.can_fit(mb) {
            self.used_mb += mb;
            true
        } else {
            false
        }
    }

    /// Evicts the specified amount of VRAM in MB.
    pub fn evict(&mut self, mb: u32) {
        self.used_mb -= mb;
    }
}
