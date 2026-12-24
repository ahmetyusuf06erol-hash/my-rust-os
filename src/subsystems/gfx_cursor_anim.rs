pub struct Spinner {
    frame: usize,
    total_frames: usize,
    tick: usize,
    angle_deg: usize,
}

impl Spinner {
    /// Creates a new spinner with the specified number of total frames.
    pub fn new(total_frames: usize) -> Self {
        Spinner {
            frame: 0,
            total_frames,
            tick: 0,
            angle_deg: 0,
        }
    }

    /// Advances the spinner to the next frame and returns the new frame index.
    pub fn next_frame(&mut self) -> usize {
        self.tick = (self.tick + 1) % 10;
        if self.tick == 0 {
            self.frame = (self.frame + 1) % self.total_frames;
            self.angle_deg = (self.angle_deg + 36) % 360;
        }
        self.frame
    }

    /// Returns the current angle in degrees.
    pub fn get_angle_deg(&self) -> usize {
        self.angle_deg
    }
}
