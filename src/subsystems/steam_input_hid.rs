use core::convert::TryFrom;

/// Represents different types of controllers supported by AuroraOS.
#[derive(Debug, PartialEq)]
enum ControllerType {
    Xbox,
    DualSense,
    SwitchPro,
    GenericHid,
}

impl TryFrom<u16> for ControllerType {
    type Error = &'static str;

    fn try_from(vendor_id: u16) -> Result<Self, Self::Error> {
        match vendor_id {
            0x045e => Ok(ControllerType::Xbox),
            0x54c => Ok(ControllerType::DualSense),
            0x05c4 => Ok(ControllerType::SwitchPro),
            _ => Ok(ControllerType::GenericHid),
        }
    }
}

impl ControllerType {
    /// Returns the vendor ID for the given controller type.
    pub fn vendor_id(&self) -> u16 {
        match self {
            ControllerType::Xbox => 0x045e,
            ControllerType::DualSense => 0x54c,
            ControllerType::SwitchPro => 0x05c4,
            ControllerType::GenericHid => 0,
        }
    }

    /// Checks if the controller type is a known controller.
    pub fn is_known(&self) -> bool {
        *self != ControllerType::GenericHid
    }
}
