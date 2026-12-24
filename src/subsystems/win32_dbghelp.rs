#[repr(C)]
pub struct StackFrame {
    pub ip: usize,
    pub sp: usize,
    pub bp: usize,
    pub frame_idx: usize,
    pub is_canonical_va: bool,
}

impl StackFrame {
    /// Creates a new StackFrame with default values.
    pub const fn new() -> Self {
        StackFrame {
            ip: 0,
            sp: 0,
            bp: 0,
            frame_idx: 0,
            is_canonical_va: false,
        }
    }

    /// Checks if the StackFrame is valid based on typical constraints.
    pub fn is_valid(&self) -> bool {
        self.ip != 0 && self.sp != 0 && self.bp != 0
    }
}
