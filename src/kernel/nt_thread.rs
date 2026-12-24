#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ThreadState {
    Free,
    Ready,
    Running,
    Exited,
}

#[derive(Copy, Clone)]
pub struct ThreadEntry {
    pub tid: u32,
    pub pid: u32,
    pub entry: u64,
    pub exit_code: u32,
    pub state: ThreadState,
}

pub struct ThreadTable {
    pub threads: [ThreadEntry; 32],
    pub next_tid: u32,
}

impl ThreadTable {
    pub const fn new() -> Self {
        ThreadTable {
            threads: [ThreadEntry {
                tid: 0,
                pid: 0,
                entry: 0,
                exit_code: 0,
                state: ThreadState::Free,
            }; 32],
            next_tid: 1,
        }
    }

    pub fn create_thread(&mut self, pid: u32, entry: u64) -> Option<u32> {
        for thread in self.threads.iter_mut() {
            if thread.state == ThreadState::Free {
                thread.tid = self.next_tid;
                thread.pid = pid;
                thread.entry = entry;
                thread.exit_code = 0;
                thread.state = ThreadState::Ready;
                self.next_tid = self.next_tid.wrapping_add(1);
                return Some(thread.tid);
            }
        }
        None
    }

    pub fn exit_thread(&mut self, tid: u32, code: u32) -> bool {
        for thread in self.threads.iter_mut() {
            if thread.tid == tid {
                if thread.state == ThreadState::Running {
                    thread.state = ThreadState::Exited;
                    thread.exit_code = code;
                    return true;
                }
            }
        }
        false
    }

    pub fn active_count(&self) -> usize {
        self.threads
            .iter()
            .filter(|&thread| thread.state == ThreadState::Ready || thread.state == ThreadState::Running)
            .count()
    }
}
