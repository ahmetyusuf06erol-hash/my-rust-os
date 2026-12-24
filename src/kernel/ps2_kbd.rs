pub struct KbdState {
    pub shift: bool,
    pub caps: bool,
}

impl KbdState {
    pub const fn new() -> Self {
        KbdState { shift: false, caps: false }
    }

    pub fn handle_scancode(&mut self, code: u8) -> Option<u8> {
        match code {
            0x2A | 0x36 => {
                self.shift = code == 0x2A;
                None
            }
            0xAA | 0xB6 => {
                self.shift = code == 0xAA;
                None
            }
            0x1C => Some(b'\n'),
            0x0E => Some(8),
            0x39 => Some(b' '),
            0x02..=0x0B => Some(code - 0x02 + b'0'),
            0x10..=0x19 => Some(if self.shift || self.caps {
                (code - 0x10 + b'A') as u8
            } else {
                (code - 0x10 + b'a') as u8
            }),
            0x1E..=0x26 => Some(if self.shift || self.caps {
                (code - 0x1E + b'A') as u8
            } else {
                (code - 0x1E + b'a') as u8
            }),
            0x2C..=0x32 => Some(if self.shift || self.caps {
                (code - 0x2C + b'A') as u8
            } else {
                (code - 0x2C + b'a') as u8
            }),
            _ => None,
        }
    }
}
