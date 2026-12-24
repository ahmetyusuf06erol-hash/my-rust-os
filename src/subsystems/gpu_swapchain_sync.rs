pub struct SwapChain {
    back_idx: usize,
    front_idx: usize,
    present_flip: usize,
    frame_count: usize,
}

impl SwapChain {
    /// Creates a new `SwapChain` instance with initial indices and frame count.
    pub const fn new() -> Self {
        SwapChain {
            back_idx: 0,
            front_idx: 1,
            present_flip: 2,
            frame_count: 0,
        }
    }

    /// Advances the frame indices and increments the frame count.
    pub fn next_frame(&mut self) {
        self.back_idx = (self.back_idx + 1) % 3;
        self.front_idx = (self.front_idx + 1) % 3;
        self.present_flip = (self.present_flip + 1) % 3;
        self.frame_count += 1;
    }

    /// Returns the current frame count.
    pub fn get_frame_count(&self) -> usize {
        self.frame_count
    }

    /// Returns the current back buffer index.
    pub fn get_back_idx(&self) -> usize {
        self.back_idx
    }

    /// Returns the current front buffer index.
    pub fn get_front_idx(&self) -> usize {
        self.front_idx
    }
}
