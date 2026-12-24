pub const VRING_DESC_F_NEXT: u16 = 0x0001;
pub const VRING_DESC_F_WRITE: u16 = 0x0002;
pub const VRING_DESC_F_INDIRECT: u16 = 0x0004;

pub const VRING_RING_WRAP: usize = 1024;

pub struct VirtioQueue {
    descriptors: &'static mut [VirtioDesc],
    avail: &'static mut VirtioAvail,
    used: &'static mut VirtioUsed,
}

impl VirtioQueue {
    /// Initialize a VirtioQueue with the given descriptors, available ring, and used ring.
    pub fn new(descriptors: &'static mut [VirtioDesc], avail: &'static mut VirtioAvail, used: &'static mut VirtioUsed) -> Self {
        VirtioQueue { descriptors, avail, used }
    }

    /// Add a descriptor to the available ring.
    pub fn add_desc(&mut self, desc_idx: u16) {
        self.avail.ring[self.avail.idx as usize % VRING_RING_WRAP] = desc_idx;
        self.avail.idx += 1;
    }

    /// Get the next available descriptor index.
    pub fn next_desc_idx(&self) -> u16 {
        self.avail.idx
    }

    /// Get a descriptor by index.
    pub fn get_desc(&self, idx: usize) -> Option<&VirtioDesc> {
        self.descriptors.get(idx)
    }

    /// Get a used element by index.
    pub fn get_used_elem(&self, idx: usize) -> Option<&VirtioUsedElem> {
        self.used.ring.get(idx)
    }
}

pub struct VirtioDesc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

pub struct VirtioAvail {
    flags: u16,
    idx: u16,
    ring: [u16; VRING_RING_WRAP],
}

pub struct VirtioUsed {
    flags: u16,
    idx: u16,
    ring: [VirtioUsedElem; VRING_RING_WRAP],
}

pub struct VirtioUsedElem {
    id: u32,
    len: u32,
}
