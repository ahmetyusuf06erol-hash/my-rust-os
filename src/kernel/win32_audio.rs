#[derive(Copy, Clone)]
pub struct WaveFormat {
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
}

impl WaveFormat {
    pub const fn cd_stereo() -> Self {
        WaveFormat {
            channels: 2,
            sample_rate: 44100,
            bits_per_sample: 16,
        }
    }

    pub const fn byte_rate(&self) -> u32 {
        self.sample_rate * self.channels as u32 * self.bits_per_sample as u32 / 8
    }
}
