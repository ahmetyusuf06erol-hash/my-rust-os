use core::slice;

const IPV6_HEADER_LEN: usize = 40;

#[derive(Debug)]
pub struct IPv6Header {
    pub version: u8,
    pub traffic_class: u8,
    pub flow_label: u32,
    pub payload_len: u16,
    pub next_header: u8,
    pub hop_limit: u8,
    pub src_addr: [u8; 16],
    pub dst_addr: [u8; 16],
}

impl IPv6Header {
    pub fn parse(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < IPV6_HEADER_LEN {
            return Err("Data too short for IPv6 header");
        }

        let version = data[0] >> 4;
        if version != 6 {
            return Err("Not an IPv6 packet");
        }

        let traffic_class = (data[0] & 0x0F) << 4 | (data[1] >> 4) as u8;
        let flow_label = ((data[1] & 0x0F) as u32) << 16 | (data[2] as u32) << 8 | data[3] as u32;
        let payload_len = u16::from_be_bytes([data[4], data[5]]);
        let next_header = data[6];
        let hop_limit = data[7];

        let src_addr = data[8..24].try_into().map_err(|_| "Invalid source address")?;
        let dst_addr = data[24..40].try_into().map_err(|_| "Invalid destination address")?;

        Ok(IPv6Header {
            version,
            traffic_class,
            flow_label,
            payload_len,
            next_header,
            hop_limit,
            src_addr,
            dst_addr,
        })
    }
}
