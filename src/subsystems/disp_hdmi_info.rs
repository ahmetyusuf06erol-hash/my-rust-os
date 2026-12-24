/// HDMI AVI Infoframe header
pub const AVI_INFOFRAME_HEADER: [u8; 4] = [0x82, 0x04, 0x00, 0x00];

/// Represents the aspect ratio of a video signal
pub enum AspectRatio {
    /// 4:3 aspect ratio
    Aspect4x3,
    /// 16:9 aspect ratio
    Aspect16x9,
    /// 21:9 aspect ratio
    Aspect21x9,
}

impl AspectRatio {
    /// Converts the aspect ratio to its corresponding code
    pub fn to_code(&self) -> u8 {
        match self {
            AspectRatio::Aspect4x3 => 0x00,
            AspectRatio::Aspect16x9 => 0x01,
            AspectRatio::Aspect21x9 => 0x02,
        }
    }

    /// Creates an AspectRatio from a code
    pub fn from_code(code: u8) -> Option<AspectRatio> {
        match code {
            0x00 => Some(AspectRatio::Aspect4x3),
            0x01 => Some(AspectRatio::Aspect16x9),
            0x02 => Some(AspectRatio::Aspect21x9),
            _ => None,
        }
    }

    /// Checks if the aspect ratio is valid
    pub fn is_valid(&self) -> bool {
        matches!(self, AspectRatio::Aspect4x3 | AspectRatio::Aspect16x9 | AspectRatio::Aspect21x9)
    }
}
