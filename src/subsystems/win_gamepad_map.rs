use core::ops::{BitAnd, BitOr, BitXor, Not, Shl, Shr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonFlags(u32);

impl ButtonFlags {
    /// Creates a new `ButtonFlags` with all bits unset.
    pub const fn new() -> ButtonFlags {
        ButtonFlags(0)
    }

    /// Sets the specified button flag.
    pub fn set(&mut self, button: ButtonFlags) {
        self.0 |= button.0;
    }

    /// Clears the specified button flag.
    pub fn clear(&mut self, button: ButtonFlags) {
        self.0 &= !button.0;
    }

    /// Checks if the specified button flag is set.
    pub fn is_set(&self, button: ButtonFlags) -> bool {
        self.0 & button.0 != 0
    }

    /// Returns a new `ButtonFlags` with the specified bit shifted left.
    pub fn shl(self, rhs: u32) -> ButtonFlags {
        ButtonFlags(self.0 << rhs)
    }

    /// Returns a new `ButtonFlags` with the specified bit shifted right.
    pub fn shr(self, rhs: u32) -> ButtonFlags {
        ButtonFlags(self.0 >> rhs)
    }
}

impl BitAnd for ButtonFlags {
    type Output = ButtonFlags;

    fn bitand(self, rhs: ButtonFlags) -> ButtonFlags {
        ButtonFlags(self.0 & rhs.0)
    }
}

impl BitOr for ButtonFlags {
    type Output = ButtonFlags;

    fn bitor(self, rhs: ButtonFlags) -> ButtonFlags {
        ButtonFlags(self.0 | rhs.0)
    }
}

impl BitXor for ButtonFlags {
    type Output = ButtonFlags;

    fn bitxor(self, rhs: ButtonFlags) -> ButtonFlags {
        ButtonFlags(self.0 ^ rhs.0)
    }
}

impl Not for ButtonFlags {
    type Output = ButtonFlags;

    fn not(self) -> ButtonFlags {
        ButtonFlags(!self.0)
    }
}
