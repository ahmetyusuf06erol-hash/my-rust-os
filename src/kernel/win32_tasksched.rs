#[derive(Copy, Clone)]
pub struct SchedTask {
    pub used: bool,
    pub id: u32,
    pub interval_ms: u32,
    pub last_run: u64,
}

pub struct TaskSched {
    tasks: [SchedTask; 8],
}

impl TaskSched {
    pub const fn new() -> Self {
        TaskSched {
            tasks: [SchedTask { used: false, id: 0, interval_ms: 0, last_run: 0 }; 8],
        }
    }

    pub fn add(&mut self, id: u32, interval_ms: u32) -> bool {
        for task in self.tasks.iter_mut() {
            if !task.used {
                *task = SchedTask { used: true, id, interval_ms, last_run: 0 };
                return true;
            }
        }
        false
    }

    pub fn due_count(&self, now_ms: u64) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.used && now_ms - task.last_run >= task.interval_ms as u64)
            .count()
    }
}
