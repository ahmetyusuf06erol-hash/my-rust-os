pub const XINPUT_GAMEPAD_A: u16 = 0x1000;
pub const XINPUT_GAMEPAD_B: u16 = 0x2000;
pub const XINPUT_GAMEPAD_START: u16 = 0x0010;

#[derive(Copy, Clone)]
pub struct GamepadState {
    pub buttons: u16,
    pub lx: i16,
    pub ly: i16,
}

impl GamepadState {
    pub const fn empty() -> Self {
        GamepadState {
            buttons: 0,
            lx: 0,
            ly: 0,
        }
    }

    pub const fn is_pressed(&self, mask: u16) -> bool {
        self.buttons & mask != 0
    }
}
