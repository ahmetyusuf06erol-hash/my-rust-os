pub const ICMP_ECHO_REPLY: u8 = 0;
pub const ICMP_ECHO_REQUEST: u8 = 8;

#[derive(Copy, Clone)]
pub struct IcmpHeader {
    pub icmp_type: u8,
    pub code: u8,
    pub checksum: u16,
    pub id: u16,
    pub seq: u16,
}

impl IcmpHeader {
    pub fn parse_icmp(buf: &[u8]) -> Option<IcmpHeader> {
        if buf.len() >= 8 {
            Some(IcmpHeader {
                icmp_type: buf[0],
                code: buf[1],
                checksum: u16::from_be_bytes([buf[2], buf[3]]),
                id: u16::from_be_bytes([buf[4], buf[5]]),
                seq: u16::from_be_bytes([buf[6], buf[7]]),
            })
        } else {
            None
        }
    }

    pub fn is_echo_reply(&self) -> bool {
        self.icmp_type == ICMP_ECHO_REPLY
    }
}
