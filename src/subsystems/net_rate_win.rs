use core::time::Duration;

/// BandwidthMeter tracks network bandwidth usage.
pub struct BandwidthMeter {
    bytes_sec: u64,
    peak_bps: u64,
    record_bytes: u64,
    last_record: Duration,
}

impl BandwidthMeter {
    /// Creates a new BandwidthMeter.
    pub fn new() -> Self {
        BandwidthMeter {
            bytes_sec: 0,
            peak_bps: 0,
            record_bytes: 0,
            last_record: Duration::ZERO,
        }
    }

    /// Updates the bandwidth meter with the current byte count and time.
    pub fn update(&mut self, bytes: u64, now: Duration) {
        if now > self.last_record {
            let elapsed = now - self.last_record;
            self.bytes_sec = bytes * 8 / elapsed.as_secs();
            if self.bytes_sec > self.peak_bps {
                self.peak_bps = self.bytes_sec;
            }
            self.record_bytes = bytes;
            self.last_record = now;
        }
    }

    /// Returns the current bytes per second.
    pub fn get_bytes_sec(&self) -> u64 {
        self.bytes_sec
    }

    /// Returns the peak bits per second recorded.
    pub fn get_peak_bps(&self) -> u64 {
        self.peak_bps
    }

    /// Returns the bytes recorded since the last update.
    pub fn get_record_bytes(&self) -> u64 {
        self.record_bytes
    }

    /// Returns the current bandwidth in kilobits per second.
    pub fn get_kbps(&self) -> f64 {
        self.bytes_sec as f64 / 1024.0
    }
}
