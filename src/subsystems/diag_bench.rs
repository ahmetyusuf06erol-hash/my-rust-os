use core::time::Duration;

/// Represents statistics for benchmarking.
pub struct BenchmarkStats {
    /// Minimum sample value.
    min: u64,
    /// Maximum sample value.
    max: u64,
    /// Sum of all sample values.
    sum: u64,
    /// Number of samples.
    count: u64,
}

impl BenchmarkStats {
    /// Creates a new `BenchmarkStats` instance with initial values.
    pub const fn new() -> Self {
        BenchmarkStats {
            min: u64::MAX,
            max: 0,
            sum: 0,
            count: 0,
        }
    }

    /// Adds a sample to the statistics.
    pub fn add_sample(&mut self, sample: u64) {
        self.min = self.min.min(sample);
        self.max = self.max.max(sample);
        self.sum += sample;
        self.count += 1;
    }

    /// Calculates the average of the samples.
    pub fn avg(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.sum as f64 / self.count as f64
        }
    }

    /// Calculates the operations per second based on the duration.
    pub fn ops_per_sec(&self, duration: Duration) -> f64 {
        if duration.as_secs_f64() == 0.0 {
            0.0
        } else {
            self.count as f64 / duration.as_secs_f64()
        }
    }
}
