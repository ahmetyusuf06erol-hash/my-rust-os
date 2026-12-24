pub const HCI_CMD: u8 = 1;
pub const HCI_ACL: u8 = 2;
pub const HCI_SCO: u8 = 3;
pub const HCI_EVT: u8 = 4;

pub fn hci_type_name(t: u8) -> &'static str {
    match t {
        HCI_CMD => "HCI_CMD",
        HCI_ACL => "HCI_ACL",
        HCI_SCO => "HCI_SCO",
        HCI_EVT => "HCI_EVT",
        _ => "Unknown",
    }
}
