#[derive(Copy, Clone)]
pub struct GpuCmdPacket {
    pub opcode: u16,
    pub flags: u16,
    pub gpu_va: u64,
    pub fence_id: u64,
}

pub struct GpuCmdRing {
    ring: [GpuCmdPacket; 16],
    head: usize,
    tail: usize,
    count: usize,
}

impl GpuCmdRing {
    pub const fn new() -> Self {
        GpuCmdRing {
            ring: [GpuCmdPacket { opcode: 0, flags: 0, gpu_va: 0, fence_id: 0 }; 16],
            head: 0,
            tail: 0,
            count: 0,
        }
    }

    pub fn submit(&mut self, pkt: GpuCmdPacket) -> bool {
        if self.count == self.ring.len() {
            return false;
        }
        self.ring[self.tail] = pkt;
        self.tail = (self.tail + 1) % self.ring.len();
        self.count += 1;
        true
    }

    pub fn pop(&mut self) -> Option<GpuCmdPacket> {
        if self.count == 0 {
            return None;
        }
        let pkt = self.ring[self.head];
        self.head = (self.head + 1) % self.ring.len();
        self.count -= 1;
        Some(pkt)
    }
}
