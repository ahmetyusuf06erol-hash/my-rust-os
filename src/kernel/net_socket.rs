#[derive(Copy, Clone, PartialEq, Eq)]
pub enum SockProto {
    Tcp,
    Udp,
}

#[derive(Copy, Clone)]
pub struct SocketEntry {
    pub used: bool,
    pub fd: u32,
    pub proto: SockProto,
    pub port: u16,
}

pub struct SocketTable {
    socks: [SocketEntry; 16],
    next_fd: u32,
}

impl SocketTable {
    pub const fn new() -> Self {
        SocketTable {
            socks: [SocketEntry { used: false, fd: 0, proto: SockProto::Tcp, port: 0 }; 16],
            next_fd: 1,
        }
    }

    pub fn socket(&mut self, proto: SockProto) -> u32 {
        for entry in self.socks.iter_mut() {
            if !entry.used {
                entry.used = true;
                entry.fd = self.next_fd;
                entry.proto = proto;
                entry.port = 0;
                self.next_fd += 1;
                return entry.fd;
            }
        }
        0
    }

    pub fn bind(&mut self, fd: u32, port: u16) -> bool {
        for entry in self.socks.iter_mut() {
            if entry.fd == fd {
                if !entry.used {
                    entry.port = port;
                    return true;
                }
                break;
            }
        }
        false
    }

    pub fn close(&mut self, fd: u32) -> bool {
        for entry in self.socks.iter_mut() {
            if entry.fd == fd {
                entry.used = false;
                return true;
            }
        }
        false
    }
}
