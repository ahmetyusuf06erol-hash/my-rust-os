use core::mem::size_of;

#[repr(C)]
pub struct SourceVoiceState {
    pub channels: u32,
    pub sample_rate: u32,
    pub volume_q8: u8,
    pub playing: bool,
}

impl SourceVoiceState {
    /// Creates a new `SourceVoiceState` with the given parameters.
    pub const fn new(channels: u32, sample_rate: u32, volume_q8: u8, playing: bool) -> Self {
        Self {
            channels,
            sample_rate,
            volume_q8,
            playing,
        }
    }

    /// Sets the volume of the source voice in Q8 format.
    pub fn set_volume_q8(&mut self, volume_q8: u8) {
        self.volume_q8 = volume_q8;
    }

    /// Starts playing the source voice.
    pub fn start(&mut self) {
        self.playing = true;
    }

    /// Stops playing the source voice.
    pub fn stop(&mut self) {
        self.playing = false;
    }
}

fn main() {
    let mut state = SourceVoiceState::new(2, 44100, 128, false);
    state.start();
    state.set_volume_q8(64);
    state.stop();
}
