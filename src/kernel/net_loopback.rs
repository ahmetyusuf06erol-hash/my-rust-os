#[derive(Copy, Clone)]
pub struct LoopPacket {
    pub used: bool,
    pub dst_port: u16,
    pub len: usize,
    pub data: [u8; 64],
}

pub struct LoopbackNet {
    pkts: [LoopPacket; 8],
}

impl LoopbackNet {
    pub const fn new() -> Self {
        LoopbackNet {
            pkts: [LoopPacket {
                used: false,
                dst_port: 0,
                len: 0,
                data: [0; 64],
            }; 8],
        }
    }

    pub fn send(&mut self, dst_port: u16, payload: &[u8]) -> bool {
        for pkt in self.pkts.iter_mut() {
            if !pkt.used {
                pkt.used = true;
                pkt.dst_port = dst_port;
                pkt.len = payload.len().min(64);
                pkt.data[..pkt.len].copy_from_slice(&payload[..pkt.len]);
                return true;
            }
        }
        false
    }

    pub fn recv(&mut self, port: u16, out: &mut [u8]) -> usize {
        for pkt in self.pkts.iter_mut() {
            if pkt.used && pkt.dst_port == port {
                let len = pkt.len.min(out.len());
                out[..len].copy_from_slice(&pkt.data[..len]);
                pkt.used = false;
                return len;
            }
        }
        0
    }
}
