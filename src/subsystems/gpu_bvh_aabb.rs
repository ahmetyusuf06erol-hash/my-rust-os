#[derive(Copy, Clone)]
pub struct AABB {
    min: [u32; 3],
    max: [u32; 3],
}

impl AABB {
    /// Creates a new AABB with the given minimum and maximum points.
    pub fn new(min: [u32; 3], max: [u32; 3]) -> Self {
        AABB { min, max }
    }

    /// Checks if this AABB intersects with another AABB.
    pub fn intersects(&self, other: &AABB) -> bool {
        self.min[0] < other.max[0] && self.max[0] > other.min[0] &&
        self.min[1] < other.max[1] && self.max[1] > other.min[1] &&
        self.min[2] < other.max[2] && self.max[2] > other.min[2]
    }

    /// Checks if this AABB contains a given point.
    pub fn contains_point(&self, point: [u32; 3]) -> bool {
        point[0] >= self.min[0] && point[0] <= self.max[0] &&
        point[1] >= self.min[1] && point[1] <= self.max[1] &&
        point[2] >= self.min[2] && point[2] <= self.max[2]
    }

    /// Calculates the volume of this AABB.
    pub fn volume(&self) -> u32 {
        (self.max[0] - self.min[0]) * (self.max[1] - self.min[1]) * (self.max[2] - self.min[2])
    }

    /// Expands this AABB to include the given point.
    pub fn expand(&mut self, point: [u32; 3]) {
        for i in 0..3 {
            if point[i] < self.min[i] {
                self.min[i] = point[i];
            }
            if point[i] > self.max[i] {
                self.max[i] = point[i];
            }
        }
    }

    /// Checks if this AABB is valid (min <= max).
    pub fn is_valid(&self) -> bool {
        self.min[0] <= self.max[0] && self.min[1] <= self.max[1] && self.min[2] <= self.max[2]
    }
}
