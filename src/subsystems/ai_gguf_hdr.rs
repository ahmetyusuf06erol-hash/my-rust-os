use core::slice;

#[derive(Debug, PartialEq)]
pub struct GGUFHeader {
    pub version: u32,
    pub tensor_count: u64,
    pub kv_count: u64,
}

impl GGUFHeader {
    /// Parses a GGUF header from a byte slice.
    /// 
    /// # Errors
    /// 
    /// Returns an error if the data is too short or the magic number is invalid.
    pub fn from_bytes(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < 24 {
            return Err("Data too short for GGUF header");
        }

        let magic = &data[0..4];
        if magic != b"GGUF" {
            return Err("Invalid GGUF magic number");
        }

        let version = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let tensor_count = u64::from_le_bytes(data[8..16].try_into().unwrap());
        let kv_count = u64::from_le_bytes(data[16..24].try_into().unwrap());

        Ok(GGUFHeader {
            version,
            tensor_count,
            kv_count,
        })
    }

    /// Parses a GGUF header from a byte slice.
    /// 
    /// # Errors
    /// 
    /// Returns an error if the data is too short or the magic number is invalid.
    pub fn parse(data: &[u8]) -> Result<Self, &'static str> {
        Self::from_bytes(data)
    }
}

/// Parses a GGUF header from a byte slice.
/// 
/// # Errors
/// 
/// Returns an error if the data is too short or the magic number is invalid.
pub fn parse_gguf_header(data: &[u8]) -> Result<GGUFHeader, &'static str> {
    GGUFHeader::from_bytes(data)
}
