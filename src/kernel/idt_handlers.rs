pub fn exception_name(vector: u8) -> &'static str {
    match vector {
        0 => "#DE",
        3 => "#BP",
        6 => "#UD",
        8 => "#DF",
        13 => "#GP",
        14 => "#PF",
        _ => "EXC",
    }
}

pub struct PageFaultFlags {
    pub present: bool,
    pub write: bool,
    pub user: bool,
    pub reserved: bool,
    pub instr_fetch: bool,
}

pub const fn decode_pf_error(code: u64) -> PageFaultFlags {
    PageFaultFlags {
        present: (code & 1) != 0,
        write: (code & 2) != 0,
        user: (code & 4) != 0,
        reserved: (code & 8) != 0,
        instr_fetch: (code & 16) != 0,
    }
}
