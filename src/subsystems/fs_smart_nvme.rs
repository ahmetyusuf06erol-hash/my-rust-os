use core::convert::TryInto;

/// Represents the SMART health status of an NVMe drive.
pub struct NVMeSMARTHealth {
    /// Temperature in Celsius.
    pub temp_c: u8,
    /// Spare percentage.
    pub spare_pct: u8,
    /// Wear percentage.
    pub wear_pct: u8,
}

impl NVMeSMARTHealth {
    /// Creates a new NVMeSMARTHealth instance.
    pub fn new(temp_c: u8, spare_pct: u8, wear_pct: u8) -> Self {
        NVMeSMARTHealth {
            temp_c,
            spare_pct,
            wear_pct,
        }
    }

    /// Checks if the NVMe drive is healthy based on the SMART attributes.
    pub fn is_healthy(&self) -> bool {
        self.temp_c < 70 && self.spare_pct > 10 && self.wear_pct > 5
    }
}

/// Evaluates the health of an NVMe drive based on the provided SMART attributes.
pub fn evaluate_nvme_health(temp_c: u8, spare_pct: u8, wear_pct: u8) -> bool {
    NVMeSMARTHealth::new(temp_c, spare_pct, wear_pct).is_healthy()
}

/// Converts a temperature in Celsius to a spare percentage.
pub fn temp_to_spare(temp_c: u8) -> u8 {
    // Simplified conversion for demonstration purposes
    temp_c.saturating_sub(30).min(100)
}

/// Converts a wear percentage to a temperature in Celsius.
pub fn wear_to_temp(wear_pct: u8) -> u8 {
    // Simplified conversion for demonstration purposes
    wear_pct.saturating_mul(2).min(100)
}
