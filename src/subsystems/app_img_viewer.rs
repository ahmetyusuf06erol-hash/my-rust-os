/// Represents an image viewer with zoom and pan capabilities.
pub struct ImageViewer {
    /// Current zoom percentage.
    zoom_pct: u16,
    /// Horizontal pan offset.
    pan_x: i32,
    /// Vertical pan offset.
    pan_y: i32,
}

impl ImageViewer {
    /// Creates a new `ImageViewer` with default zoom and pan settings.
    pub fn new() -> Self {
        ImageViewer {
            zoom_pct: 100,
            pan_x: 0,
            pan_y: 0,
        }
    }

    /// Increases the zoom level by 25% up to a maximum of 400%.
    pub fn zoom_in(&mut self) {
        if self.zoom_pct < 400 {
            self.zoom_pct += 25;
        }
    }

    /// Decreases the zoom level by 25% down to a minimum of 25%.
    pub fn zoom_out(&mut self) {
        if self.zoom_pct > 25 {
            self.zoom_pct -= 25;
        }
    }

    /// Resets the zoom and pan to their default values.
    pub fn reset(&mut self) {
        self.zoom_pct = 100;
        self.pan_x = 0;
        self.pan_y = 0;
    }

    /// Helper method to get the current zoom level as a float.
    pub fn zoom_level(&self) -> f32 {
        self.zoom_pct as f32 / 100.0
    }

    /// Helper method to set the zoom level safely within the range of 25% to 400%.
    pub fn set_zoom(&mut self, zoom_pct: u16) {
        if zoom_pct >= 25 && zoom_pct <= 400 {
            self.zoom_pct = zoom_pct;
        }
    }
}
