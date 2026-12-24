#[repr(C)]
#[derive(Copy, Clone)]
pub struct Peb64 {
    pub being_debugged: u8,
    pub image_base: u64,
    pub process_id: u32,
    pub os_major: u32,
    pub os_minor: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Teb64 {
    pub self_ptr: u64,
    pub peb_ptr: u64,
    pub thread_id: u32,
    pub last_error: u32,
}

impl Peb64 {
    pub const fn new(pid: u32, image_base: u64) -> Self {
        Peb64 {
            being_debugged: 0,
            image_base,
            process_id: pid,
            os_major: 0,
            os_minor: 0,
        }
    }
}

impl Teb64 {
    pub const fn new(tid: u32, peb_ptr: u64) -> Self {
        Teb64 {
            self_ptr: 0,
            peb_ptr,
            thread_id: tid,
            last_error: 0,
        }
    }
}
