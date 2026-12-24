use core::marker::PhantomData;

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EptFlags(u64);

pub const EPT_R: EptFlags = EptFlags(1 << 0);
pub const EPT_W: EptFlags = EptFlags(1 << 1);
pub const EPT_X: EptFlags = EptFlags(1 << 2);

impl EptFlags {
    pub fn new() -> Self {
        EptFlags(0)
    }

    pub fn with_r(mut self) -> Self {
        self.0 |= EPT_R.0;
        self
    }

    pub fn with_w(mut self) -> Self {
        self.0 |= EPT_W.0;
        self
    }

    pub fn with_x(mut self) -> Self {
        self.0 |= EPT_X.0;
        self
    }

    pub fn bits(&self) -> u64 {
        self.0
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EptEntry {
    pub addr: u64,
    pub flags: EptFlags,
}

impl EptEntry {
    pub fn new(addr: u64, flags: EptFlags) -> Self {
        EptEntry { addr, flags }
    }

    pub fn make_ept_entry(addr: u64, flags: EptFlags) -> Self {
        EptEntry::new(addr, flags)
    }

    pub fn set_addr(&mut self, addr: u64) {
        self.addr = addr;
    }

    pub fn set_flags(&mut self, flags: EptFlags) {
        self.flags = flags;
    }
}
