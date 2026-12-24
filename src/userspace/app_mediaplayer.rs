#![allow(dead_code)]
pub struct MediaPlayerState {
    pub mode: u8,
    pub playing: bool,
    pub speed: u8,
    pub frame: u32,
    pub wav_idx: u8,
}

impl MediaPlayerState {
    pub const fn new() -> Self {
        Self {
            mode: 0,
            playing: true,
            speed: 1,
            frame: 0,
            wav_idx: 0,
        }
    }

    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
    }

    pub fn set_mode(&mut self, m: u8) {
        self.mode = m % 4;
    }

    pub fn cycle_speed(&mut self) {
        self.speed = if self.speed >= 3 { 1 } else { self.speed + 1 };
    }

    pub fn next_wav(&mut self) {
        self.wav_idx = (self.wav_idx + 1) % 4;
    }

    pub fn wav_path(&self) -> &'static str {
        match self.wav_idx {
            0 => "\\MEDIA\\STARTUP.WAV",
            1 => "\\MEDIA\\NOTIFY.WAV",
            2 => "\\MEDIA\\RECYCLE.WAV",
            3 => "\\MEDIA\\STOP.WAV",
            _ => "\\MEDIA\\STARTUP.WAV",
        }
    }

    pub fn tick(&mut self) {
        if self.playing {
            self.frame = self.frame.wrapping_add(self.speed as u32);
        }
    }
}
