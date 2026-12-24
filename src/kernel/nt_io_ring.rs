#[derive(Copy, Clone)]
pub struct IoPacket {
    pub key: u64,
    pub bytes: u32,
    pub status: u32,
}

pub struct IoCompletionQueue {
    ring: [IoPacket; 16],
    head: usize,
    tail: usize,
    count: usize,
}

impl IoCompletionQueue {
    pub const fn new() -> Self {
        IoCompletionQueue {
            ring: [IoPacket { key: 0, bytes: 0, status: 0 }; 16],
            head: 0,
            tail: 0,
            count: 0,
        }
    }

    pub fn post(&mut self, pkt: IoPacket) -> bool {
        if self.count == self.ring.len() {
            return false;
        }
        self.ring[self.tail] = pkt;
        self.tail = (self.tail + 1) % self.ring.len();
        self.count += 1;
        true
    }

    pub fn poll(&mut self) -> Option<IoPacket> {
        if self.count == 0 {
            return None;
        }
        let pkt = self.ring[self.head];
        self.head = (self.head + 1) % self.ring.len();
        self.count -= 1;
        Some(pkt)
    }

    pub fn len(&self) -> usize {
        self.count
    }
}
