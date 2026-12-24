#[derive(Copy, Clone)]
pub struct TaskRow {
    pub active: bool,
    pub pid: u32,
    pub cpu_pct: u8,
    pub mem_kb: u32,
}

pub struct TaskManager {
    pub rows: [TaskRow; 8],
}

impl TaskManager {
    pub const fn new() -> Self {
        TaskManager {
            rows: [TaskRow { active: false, pid: 0, cpu_pct: 0, mem_kb: 0 }; 8],
        }
    }

    pub fn add_task(&mut self, pid: u32, cpu_pct: u8, mem_kb: u32) -> bool {
        for row in self.rows.iter_mut() {
            if !row.active {
                *row = TaskRow { active: true, pid, cpu_pct, mem_kb };
                return true;
            }
        }
        false
    }

    pub fn kill_pid(&mut self, pid: u32) -> bool {
        for row in self.rows.iter_mut() {
            if row.active && row.pid == pid {
                row.active = false;
                return true;
            }
        }
        false
    }

    pub fn total_mem_kb(&self) -> u32 {
        self.rows.iter().filter(|row| row.active).map(|row| row.mem_kb).sum()
    }
}
