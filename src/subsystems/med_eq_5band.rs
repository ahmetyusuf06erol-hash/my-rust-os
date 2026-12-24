use core::cmp::{max, min};

pub struct AudioEqualizer {
    bands_db: [i8; 5],
}

impl AudioEqualizer {
    /// Creates a new AudioEqualizer with all bands set to 0 dB.
    pub const fn new() -> Self {
        AudioEqualizer {
            bands_db: [0; 5],
        }
    }

    /// Sets the gain for a specific band, clamping the value between -12 and 12 dB.
    pub fn set_band(&mut self, band: usize, gain: i8) {
        if band < self.bands_db.len() {
            self.bands_db[band] = max(-12, min(gain, 12));
        }
    }

    /// Resets all bands to 0 dB.
    pub fn preset_flat(&mut self) {
        self.bands_db = [0; 5];
    }

    /// Sets the bands to a bass preset (-3 dB for the first two bands, 0 dB for the rest).
    pub fn preset_bass(&mut self) {
        self.bands_db = [-3, -3, 0, 0, 0];
    }
}
