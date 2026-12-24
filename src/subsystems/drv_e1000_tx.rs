pub struct TxDescriptorRing {
    tail: usize,
    head: usize,
    size: usize,
    descriptors: *mut Descriptor,
}

impl TxDescriptorRing {
    /// Creates a new transmit descriptor ring with the given size and descriptor buffer.
    pub fn new(size: usize, descriptors: *mut Descriptor) -> Self {
        TxDescriptorRing {
            tail: 0,
            head: 0,
            size,
            descriptors,
        }
    }

    /// Checks if the transmit descriptor ring can accept a new packet.
    pub fn can_send(&self) -> bool {
        (self.head + 1) % self.size != self.tail
    }

    /// Pushes a descriptor into the transmit descriptor ring.
    pub fn push(&mut self, descriptor: Descriptor) {
        unsafe {
            (*self.descriptors.add(self.tail)).set(descriptor);
            self.tail = (self.tail + 1) % self.size;
        }
    }
}

#[repr(C)]
pub struct Descriptor {
    addr: u64,
    length: u16,
    cso: u8,
    status: u8,
    css: u8,
    eol: u8,
}

impl Descriptor {
    /// Sets the descriptor fields from another descriptor.
    pub fn set(&mut self, descriptor: Descriptor) {
        self.addr = descriptor.addr;
        self.length = descriptor.length;
        self.cso = descriptor.cso;
        self.status = descriptor.status;
        self.css = descriptor.css;
        self.eol = descriptor.eol;
    }
}
