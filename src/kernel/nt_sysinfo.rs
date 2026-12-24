pub const SYS_BASIC_INFO: u32 = 0;
pub const SYS_PROCESS_INFO: u32 = 5;
pub const SYS_PERF_INFO: u32 = 2;

pub fn sysinfo_name(cls: u32) -> &'static str {
    match cls {
        SYS_BASIC_INFO => "SYS_BASIC_INFO",
        SYS_PROCESS_INFO => "SYS_PROCESS_INFO",
        SYS_PERF_INFO => "SYS_PERF_INFO",
        _ => "UNKNOWN",
    }
}
