/// Represents an RGB LED with up to 4 zones.
pub struct RGBLED {
    /// Array of colors for each zone.
    zones: [u32; 4],
    /// Brightness level of the LED.
    brightness: u8,
}

impl RGBLED {
    /// Creates a new RGBLED with all zones off and full brightness.
    pub fn new() -> Self {
        RGBLED {
            zones: [0; 4],
            brightness: 100,
        }
    }

    /// Sets the color of a specific zone.
    /// 
    /// # Arguments
    /// 
    /// * `zone` - The zone to set the color for (0-3).
    /// * `color` - The color to set (32-bit RGB value).
    /// 
    /// # Safety
    /// 
    /// This method does not perform bounds checks. Ensure `zone` is within 0-3.
    pub unsafe fn set_zone_unchecked(&mut self, zone: usize, color: u32) {
        self.zones[zone] = color;
    }

    /// Sets the color of a specific zone safely.
    /// 
    /// # Arguments
    /// 
    /// * `zone` - The zone to set the color for (0-3).
    /// * `color` - The color to set (32-bit RGB value).
    /// 
    /// # Errors
    /// 
    /// Returns `None` if `zone` is out of bounds.
    pub fn set_zone(&mut self, zone: usize, color: u32) -> Option<()> {
        if zone < 4 {
            self.zones[zone] = color;
            Some(())
        } else {
            None
        }
    }

    /// Turns off all zones.
    pub fn all_off(&mut self) {
        self.zones = [0; 4];
    }
}
