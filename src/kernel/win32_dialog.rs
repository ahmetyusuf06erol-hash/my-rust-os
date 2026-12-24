pub const MB_OK: u32 = 0;
pub const MB_OKCANCEL: u32 = 1;
pub const MB_YESNO: u32 = 4;
pub const IDOK: i32 = 1;
pub const IDCANCEL: i32 = 2;
pub const IDYES: i32 = 6;
pub const IDNO: i32 = 7;

pub fn default_button_result(flags: u32) -> i32 {
    match flags {
        MB_OK => IDOK,
        MB_OKCANCEL => IDOK,
        MB_YESNO => IDYES,
        _ => IDCANCEL,
    }
}
