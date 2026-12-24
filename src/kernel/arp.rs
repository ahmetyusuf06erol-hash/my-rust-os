pub const ETH_TYPE_IPV4: u16 = 0x0800;
pub const ETH_TYPE_ARP: u16 = 0x0806;

#[derive(Copy, Clone)]
pub struct ArpPacket {
    pub opcode: u16,
    pub sender_mac: [u8; 6],
    pub sender_ip: [u8; 4],
    pub target_ip: [u8; 4],
}

impl ArpPacket {
    pub fn parse_arp(buf: &[u8]) -> Option<ArpPacket> {
        if buf.len() >= 28 {
            let opcode = u16::from_be_bytes([buf[6], buf[7]]);
            let sender_mac = [buf[8], buf[9], buf[10], buf[11], buf[12], buf[13]];
            let sender_ip = [buf[14], buf[15], buf[16], buf[17]];
            let target_ip = [buf[24], buf[25], buf[26], buf[27]];
            Some(ArpPacket {
                opcode,
                sender_mac,
                sender_ip,
                target_ip,
            })
        } else {
            None
        }
    }

    pub fn is_request(&self) -> bool {
        self.opcode == 1
    }
}
