pub const PCI_CAP_MSI: u8 = 0x05;
pub const PCI_CAP_MSIX: u8 = 0x11;

#[derive(Copy, Clone)]
pub struct MsixEntry {
    pub msg_addr: u64,
    pub msg_data: u32,
    pub masked: bool,
}

impl MsixEntry {
    pub const fn masked_entry() -> Self {
        MsixEntry {
            msg_addr: 0,
            msg_data: 0,
            masked: true,
        }
    }

    pub fn unmask(&mut self, addr: u64, data: u32) {
        self.msg_addr = addr;
        self.msg_data = data;
        self.masked = false;
    }
}
