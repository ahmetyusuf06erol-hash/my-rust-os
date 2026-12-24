use core::ops::Range;

const MAX_POINTS: usize = 32;

pub struct PathBuffer {
    points: [Option<(i32, i32)>; MAX_POINTS],
    current_index: usize,
}

impl PathBuffer {
    /// Creates a new `PathBuffer` with an empty path.
    pub const fn new() -> Self {
        PathBuffer {
            points: [None; MAX_POINTS],
            current_index: 0,
        }
    }

    /// Moves the pen to the specified coordinates.
    pub fn move_to(&mut self, x: i32, y: i32) {
        if self.current_index < MAX_POINTS {
            self.points[self.current_index] = Some((x, y));
            self.current_index += 1;
        }
    }

    /// Draws a line from the current pen position to the specified coordinates.
    pub fn line_to(&mut self, x: i32, y: i32) {
        if self.current_index < MAX_POINTS {
            self.points[self.current_index] = Some((x, y));
            self.current_index += 1;
        }
    }

    /// Returns the bounding box of the path, or `None` if the path is empty.
    pub fn bounding_box(&self) -> Option<Range<(i32, i32)>> {
        if self.current_index == 0 {
            return None;
        }

        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_y = i32::MIN;

        for point in &self.points[..self.current_index] {
            if let Some((x, y)) = point {
                if *x < min_x {
                    min_x = *x;
                }
                if *y < min_y {
                    min_y = *y;
                }
                if *x > max_x {
                    max_x = *x;
                }
                if *y > max_y {
                    max_y = *y;
                }
            }
        }

        Some(Range {
            start: (min_x, min_y),
            end: (max_x, max_y),
        })
    }

    /// Clears the path, resetting it to an empty state.
    pub fn clear(&mut self) {
        self.points = [None; MAX_POINTS];
        self.current_index = 0;
    }
}
