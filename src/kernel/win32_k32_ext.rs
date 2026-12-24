// Extended Microsoft x64 (`extern "win64"`) kernel32.dll ABI runtime
// Backed by AuroraOS NT TLS, LastError, Heap, and Virtual Memory subsystems.

use crate::kernel::cpu::read_tsc;
use crate::kernel::nt_tls::TlsTable;
use core::ptr::addr_of_mut;

const VMEM_POOL_SIZE: usize = 65536;
static mut LAST_ERROR: u32 = 0;
static mut GLOBAL_TLS: TlsTable = TlsTable::new();
static mut VMEM_POOL: [u8; VMEM_POOL_SIZE] = [0u8; VMEM_POOL_SIZE];
static mut VMEM_OFFSET: usize = 0;

pub extern "win64" fn k32_get_last_error() -> u32 {
    unsafe { LAST_ERROR }
}

pub extern "win64" fn k32_set_last_error(err: u32) {
    unsafe {
        LAST_ERROR = err;
    }
}

pub extern "win64" fn k32_get_current_process_id() -> u32 {
    1004 // AuroraOS active Win64 process PID
}

pub extern "win64" fn k32_get_current_thread_id() -> u32 {
    1008 // Primary Win64 thread TID
}

pub extern "win64" fn k32_tls_alloc() -> u32 {
    unsafe {
        let tbl = &mut *addr_of_mut!(GLOBAL_TLS);
        tbl.tls_alloc()
    }
}

pub extern "win64" fn k32_tls_set_value(slot: u32, val: u64) -> u32 {
    unsafe {
        let tbl = &mut *addr_of_mut!(GLOBAL_TLS);
        if tbl.tls_set(slot, val) { 1 } else { 0 }
    }
}

pub extern "win64" fn k32_tls_get_value(slot: u32) -> u64 {
    unsafe {
        let tbl = &mut *addr_of_mut!(GLOBAL_TLS);
        tbl.tls_get(slot)
    }
}

pub extern "win64" fn k32_get_process_heap() -> u64 {
    0x0000_0000_00AA_0001 // AuroraOS default process heap handle
}

pub extern "win64" fn k32_virtual_alloc(
    _addr: u64,
    size: usize,
    _alloc_type: u32,
    _protect: u32,
) -> u64 {
    if size == 0 {
        return 0;
    }
    let aligned = (size + 15) & !15;
    unsafe {
        if VMEM_OFFSET + aligned > VMEM_POOL_SIZE {
            LAST_ERROR = 8; // ERROR_NOT_ENOUGH_MEMORY
            return 0;
        }
        let base = addr_of_mut!(VMEM_POOL) as *mut u8;
        let ptr = base.add(VMEM_OFFSET);
        core::ptr::write_bytes(ptr, 0, aligned);
        VMEM_OFFSET += aligned;
        ptr as u64
    }
}

pub extern "win64" fn k32_heap_alloc(_heap: u64, _flags: u32, bytes: usize) -> u64 {
    k32_virtual_alloc(0, bytes, 0x3000, 0x04)
}

pub extern "win64" fn k32_heap_free(_heap: u64, _flags: u32, _ptr: u64) -> u32 {
    1 // TRUE
}

pub extern "win64" fn k32_virtual_free(_addr: u64, _size: usize, _free_type: u32) -> u32 {
    1 // TRUE
}

pub extern "win64" fn k32_sleep(ms: u32) {
    let start = read_tsc();
    let ticks = (ms as u64).saturating_mul(100_000);
    while read_tsc().wrapping_sub(start) < ticks {
        core::hint::spin_loop();
    }
}

pub extern "win64" fn k32_lstrlen_a(s: *const u8) -> i32 {
    if s.is_null() {
        return 0;
    }
    let mut len = 0usize;
    unsafe {
        while len < 4096 && *s.add(len) != 0 {
            len += 1;
        }
    }
    len as i32
}

static CMD_LINE_A: &[u8] = b"C:\\APPS\\AURORA.EXE\0";
static mut LAST_EXIT_CODE: u32 = 0;

pub extern "win64" fn k32_get_module_handle_a(_name: *const u8) -> u64 {
    0x0000_0001_4000_0000
}

pub extern "win64" fn k32_get_command_line_a() -> *const u8 {
    CMD_LINE_A.as_ptr()
}

pub extern "win64" fn k32_query_performance_counter(out: *mut i64) -> u32 {
    if !out.is_null() {
        unsafe { *out = read_tsc() as i64; }
    }
    1
}

pub extern "win64" fn k32_query_performance_frequency(out: *mut i64) -> u32 {
    if !out.is_null() {
        unsafe { *out = 2_400_000_000; } // 2.4 GHz nominal
    }
    1
}

pub extern "win64" fn k32_is_debugger_present() -> u32 {
    0
}

pub extern "win64" fn k32_get_current_process() -> u64 {
    u64::MAX // (HANDLE)-1
}

pub extern "win64" fn k32_get_current_thread() -> u64 {
    u64::MAX - 1 // (HANDLE)-2
}

pub extern "win64" fn k32_exit_process(code: u32) {
    unsafe { LAST_EXIT_CODE = code; }
}

pub extern "win64" fn msvcrt_strlen(s: *const u8) -> usize {
    if s.is_null() {
        return 0;
    }
    let mut n = 0usize;
    unsafe {
        while n < 65536 && *s.add(n) != 0 {
            n += 1;
        }
    }
    n
}

pub extern "win64" fn msvcrt_memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if !dst.is_null() && !src.is_null() && n > 0 {
        unsafe { core::ptr::copy_nonoverlapping(src, dst, n); }
    }
    dst
}

pub extern "win64" fn msvcrt_memset(dst: *mut u8, val: i32, n: usize) -> *mut u8 {
    if !dst.is_null() && n > 0 {
        unsafe { core::ptr::write_bytes(dst, val as u8, n); }
    }
    dst
}

pub extern "win64" fn msvcrt_memcmp(a: *const u8, b: *const u8, n: usize) -> i32 {
    if a.is_null() || b.is_null() {
        return 0;
    }
    for i in 0..n {
        let ba = unsafe { *a.add(i) };
        let bb = unsafe { *b.add(i) };
        if ba != bb {
            return (ba as i32) - (bb as i32);
        }
    }
    0
}

pub fn resolve_msvcrt(func: &str) -> Option<u64> {
    if func.eq_ignore_ascii_case("strlen") {
        Some(msvcrt_strlen as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("memcpy") {
        Some(msvcrt_memcpy as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("memset") {
        Some(msvcrt_memset as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("memcmp") {
        Some(msvcrt_memcmp as *const () as usize as u64)
    } else {
        None
    }
}

pub fn resolve_extended_k32(func: &str) -> Option<u64> {
    if func.eq_ignore_ascii_case("GetLastError") {
        Some(k32_get_last_error as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("SetLastError") {
        Some(k32_set_last_error as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("GetCurrentProcessId") {
        Some(k32_get_current_process_id as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("GetCurrentThreadId") {
        Some(k32_get_current_thread_id as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("GetCurrentProcess") {
        Some(k32_get_current_process as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("GetCurrentThread") {
        Some(k32_get_current_thread as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("GetModuleHandleA") {
        Some(k32_get_module_handle_a as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("GetCommandLineA") {
        Some(k32_get_command_line_a as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("QueryPerformanceCounter") {
        Some(k32_query_performance_counter as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("QueryPerformanceFrequency") {
        Some(k32_query_performance_frequency as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("IsDebuggerPresent") {
        Some(k32_is_debugger_present as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("ExitProcess") {
        Some(k32_exit_process as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("TlsAlloc") {
        Some(k32_tls_alloc as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("TlsSetValue") {
        Some(k32_tls_set_value as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("TlsGetValue") {
        Some(k32_tls_get_value as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("GetProcessHeap") {
        Some(k32_get_process_heap as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("VirtualAlloc") {
        Some(k32_virtual_alloc as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("VirtualFree") {
        Some(k32_virtual_free as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("HeapAlloc") {
        Some(k32_heap_alloc as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("HeapFree") {
        Some(k32_heap_free as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("Sleep") {
        Some(k32_sleep as *const () as usize as u64)
    } else if func.eq_ignore_ascii_case("lstrlenA") {
        Some(k32_lstrlen_a as *const () as usize as u64)
    } else {
        None
    }
}
