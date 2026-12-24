/// A Gaussian blur kernel with a fixed set of weights for a 5x5 filter.
pub struct GaussianBlur5 {
    weights: [u8; 5],
}

impl GaussianBlur5 {
    /// Creates a new GaussianBlur5 instance with the default weights.
    pub const fn new() -> Self {
        GaussianBlur5 {
            weights: [1, 4, 6, 4, 1],
        }
    }

    /// Applies the Gaussian blur to the input slice and returns the result.
    pub fn apply(&self, input: &[u8; 5]) -> u8 {
        let mut sum = 0;
        for i in 0..5 {
            sum += (input[i] as u32) * (self.weights[i] as u32);
        }
        (sum / 16) as u8
    }
}
