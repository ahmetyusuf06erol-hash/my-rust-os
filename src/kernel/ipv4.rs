#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Ipv4Addr(pub [u8; 4]);

#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct Ipv4Header {
    pub ver_ihl: u8,
    pub tos: u8,
    pub total_len: u16,
    pub id: u16,
    pub flags_frag: u16,
    pub ttl: u8,
    pub proto: u8,
    pub checksum: u16,
    pub src: [u8; 4],
    pub dst: [u8; 4],
}

pub fn ipv4_checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut len = data.len();

    while len >= 2 {
        sum += u32::from_le_bytes([data[len - 2], data[len - 1], 0, 0]);
        len -= 2;
    }

    if len == 1 {
        sum += u32::from_le_bytes([data[len - 1], 0, 0, 0]);
    }

    while sum >> 16 != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }

    !sum as u16
}
