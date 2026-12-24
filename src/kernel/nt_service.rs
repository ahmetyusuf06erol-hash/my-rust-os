#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ServiceState {
    Stopped,
    Running,
    Paused,
}

#[derive(Copy, Clone)]
pub struct ServiceEntry {
    pub used: bool,
    pub id: u32,
    pub state: ServiceState,
}

pub struct ServiceManager {
    entries: [ServiceEntry; 16],
}

impl ServiceManager {
    pub const fn new() -> Self {
        ServiceManager {
            entries: [ServiceEntry { used: false, id: 0, state: ServiceState::Stopped }; 16],
        }
    }

    pub fn register(&mut self, id: u32) -> bool {
        for entry in self.entries.iter_mut() {
            if !entry.used && entry.id == 0 {
                entry.used = true;
                entry.id = id;
                entry.state = ServiceState::Stopped;
                return true;
            }
        }
        false
    }

    pub fn start(&mut self, id: u32) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id && e.used) {
            if entry.state == ServiceState::Stopped {
                entry.state = ServiceState::Running;
                return true;
            }
        }
        false
    }

    pub fn stop(&mut self, id: u32) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id && e.used) {
            if entry.state == ServiceState::Running {
                entry.state = ServiceState::Stopped;
                return true;
            }
        }
        false
    }

    pub fn state(&self, id: u32) -> Option<ServiceState> {
        self.entries.iter().find(|e| e.id == id && e.used).map(|e| e.state)
    }
}
