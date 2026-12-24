use core::sync::atomic::{AtomicUsize, Ordering};

/// Represents resource limits for a cgroup.
pub struct ResourceQuota {
    cpu_quota_pct: AtomicUsize,
    mem_limit_mb: AtomicUsize,
    cur_mem_mb: AtomicUsize,
}

impl ResourceQuota {
    /// Creates a new `ResourceQuota` with the given CPU quota percentage and memory limit in MB.
    pub const fn new(cpu_quota_pct: usize, mem_limit_mb: usize) -> Self {
        ResourceQuota {
            cpu_quota_pct: AtomicUsize::new(cpu_quota_pct),
            mem_limit_mb: AtomicUsize::new(mem_limit_mb),
            cur_mem_mb: AtomicUsize::new(0),
        }
    }

    /// Sets the CPU quota percentage.
    pub fn set_cpu_quota_pct(&self, cpu_quota_pct: usize) {
        self.cpu_quota_pct.store(cpu_quota_pct, Ordering::Relaxed);
    }

    /// Sets the memory limit in MB.
    pub fn set_mem_limit_mb(&self, mem_limit_mb: usize) {
        self.mem_limit_mb.store(mem_limit_mb, Ordering::Relaxed);
    }

    /// Updates the current memory usage in MB.
    pub fn update_cur_mem_mb(&self, cur_mem_mb: usize) {
        self.cur_mem_mb.store(cur_mem_mb, Ordering::Relaxed);
    }

    /// Checks if the current memory usage is within the set limits.
    pub fn within_limits(&self) -> bool {
        let mem_limit_mb = self.mem_limit_mb.load(Ordering::Relaxed);
        let cur_mem_mb = self.cur_mem_mb.load(Ordering::Relaxed);
        cur_mem_mb <= mem_limit_mb
    }
}

/// Helper method to create a new `ResourceQuota` with default values.
pub fn create_default_quota() -> ResourceQuota {
    ResourceQuota::new(100, 2048)
}

/// Helper method to check if the CPU quota is within the valid range (0-100).
pub fn is_valid_cpu_quota(cpu_quota_pct: usize) -> bool {
    cpu_quota_pct <= 100
}
