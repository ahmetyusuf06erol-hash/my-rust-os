const SECTOR_SIZE: usize = 512;

/// Represents a partition on a storage device.
pub struct Partition {
    /// Logical Block Address of the partition's start.
    start_lba: usize,
    /// Number of sectors in the partition.
    sector_count: usize,
}

impl Partition {
    /// Creates a new partition with the given start LBA and sector count.
    pub fn new(start_lba: usize, sector_count: usize) -> Self {
        Partition { start_lba, sector_count }
    }

    /// Translates a logical block address within the partition to an absolute LBA.
    /// Returns `None` if the LBA is out of bounds.
    pub fn translate_lba(&self, lba: usize) -> Option<usize> {
        if lba < self.sector_count {
            Some(self.start_lba + lba)
        } else {
            None
        }
    }

    /// Returns the total size of the partition in bytes.
    pub fn size_in_bytes(&self) -> usize {
        self.sector_count * SECTOR_SIZE
    }

    /// Checks if the given absolute LBA is within the partition.
    pub fn contains_lba(&self, abs_lba: usize) -> bool {
        abs_lba >= self.start_lba && abs_lba < self.start_lba + self.sector_count
    }
}

fn main() {
    let partition = Partition::new(1024, 2048);
    let translated_lba = partition.translate_lba(512);
    // println!("{:?}", translated_lba); // Some(1536)
    let partition_size = partition.size_in_bytes();
    // println!("Partition size: {} bytes", partition_size); // 1048576 bytes
    let contains_lba = partition.contains_lba(1536);
    // println!("Contains LBA 1536: {}", contains_lba); // true
}
