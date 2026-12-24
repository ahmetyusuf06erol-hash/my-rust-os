pub const REG_NONE: u32 = 0;
pub const REG_SZ: u32 = 1;
pub const REG_BINARY: u32 = 3;
pub const REG_DWORD: u32 = 4;
pub const REG_QWORD: u32 = 11;

pub fn reg_type_name(t: u32) -> &'static str {
    match t {
        REG_NONE => "REG_NONE",
        REG_SZ => "REG_SZ",
        REG_BINARY => "REG_BINARY",
        REG_DWORD => "REG_DWORD",
        REG_QWORD => "REG_QWORD",
        _ => "UNKNOWN",
    }
}
