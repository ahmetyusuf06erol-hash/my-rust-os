use core::ops::{BitOr, BitOrAssign, BitAnd, BitAndAssign, Not};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WSStyle(u32);

impl WSStyle {
    pub const WS_VISIBLE: WSStyle = WSStyle(0x10000000);
    pub const WS_BORDER: WSStyle = WSStyle(0x00800000);
    pub const WS_CAPTION: WSStyle = WSStyle(0x00C00000);
    pub const WS_SYSMENU: WSStyle = WSStyle(0x00080000);
}

impl BitOr for WSStyle {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        WSStyle(self.0 | rhs.0)
    }
}

impl BitOrAssign for WSStyle {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for WSStyle {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        WSStyle(self.0 & rhs.0)
    }
}

impl BitAndAssign for WSStyle {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl Not for WSStyle {
    type Output = Self;

    fn not(self) -> Self::Output {
        WSStyle(!self.0)
    }
}

impl WSStyle {
    pub fn has_caption(&self) -> bool {
        *self & WSStyle::WS_CAPTION != WSStyle(0)
    }

    pub fn add_style(&mut self, style: WSStyle) {
        *self |= style;
    }

    pub fn remove_style(&mut self, style: WSStyle) {
        *self &= !style;
    }
}
