#[derive(Copy, Clone, PartialEq, Eq)]
pub enum NetLink {
    Down,
    Ethernet,
    Wifi,
}

pub struct NetSvc {
    pub link: NetLink,
    pub ipv4: [u8; 4],
    pub dns: [u8; 4],
}

impl NetSvc {
    pub const fn offline() -> Self {
        NetSvc {
            link: NetLink::Down,
            ipv4: [0; 4],
            dns: [0; 4],
        }
    }

    pub fn connect_eth(&mut self, ip: [u8; 4], dns: [u8; 4]) {
        self.link = NetLink::Ethernet;
        self.ipv4 = ip;
        self.dns = dns;
    }
}
