pub const E1000_VENDOR: u16 = 0x8086;
pub const E1000_DEV_82540EM: u16 = 0x100E;

pub const REG_CTRL: u32 = 0x0000;
pub const REG_STATUS: u32 = 0x0008;
pub const REG_RAL: u32 = 0x5400;
pub const REG_RAH: u32 = 0x5404;

#[derive(Copy, Clone)]
pub struct MacAddr(pub [u8; 6]);

pub fn is_e1000(vendor: u16, device: u16) -> bool {
    vendor == E1000_VENDOR && device == E1000_DEV_82540EM
}
