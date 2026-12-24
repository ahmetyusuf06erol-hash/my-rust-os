pub const HID_USAGE_DESKTOP: u16 = 0x01;
pub const HID_USAGE_MOUSE: u16 = 0x02;
pub const HID_USAGE_KEYBOARD: u16 = 0x06;

pub const fn is_pointer_hid(page: u16, usage: u16) -> bool {
    page == HID_USAGE_DESKTOP && (usage == HID_USAGE_MOUSE || usage == HID_USAGE_KEYBOARD)
}
