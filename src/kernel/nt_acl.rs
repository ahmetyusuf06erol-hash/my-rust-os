pub const GENERIC_READ: u32 = 0x8000_0000;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const GENERIC_EXECUTE: u32 = 0x2000_0000;

#[derive(Copy, Clone)]
pub struct AccessCheck {
    pub granted: u32,
}

impl AccessCheck {
    pub const fn new(granted: u32) -> Self {
        AccessCheck { granted }
    }

    pub const fn allows(&self, desired: u32) -> bool {
        (self.granted & desired) == desired
    }
}
