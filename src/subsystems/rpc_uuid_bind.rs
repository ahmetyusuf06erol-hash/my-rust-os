#[repr(C)]
pub struct DceRpcHeader {
    /// Version of the RPC protocol
    ver: u8,
    /// Type of the RPC packet
    ptype: u8,
    /// Call identifier
    call_id: u32,
    /// Fragment length
    frag_len: u32,
}

impl DceRpcHeader {
    /// Validates the RPC header
    pub fn validate(&self) -> bool {
        self.ver == 5 && self.ptype == 11
    }

    /// Returns the call identifier
    pub fn call_id(&self) -> u32 {
        self.call_id
    }

    /// Checks if the fragment length is within a reasonable range
    pub fn is_frag_len_valid(&self) -> bool {
        self.frag_len > 0 && self.frag_len < 1024 * 1024
    }

    /// Creates a new DceRpcHeader with default values
    pub fn new() -> Self {
        DceRpcHeader {
            ver: 5,
            ptype: 11,
            call_id: 0,
            frag_len: 0,
        }
    }
}
