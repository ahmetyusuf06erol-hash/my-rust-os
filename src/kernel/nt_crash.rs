pub const IRQL_NOT_LESS_OR_EQUAL: u32 = 0x0A;
pub const PAGE_FAULT_IN_NONPAGED_AREA: u32 = 0x50;
pub const CRITICAL_PROCESS_DIED: u32 = 0xEF;

pub fn bugcheck_name(code: u32) -> &'static str {
    match code {
        IRQL_NOT_LESS_OR_EQUAL => "IRQL_NOT_LESS_OR_EQUAL",
        PAGE_FAULT_IN_NONPAGED_AREA => "PAGE_FAULT_IN_NONPAGED_AREA",
        CRITICAL_PROCESS_DIED => "CRITICAL_PROCESS_DIED",
        _ => "UNKNOWN",
    }
}
