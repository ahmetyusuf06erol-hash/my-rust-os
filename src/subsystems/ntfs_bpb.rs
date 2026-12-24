const BPB_MAGIC: &[u8; 8] = b"NTFS    ";

pub struct BPB {
    bytes_per_sector: u16,
    sectors_per_cluster: u8,
    mft_cluster: u64,
}

impl BPB {
    /// Parses the boot sector parameters from the given data.
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 56 || &data[3..11] != BPB_MAGIC {
            return None;
        }

        let bytes_per_sector = u16::from_le_bytes([data[11], data[12]]);
        let sectors_per_cluster = data[13];
        let mft_cluster = u64::from_le_bytes([
            data[48], data[49], data[50], data[51], data[52], data[53], data[54], data[55],
        ]);

        Some(BPB {
            bytes_per_sector,
            sectors_per_cluster,
            mft_cluster,
        })
    }

    /// Returns the size of a cluster in bytes.
    pub fn cluster_size(&self) -> u64 {
        self.bytes_per_sector as u64 * self.sectors_per_cluster as u64
    }

    /// Returns the number of sectors per cluster.
    pub fn sectors_per_cluster(&self) -> u8 {
        self.sectors_per_cluster
    }

    /// Returns the MFT cluster number.
    pub fn mft_cluster(&self) -> u64 {
        self.mft_cluster
    }
}
