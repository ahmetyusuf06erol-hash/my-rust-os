#[derive(Copy, Clone)]
pub struct JobObject {
    pub id: u32,
    pub active_procs: u32,
    pub max_procs: u32,
    pub max_mem_mb: u32,
}

impl JobObject {
    pub const fn new(id: u32, max_procs: u32, max_mem_mb: u32) -> Self {
        JobObject {
            id,
            active_procs: 0,
            max_procs,
            max_mem_mb,
        }
    }

    pub fn assign_process(&mut self) -> bool {
        if self.active_procs < self.max_procs {
            self.active_procs += 1;
            true
        } else {
            false
        }
    }

    pub fn release_process(&mut self) {
        if self.active_procs > 0 {
            self.active_procs -= 1;
        }
    }
}
