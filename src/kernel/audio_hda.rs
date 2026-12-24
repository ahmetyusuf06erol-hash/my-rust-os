pub const HDA_CLASS: u8 = 0x04;
pub const HDA_SUBCLASS: u8 = 0x03;
pub const HDA_REG_GCAP: usize = 0x00;
pub const HDA_REG_GCTL: usize = 0x08;

pub struct AudioMixer {
    pub master_vol: u8,
    pub muted: bool,
}

impl AudioMixer {
    pub const fn new() -> Self {
        AudioMixer {
            master_vol: 75,
            muted: false,
        }
    }

    pub fn set_volume(&mut self, v: u8) {
        self.master_vol = v.clamp(0, 100);
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }
}
