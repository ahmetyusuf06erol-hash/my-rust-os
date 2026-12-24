use core::num::NonZeroU32;

/// Represents the timing parameters for a CRTC (Cathode Ray Tube Controller).
#[derive(Debug, Clone, Copy)]
pub struct CrtcTiming {
    /// Horizontal active pixels.
    pub hactive: NonZeroU32,
    /// Vertical active lines.
    pub vactive: NonZeroU32,
    /// Refresh rate in Hz.
    pub refresh_hz: NonZeroU32,
    /// Pixel clock speed in kHz.
    pub pixel_clock_khz: NonZeroU32,
}

impl CrtcTiming {
    /// Returns the CRTC timing for 1080p at 60Hz.
    pub const fn mode_1080p60() -> CrtcTiming {
        CrtcTiming {
            hactive: NonZeroU32::new(1920).unwrap(),
            vactive: NonZeroU32::new(1080).unwrap(),
            refresh_hz: NonZeroU32::new(60).unwrap(),
            pixel_clock_khz: NonZeroU32::new(148500).unwrap(),
        }
    }

    /// Returns the CRTC timing for 720p at 60Hz.
    pub const fn mode_720p60() -> CrtcTiming {
        CrtcTiming {
            hactive: NonZeroU32::new(1280).unwrap(),
            vactive: NonZeroU32::new(720).unwrap(),
            refresh_hz: NonZeroU32::new(60).unwrap(),
            pixel_clock_khz: NonZeroU32::new(74250).unwrap(),
        }
    }

    /// Returns the CRTC timing for 480p at 60Hz.
    pub const fn mode_480p60() -> CrtcTiming {
        CrtcTiming {
            hactive: NonZeroU32::new(640).unwrap(),
            vactive: NonZeroU32::new(480).unwrap(),
            refresh_hz: NonZeroU32::new(60).unwrap(),
            pixel_clock_khz: NonZeroU32::new(25200).unwrap(),
        }
    }
}
