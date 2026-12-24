pub struct ScreenOCR {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub confidence_pct: u8,
    pub area_px: u32,
    pub is_high_conf: bool,
}

impl ScreenOCR {
    /// Creates a new ScreenOCR instance with default values.
    pub fn new() -> Self {
        ScreenOCR {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            confidence_pct: 0,
            area_px: 0,
            is_high_conf: false,
        }
    }

    /// Calculates the area of the OCR box in pixels.
    pub fn calculate_area(&mut self) {
        self.area_px = self.w * self.h;
    }

    /// Checks if the OCR box has a high confidence level.
    pub fn check_high_confidence(&mut self, threshold: u8) {
        self.is_high_conf = self.confidence_pct >= threshold;
    }
}
