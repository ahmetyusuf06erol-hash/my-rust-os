pub const XHCI_CLASS: u8 = 0x0C;
pub const XHCI_SUBCLASS: u8 = 0x03;
pub const XHCI_PROGIF: u8 = 0x30;

pub const fn is_xhci(class: u8, subclass: u8, progif: u8) -> bool {
    class == XHCI_CLASS && subclass == XHCI_SUBCLASS && progif == XHCI_PROGIF
}

#[derive(Copy, Clone)]
pub struct UsbDeviceDesc {
    pub vendor_id: u16,
    pub product_id: u16,
    pub class: u8,
    pub addr: u8,
}

impl UsbDeviceDesc {
    pub const fn empty() -> Self {
        UsbDeviceDesc {
            vendor_id: 0,
            product_id: 0,
            class: 0,
            addr: 0,
        }
    }
}
