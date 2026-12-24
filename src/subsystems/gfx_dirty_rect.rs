#[repr(C)]
pub struct DamageRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub mark_dirty: bool,
}

impl DamageRect {
    /// Creates a new `DamageRect` with default values.
    pub const fn new() -> Self {
        DamageRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            mark_dirty: false,
        }
    }

    /// Marks the rectangle with the given dimensions and sets `mark_dirty` to true.
    pub fn mark(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.x = x;
        self.y = y;
        self.w = w;
        self.h = h;
        self.mark_dirty = true;
    }

    /// Unions this rectangle with another `DamageRect`, updating the dimensions if necessary.
    pub fn union_rect(&mut self, other: &DamageRect) {
        if other.mark_dirty {
            if self.mark_dirty {
                self.x = core::cmp::min(self.x, other.x);
                self.y = core::cmp::min(self.y, other.y);
                self.w = core::cmp::max(self.x + self.w, other.x + other.w) - self.x;
                self.h = core::cmp::max(self.y + self.h, other.y + other.h) - self.y;
            } else {
                *self = DamageRect {
                    x: other.x,
                    y: other.y,
                    w: other.w,
                    h: other.h,
                    mark_dirty: other.mark_dirty,
                };
            }
        }
    }

    /// Resets the rectangle to its default state, setting `mark_dirty` to false.
    pub fn reset(&mut self) {
        self.mark_dirty = false;
    }

    /// Checks if the rectangle is marked as dirty.
    pub fn is_dirty(&self) -> bool {
        self.mark_dirty
    }

    /// Sets the `mark_dirty` flag to the given value.
    pub fn set_dirty(&mut self, dirty: bool) {
        self.mark_dirty = dirty;
    }
}
