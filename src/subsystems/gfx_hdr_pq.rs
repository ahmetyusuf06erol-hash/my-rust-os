#[repr(C)]
pub struct HDR10Metadata {
    pub max_cll: u16,
    pub max_fall: u16,
    pub min_nits_x10000: u32,
    pub is_hdr10_valid: bool,
}

impl HDR10Metadata {
    /// Creates a new HDR10Metadata instance with default values.
    pub const fn new() -> Self {
        HDR10Metadata {
            max_cll: 0,
            max_fall: 0,
            min_nits_x10000: 0,
            is_hdr10_valid: false,
        }
    }

    /// Validates the HDR10 metadata based on typical ranges.
    pub fn validate(&mut self) -> bool {
        self.is_hdr10_valid = self.max_cll > 0 && self.max_fall > 0 && self.min_nits_x10000 > 0;
        self.is_hdr10_valid
    }
}
