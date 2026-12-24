#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ProcState {
    Empty,
    Ready,
    Running,
    Terminated,
}

#[derive(Copy, Clone)]
pub struct Process {
    pub pid: u32,
    pub state: ProcState,
    pub entry: u64,
    pub is_64bit: bool,
    pub name: [u8; 16],
}

pub struct ProcessTable {
    pub procs: [Process; 16],
    pub next_pid: u32,
}

impl ProcessTable {
    pub const fn new() -> Self {
        ProcessTable {
            procs: [Process {
                pid: 0,
                state: ProcState::Empty,
                entry: 0,
                is_64bit: false,
                name: [0; 16],
            }; 16],
            next_pid: 1,
        }
    }

    pub fn spawn(&mut self, name: &str, entry: u64, is_64bit: bool) -> Option<u32> {
        for proc in self.procs.iter_mut() {
            if proc.state == ProcState::Empty {
                let pid = self.next_pid;
                self.next_pid = self.next_pid.wrapping_add(1);
                proc.pid = pid;
                proc.state = ProcState::Ready;
                proc.entry = entry;
                proc.is_64bit = is_64bit;
                proc.name = [0; 16];
                let n = name.len().min(16);
                proc.name[..n].copy_from_slice(&name.as_bytes()[..n]);
                return Some(pid);
            }
        }
        None
    }

    pub fn active_count(&self) -> usize {
        self.procs
            .iter()
            .filter(|proc| proc.state == ProcState::Ready || proc.state == ProcState::Running)
            .count()
    }
}
