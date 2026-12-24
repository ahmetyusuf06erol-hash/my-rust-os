#[repr(C)]
pub struct BitLockerHeader {
    pub locked: u8,
    pub sector_size: u32,
    pub key_slot: u8,
    pub unlock_state: u8,
}

impl BitLockerHeader {
    /// Returns true if the volume is locked.
    pub fn is_locked(&self) -> bool {
        self.locked != 0
    }

    /// Returns the sector size of the volume.
    pub fn sector_size(&self) -> u32 {
        self.sector_size
    }
}
