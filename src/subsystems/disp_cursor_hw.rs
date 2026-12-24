#[repr(C)]
pub struct HardwareCursorPlane {
    x: u16,
    y: u16,
    hotspot_x: u16,
    hotspot_y: u16,
    visible: bool,
}

impl HardwareCursorPlane {
    /// Creates a new `HardwareCursorPlane` with the specified position and visibility.
    pub fn new(x: u16, y: u16, hotspot_x: u16, hotspot_y: u16, visible: bool) -> Self {
        HardwareCursorPlane {
            x,
            y,
            hotspot_x,
            hotspot_y,
            visible,
        }
    }

    /// Sets the position of the cursor plane.
    pub fn set_pos(&mut self, x: u16, y: u16) {
        self.x = x;
        self.y = y;
    }

    /// Hides the cursor plane.
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Shows the cursor plane.
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Checks if the cursor plane is visible.
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Sets the hotspot position of the cursor plane.
    pub fn set_hotspot(&mut self, hotspot_x: u16, hotspot_y: u16) {
        self.hotspot_x = hotspot_x;
        self.hotspot_y = hotspot_y;
    }
}
