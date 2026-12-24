/// Maps a Logical Block Address (LBA) to a physical block in a RAID 0 configuration.
///
/// # Arguments
///
/// * `lba` - The Logical Block Address to map.
/// * `stripe_sectors` - The number of sectors per stripe.
/// * `disks` - The number of disks in the RAID array.
///
/// # Returns
///
/// A tuple containing the disk index and the sector index within that disk.
///
/// # Safety
///
/// This function assumes that `stripe_sectors` and `disks` are non-zero and that `lba` is within the valid range.
pub fn raid0_map(lba: u64, stripe_sectors: usize, disks: usize) -> (usize, u64) {
    let stripe_index = (lba / stripe_sectors as u64) % disks as u64;
    let sector_index = lba % stripe_sectors as u64;
    (stripe_index as usize, sector_index)
}

/// Calculates the total number of sectors in a RAID 0 configuration.
///
/// # Arguments
///
/// * `stripe_sectors` - The number of sectors per stripe.
/// * `disks` - The number of disks in the RAID array.
///
/// # Returns
///
/// The total number of sectors in the RAID 0 configuration.
///
/// # Safety
///
/// This function assumes that `stripe_sectors` and `disks` are non-zero.
pub fn raid0_total_sectors(stripe_sectors: usize, disks: usize) -> u64 {
    stripe_sectors as u64 * disks as u64
}

/// Calculates the LBA of a given sector in a RAID 0 configuration.
///
/// # Arguments
///
/// * `disk_index` - The index of the disk containing the sector.
/// * `sector_index` - The index of the sector within the disk.
/// * `stripe_sectors` - The number of sectors per stripe.
/// * `disks` - The number of disks in the RAID array.
///
/// # Returns
///
/// The LBA of the given sector.
///
/// # Safety
///
/// This function assumes that `disk_index` is within the valid range and that `stripe_sectors` and `disks` are non-zero.
pub fn raid0_lba(disk_index: usize, sector_index: u64, stripe_sectors: usize, disks: usize) -> u64 {
    let stripe_index = disk_index as u64 % disks as u64;
    stripe_index * stripe_sectors as u64 + sector_index
}
