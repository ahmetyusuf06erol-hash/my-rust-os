#[derive(Copy, Clone)]
pub struct UdpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub length: u16,
    pub checksum: u16,
}

pub fn parse_udp(buf: &[u8]) -> Option<UdpHeader> {
    if buf.len() >= 8 {
        Some(UdpHeader {
            src_port: u16::from_be_bytes([buf[0], buf[1]]),
            dst_port: u16::from_be_bytes([buf[2], buf[3]]),
            length: u16::from_be_bytes([buf[4], buf[5]]),
            checksum: u16::from_be_bytes([buf[6], buf[7]]),
        })
    } else {
        None
    }
}

pub struct UdpPortTable {
    ports: [u16; 8],
}

impl UdpPortTable {
    pub const fn new() -> Self {
        UdpPortTable { ports: [0; 8] }
    }

    pub fn bind(&mut self, port: u16) -> bool {
        for p in &mut self.ports {
            if *p == 0 {
                *p = port;
                return true;
            }
        }
        false
    }

    pub fn is_bound(&self, port: u16) -> bool {
        self.ports.contains(&port)
    }
}
