#[derive(Copy, Clone)]
pub struct D2dColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl D2dColor {
    pub const fn to_argb(&self) -> u32 {
        (self.a as u32) << 24 | (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    pub const fn from_rgb(rgb: u32) -> Self {
        D2dColor {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: rgb as u8,
            a: 255,
        }
    }
}
