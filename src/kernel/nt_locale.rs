pub const LOCALE_EN_US: u32 = 0x0409;
pub const LOCALE_TR_TR: u32 = 0x041F;
pub const CP_UTF8: u32 = 65001;
pub const CP_ACP: u32 = 0;

pub fn locale_name(lcid: u32) -> &'static str {
    match lcid {
        0x0409 => "en-US",
        0x041F => "tr-TR",
        _ => "und",
    }
}
