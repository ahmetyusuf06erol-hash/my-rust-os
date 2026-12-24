pub struct MovingAverage {
    buffer: [u32; 8],
    index: usize,
    sum: u32,
    count: usize,
}

impl MovingAverage {
    /// Creates a new `MovingAverage` with a buffer size of 8.
    pub const fn new() -> Self {
        MovingAverage {
            buffer: [0; 8],
            index: 0,
            sum: 0,
            count: 0,
        }
    }

    /// Adds a new value to the moving average.
    pub fn push(&mut self, value: u32) {
        if self.count < 8 {
            self.count += 1;
        } else {
            self.sum -= self.buffer[self.index];
        }
        self.buffer[self.index] = value;
        self.sum += value;
        self.index = (self.index + 1) % 8;
    }

    /// Returns the current average of the values added so far.
    pub fn avg(&self) -> Option<u32> {
        if self.count == 0 {
            None
        } else {
            Some(self.sum / self.count as u32)
        }
    }

    /// Returns the peak value added so far.
    pub fn peak(&self) -> Option<u32> {
        if self.count == 0 {
            None
        } else {
            Some(*self.buffer.iter().max().unwrap())
        }
    }

    /// Returns the minimum value added so far.
    pub fn min(&self) -> Option<u32> {
        if self.count == 0 {
            None
        } else {
            Some(*self.buffer.iter().min().unwrap())
        }
    }

    /// Returns the sum of all values added so far.
    pub fn sum_values(&self) -> u32 {
        self.sum
    }
}
