#[derive(Copy, Clone)]
pub struct FontMetrics {
    pub glyph_w: usize,
    pub glyph_h: usize,
    pub line_gap: usize,
}

impl FontMetrics {
    pub const fn default_8x16() -> Self {
        FontMetrics {
            glyph_w: 8,
            glyph_h: 16,
            line_gap: 2,
        }
    }

    pub fn measure_width(&self, text: &str) -> usize {
        text.chars().map(|c| if c == '\n' { 0 } else { self.glyph_w }).sum()
    }

    pub fn line_height(&self) -> usize {
        self.glyph_h + self.line_gap
    }

    pub fn max_chars_in_width(&self, max_px: usize) -> usize {
        max_px / self.glyph_w
    }
}
