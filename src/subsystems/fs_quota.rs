/// Represents disk quota limits and usage.
pub struct DiskQuota {
    /// Current used disk space in MB.
    pub used_mb: u32,
    /// Soft limit for disk space in MB.
    pub soft_limit_mb: u32,
    /// Hard limit for disk space in MB.
    pub hard_limit_mb: u32,
}

impl DiskQuota {
    /// Creates a new `DiskQuota` with the given soft and hard limits.
    pub fn new(soft_limit_mb: u32, hard_limit_mb: u32) -> Self {
        DiskQuota {
            used_mb: 0,
            soft_limit_mb,
            hard_limit_mb,
        }
    }

    /// Checks if the disk quota can allocate the specified additional space.
    pub fn can_allocate(&self, additional_mb: u32) -> bool {
        self.used_mb + additional_mb <= self.hard_limit_mb
    }

    /// Allocates additional disk space if possible.
    pub fn allocate(&mut self, additional_mb: u32) -> Result<(), &'static str> {
        if self.can_allocate(additional_mb) {
            self.used_mb += additional_mb;
            Ok(())
        } else if self.used_mb + additional_mb <= self.soft_limit_mb {
            self.used_mb += additional_mb;
            Ok(())
        } else {
            Err("Disk quota exceeded")
        }
    }

    /// Frees up disk space.
    pub fn free(&mut self, released_mb: u32) {
        self.used_mb = self.used_mb.saturating_sub(released_mb);
    }
}
