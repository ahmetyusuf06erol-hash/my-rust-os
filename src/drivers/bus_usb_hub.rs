pub const USB_PORT_CONNECTED: u32 = 1 << 0;
pub const USB_PORT_ENABLED: u32 = 1 << 1;
pub const USB_PORT_RESET: u32 = 1 << 4;

pub const fn is_port_ready(status: u32) -> bool {
    status & USB_PORT_CONNECTED != 0 && status & USB_PORT_ENABLED != 0
}
