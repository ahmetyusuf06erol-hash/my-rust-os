#[derive(Copy, Clone)]
pub struct DsBufferDesc {
    pub size: u32,
    pub rate: u32,
    pub channels: u16,
    pub playing: bool,
}

impl DsBufferDesc {
    pub const fn new(size: u32, rate: u32) -> Self {
        DsBufferDesc {
            size,
            rate,
            channels: 2,
            playing: false,
        }
    }

    pub fn play(&mut self) {
        self.playing = true;
    }

    pub fn stop(&mut self) {
        self.playing = false;
    }
}
