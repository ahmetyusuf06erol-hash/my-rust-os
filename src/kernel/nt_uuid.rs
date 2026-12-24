#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Guid {
    pub d1: u32,
    pub d2: u16,
    pub d3: u16,
    pub d4: [u8; 8],
}

impl Guid {
    pub const fn zero() -> Self {
        Guid {
            d1: 0,
            d2: 0,
            d3: 0,
            d4: [0; 8],
        }
    }

    pub const fn is_zero(&self) -> bool {
        self.d1 == 0 && self.d2 == 0 && self.d3 == 0 && self.d4[0] == 0 && self.d4[1] == 0 && self.d4[2] == 0 && self.d4[3] == 0 && self.d4[4] == 0 && self.d4[5] == 0 && self.d4[6] == 0 && self.d4[7] == 0
    }
}
