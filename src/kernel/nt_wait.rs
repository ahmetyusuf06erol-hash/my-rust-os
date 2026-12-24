pub const WAIT_OBJECT_0: u32 = 0;
pub const WAIT_TIMEOUT: u32 = 0x102;
pub const WAIT_FAILED: u32 = 0xFFFF_FFFF;

pub fn check_wait_any(signals: &[bool]) -> u32 {
    signals.iter().position(|&s| s).map_or(WAIT_TIMEOUT, |i| WAIT_OBJECT_0 + i as u32)
}

pub fn check_wait_all(signals: &[bool]) -> u32 {
    if signals.iter().all(|&s| s) {
        WAIT_OBJECT_0
    } else {
        WAIT_TIMEOUT
    }
}
