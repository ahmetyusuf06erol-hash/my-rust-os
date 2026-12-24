/// A noise gate for audio processing.
pub struct NoiseGate {
    /// The threshold below which samples are considered noise.
    pub threshold_i16: i16,
    /// The gain applied to non-noise samples.
    pub gain: i16,
}

impl NoiseGate {
    /// Creates a new noise gate with the given threshold and gain.
    pub fn new(threshold_i16: i16, gain: i16) -> Self {
        NoiseGate { threshold_i16, gain }
    }

    /// Applies the noise gate to a sample.
    /// If the sample's absolute value is below the threshold, it returns 0.
    /// Otherwise, it returns the sample multiplied by the gain.
    pub fn apply_gate(&self, sample: i16) -> i16 {
        if sample.abs() < self.threshold_i16 {
            0
        } else {
            sample * self.gain
        }
    }

    /// Adjusts the threshold of the noise gate.
    /// This method ensures that the threshold remains within a safe range.
    pub fn set_threshold(&mut self, threshold_i16: i16) {
        self.threshold_i16 = threshold_i16.clamp(-32768, 32767);
    }

    /// Adjusts the gain of the noise gate.
    /// This method ensures that the gain remains within a safe range.
    pub fn set_gain(&mut self, gain: i16) {
        self.gain = gain.clamp(-32768, 32767);
    }
}
