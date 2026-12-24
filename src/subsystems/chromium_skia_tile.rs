pub struct TileGrid {
    width: usize,
    height: usize,
    tile_size: usize,
}

impl TileGrid {
    /// Creates a new `TileGrid` with the specified dimensions and tile size.
    pub fn new(width: usize, height: usize, tile_size: usize) -> Self {
        TileGrid {
            width,
            height,
            tile_size,
        }
    }

    /// Calculates the number of tiles along the x-axis.
    pub fn tile_count_x(&self) -> usize {
        (self.width + self.tile_size - 1) / self.tile_size
    }

    /// Calculates the number of tiles along the y-axis.
    pub fn tile_count_y(&self) -> usize {
        (self.height + self.tile_size - 1) / self.tile_size
    }

    /// Calculates the index of the tile at the specified coordinates.
    pub fn tile_index(&self, x: usize, y: usize) -> Option<usize> {
        if x < self.width && y < self.height {
            Some(y * self.tile_count_x() + x)
        } else {
            None
        }
    }

    /// Creates a bitmask representing the dirty state of the tile at the specified coordinates.
    pub fn dirty_bitmask(&self, x: usize, y: usize) -> Option<usize> {
        self.tile_index(x, y).map(|index| 1 << index)
    }
}
