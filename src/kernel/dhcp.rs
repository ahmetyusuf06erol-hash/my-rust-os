pub const DHCP_DISCOVER: u8 = 1;
pub const DHCP_OFFER: u8 = 2;
pub const DHCP_REQUEST: u8 = 3;
pub const DHCP_ACK: u8 = 5;
pub const DHCP_MAGIC_COOKIE: u32 = 0x6382_5363;

#[derive(Copy, Clone)]
pub struct DhcpLease {
    pub ip: [u8; 4],
    pub mask: [u8; 4],
    pub gateway: [u8; 4],
    pub active: bool,
}

impl DhcpLease {
    pub const fn empty() -> Self {
        DhcpLease {
            ip: [0; 4],
            mask: [0; 4],
            gateway: [0; 4],
            active: false,
        }
    }

    pub const fn from_static(ip: [u8; 4], gw: [u8; 4]) -> Self {
        DhcpLease {
            ip,
            mask: [255, 255, 255, 0],
            gateway: gw,
            active: true,
        }
    }
}
