#[derive(Copy, Clone)]
pub struct DnsHeader {
    pub id: u16,
    pub flags: u16,
    pub qdcount: u16,
    pub ancount: u16,
}

impl DnsHeader {
    pub fn parse_dns_header(buf: &[u8]) -> Option<DnsHeader> {
        if buf.len() >= 12 {
            Some(DnsHeader {
                id: u16::from_be_bytes([buf[0], buf[1]]),
                flags: u16::from_be_bytes([buf[2], buf[3]]),
                qdcount: u16::from_be_bytes([buf[4], buf[5]]),
                ancount: u16::from_be_bytes([buf[6], buf[7]]),
            })
        } else {
            None
        }
    }

    pub fn is_response(&self) -> bool {
        (self.flags & 0x8000) != 0
    }
}
