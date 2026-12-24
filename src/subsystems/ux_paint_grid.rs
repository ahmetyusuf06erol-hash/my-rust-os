pub struct Canvas {
    pixels: [u32; 512],
    active_color: u32,
}

impl Canvas {
    /// Creates a new `Canvas` with all pixels set to black and the active color set to white.
    pub const fn new() -> Self {
        Canvas {
            pixels: [0; 512],
            active_color: 0xFFFFFFFF,
        }
    }

    /// Sets the color of a pixel at the specified coordinates.
    /// Coordinates must be within the bounds of the canvas (0-31 for x, 0-15 for y).
    pub fn set_px(&mut self, x: u8, y: u8, color: u32) {
        if x < 32 && y < 16 {
            self.pixels[(y as usize * 32) + x as usize] = color;
        }
    }

    /// Gets the color of a pixel at the specified coordinates.
    /// Coordinates must be within the bounds of the canvas (0-31 for x, 0-15 for y).
    /// Returns 0 if the coordinates are out of bounds.
    pub fn get_px(&self, x: u8, y: u8) -> u32 {
        if x < 32 && y < 16 {
            self.pixels[(y as usize * 32) + x as usize]
        } else {
            0
        }
    }

    /// Clears the canvas by setting all pixels to black.
    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    /// Sets the active color used for drawing.
    pub fn set_active_color(&mut self, color: u32) {
        self.active_color = color;
    }

    /// Gets the current active color.
    pub fn get_active_color(&self) -> u32 {
        self.active_color
    }

    /// Draws a horizontal line on the canvas.
    /// Coordinates must be within the bounds of the canvas.
    pub fn draw_hline(&mut self, x1: u8, x2: u8, y: u8) {
        if y < 16 {
            for x in x1..=x2 {
                if x < 32 {
                    self.pixels[(y as usize * 32) + x as usize] = self.active_color;
                }
            }
        }
    }

    /// Draws a vertical line on the canvas.
    /// Coordinates must be within the bounds of the canvas.
    pub fn draw_vline(&mut self, x: u8, y1: u8, y2: u8) {
        if x < 32 {
            for y in y1..=y2 {
                if y < 16 {
                    self.pixels[(y as usize * 32) + x as usize] = self.active_color;
                }
            }
        }
    }
}
