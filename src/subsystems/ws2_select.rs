use core::mem::size_of;

const FD_SETSIZE: usize = 64;

/// Represents a set of file descriptors.
pub struct FDSet {
    bits: [u64; FD_SETSIZE / size_of::<u64>()],
}

impl FDSet {
    /// Creates a new, empty FDSet.
    pub fn new() -> Self {
        FDSet { bits: [0; FD_SETSIZE / size_of::<u64>()] }
    }

    /// Clears all file descriptors in the set.
    pub fn fd_zero(&mut self) {
        self.bits.fill(0);
    }

    /// Adds a file descriptor to the set.
    pub fn fd_set(&mut self, fd: usize) {
        if fd < FD_SETSIZE {
            self.bits[fd / size_of::<u64>()] |= 1 << (fd % size_of::<u64>());
        }
    }

    /// Removes a file descriptor from the set.
    pub fn fd_clr(&mut self, fd: usize) {
        if fd < FD_SETSIZE {
            self.bits[fd / size_of::<u64>()] &= !(1 << (fd % size_of::<u64>()));
        }
    }

    /// Checks if a file descriptor is in the set.
    pub fn fd_isset(&self, fd: usize) -> bool {
        if fd < FD_SETSIZE {
            self.bits[fd / size_of::<u64>()] & (1 << (fd % size_of::<u64>())) != 0
        } else {
            false
        }
    }

    /// Counts the number of file descriptors in the set.
    pub fn fd_count(&self) -> usize {
        self.bits.iter().map(|&x| x.count_ones() as usize).sum()
    }

    /// Adds multiple file descriptors to the set.
    pub fn fd_set_multiple(&mut self, fds: &[usize]) {
        for &fd in fds {
            self.fd_set(fd);
        }
    }

    /// Removes multiple file descriptors from the set.
    pub fn fd_clr_multiple(&mut self, fds: &[usize]) {
        for &fd in fds {
            self.fd_clr(fd);
        }
    }
}
