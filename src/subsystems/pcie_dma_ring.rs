#[repr(C)]
pub struct PcieDmaRingDescriptor {
    /// Low 64 bits of the DMA address
    addr_lo: u64,
    /// High 64 bits of the DMA address
    addr_hi: u64,
    /// Length of the DMA transfer
    len: u32,
    /// Flags for the descriptor
    flags: u32,
    /// Indicates if this is the end of a packet
    is_eop: bool,
}

impl PcieDmaRingDescriptor {
    /// Creates a new DMA descriptor with the given parameters
    pub fn new(addr_lo: u64, addr_hi: u64, len: u32, flags: u32, is_eop: bool) -> Self {
        PcieDmaRingDescriptor {
            addr_lo,
            addr_hi,
            len,
            flags,
            is_eop,
        }
    }

    /// Sets the DMA address
    pub fn set_addr(&mut self, addr_lo: u64, addr_hi: u64) {
        self.addr_lo = addr_lo;
        self.addr_hi = addr_hi;
    }

    /// Sets the length of the DMA transfer
    pub fn set_len(&mut self, len: u32) {
        self.len = len;
    }

    /// Sets the flags for the descriptor
    pub fn set_flags(&mut self, flags: u32) {
        self.flags = flags;
    }
}
