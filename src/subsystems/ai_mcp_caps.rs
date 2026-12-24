use core::num::NonZeroU8;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct Capability(NonZeroU8);

impl Capability {
    pub const CAP_TOOLS: Capability = Capability(NonZeroU8::new(1).unwrap());
    pub const CAP_RESOURCES: Capability = Capability(NonZeroU8::new(2).unwrap());
    pub const CAP_PROMPTS: Capability = Capability(NonZeroU8::new(4).unwrap());
    pub const CAP_SAMPLING: Capability = Capability(NonZeroU8::new(8).unwrap());

    /// Checks if the current capability has the given capability.
    pub fn has(&self, other: Capability) -> bool {
        self.0.get() & other.0.get() != 0
    }

    /// Combines the current capability with another, returning a new capability.
    pub fn combine(&self, other: Capability) -> Capability {
        Capability(NonZeroU8::new(self.0.get() | other.0.get()).unwrap())
    }
}

impl core::ops::BitOr for Capability {
    type Output = Capability;

    fn bitor(self, rhs: Capability) -> Capability {
        Capability(NonZeroU8::new(self.0.get() | rhs.0.get()).unwrap())
    }
}

impl core::ops::BitAnd for Capability {
    type Output = Capability;

    fn bitand(self, rhs: Capability) -> Capability {
        Capability(NonZeroU8::new(self.0.get() & rhs.0.get()).unwrap())
    }
}

impl core::ops::BitOrAssign for Capability {
    fn bitor_assign(&mut self, rhs: Capability) {
        *self = *self | rhs;
    }
}

impl core::ops::BitAndAssign for Capability {
    fn bitand_assign(&mut self, rhs: Capability) {
        *self = *self & rhs;
    }
}
