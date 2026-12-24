/// Represents a frosted glass effect with a specified elevation.
pub struct FrostedGlass {
    elevation: u8,
}

impl FrostedGlass {
    /// Creates a new `FrostedGlass` instance with the given elevation.
    pub fn new(elevation: u8) -> Self {
        Self { elevation }
    }

    /// Calculates the shadow alpha and blur radius based on the elevation.
    pub fn calculate(&self) -> (u8, u8) {
        let shadow_alpha = self.elevation.saturating_mul(25);
        let blur_radius = self.elevation.saturating_mul(2);
        (shadow_alpha, blur_radius)
    }

    /// Returns the elevation of the frosted glass.
    pub fn elevation(&self) -> u8 {
        self.elevation
    }

    /// Sets the elevation of the frosted glass.
    pub fn set_elevation(&mut self, elevation: u8) {
        self.elevation = elevation;
    }
}
