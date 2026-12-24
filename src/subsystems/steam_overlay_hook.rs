/// Represents the state of the game overlay.
pub struct GameOverlayState {
    /// Whether the overlay is enabled.
    enabled: bool,
    /// Whether the hotkey is currently pressed.
    hotkey_pressed: bool,
    /// FPS multiplied by 10.
    fps_x10: u32,
    /// Frame time in microseconds.
    frame_time_us: u32,
    /// Function to toggle the overlay.
    toggle: fn(),
}

impl GameOverlayState {
    /// Creates a new `GameOverlayState` with default values.
    pub fn new() -> Self {
        GameOverlayState {
            enabled: false,
            hotkey_pressed: false,
            fps_x10: 0,
            frame_time_us: 0,
            toggle: || {},
        }
    }

    /// Updates the FPS and frame time.
    pub fn update(&mut self, fps_x10: u32, frame_time_us: u32) {
        self.fps_x10 = fps_x10;
        self.frame_time_us = frame_time_us;
    }

    /// Presses the hotkey.
    pub fn press_hotkey(&mut self) {
        self.hotkey_pressed = true;
    }

    /// Releases the hotkey.
    pub fn release_hotkey(&mut self) {
        self.hotkey_pressed = false;
    }

    /// Toggles the overlay.
    pub fn toggle_overlay(&mut self) {
        (self.toggle)();
    }

    /// Sets the toggle function.
    pub fn set_toggle(&mut self, toggle: fn()) {
        self.toggle = toggle;
    }

    /// Checks if the hotkey is pressed.
    pub fn is_hotkey_pressed(&self) -> bool {
        self.hotkey_pressed
    }
}
