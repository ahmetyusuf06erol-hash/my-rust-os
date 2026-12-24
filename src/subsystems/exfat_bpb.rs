const EXFAT_MAGIC: &[u8; 8] = b"EXFAT   ";

pub struct BootSector {
    sector_shift: u8,
    cluster_shift: u8,
    fat_offset: u32,
}

impl BootSector {
    /// Creates a new `BootSector` from the given data.
    pub fn new(data: &[u8]) -> Option<Self> {
        if data.len() < 512 {
            return None;
        }

        if &data[3..11] != EXFAT_MAGIC {
            return None;
        }

        let sector_shift = data[11];
        let cluster_shift = data[12];
        let fat_offset = u32::from_le_bytes([data[13], data[14], data[15], data[16]]);

        Some(BootSector {
            sector_shift,
            cluster_shift,
            fat_offset,
        })
    }

    /// Returns the sector shift value.
    pub fn sector_shift(&self) -> u8 {
        self.sector_shift
    }

    /// Returns the cluster shift value.
    pub fn cluster_shift(&self) -> u8 {
        self.cluster_shift
    }

    /// Returns the FAT offset.
    pub fn fat_offset(&self) -> u32 {
        self.fat_offset
    }
}
