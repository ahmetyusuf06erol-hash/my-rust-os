#[derive(Copy, Clone, PartialEq, Eq)]
pub enum SessionState {
    Locked,
    Active,
    Switching,
}

pub struct SessionSvc {
    pub state: SessionState,
    pub uid: u32,
}

impl SessionSvc {
    pub const fn new() -> Self {
        SessionSvc {
            state: SessionState::Locked,
            uid: 0,
        }
    }

    pub fn lock(&mut self) {
        self.state = SessionState::Locked;
    }

    pub fn unlock(&mut self, uid: u32) {
        if self.state == SessionState::Locked {
            self.state = SessionState::Active;
            self.uid = uid;
        }
    }
}
