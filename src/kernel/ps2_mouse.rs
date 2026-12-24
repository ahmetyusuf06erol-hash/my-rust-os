#[derive(Copy, Clone)]
pub struct MousePacket {
    pub dx: i16,
    pub dy: i16,
    pub left: bool,
    pub right: bool,
    pub middle: bool,
}

pub fn decode_packet(b0: u8, b1: u8, b2: u8) -> Option<MousePacket> {
    if (b0 & 0x08) != 0 {
        let dx = if (b0 & 0x10) != 0 { (b1 as i16) - 256 } else { b1 as i16 };
        let dy = if (b0 & 0x20) != 0 { (b2 as i16) - 256 } else { b2 as i16 };
        let left = b0 & 0x01 != 0;
        let right = b0 & 0x02 != 0;
        let middle = b0 & 0x04 != 0;
        Some(MousePacket { dx, dy: -dy, left, right, middle })
    } else {
        None
    }
}
