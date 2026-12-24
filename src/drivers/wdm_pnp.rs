#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PnpState {
    Detected,
    DriverBound,
    Started,
    Stopped,
    Removed,
}

#[derive(Copy, Clone)]
pub struct PnpNode {
    pub bus: u8,
    pub slot: u8,
    pub state: PnpState,
}

impl PnpNode {
    pub const fn new(bus: u8, slot: u8) -> Self {
        PnpNode {
            bus,
            slot,
            state: PnpState::Detected,
        }
    }

    pub fn start(&mut self) {
        if self.state == PnpState::Detected {
            self.state = PnpState::DriverBound;
        }
        if self.state == PnpState::DriverBound {
            self.state = PnpState::Started;
        }
    }

    pub fn stop(&mut self) {
        if self.state == PnpState::Started {
            self.state = PnpState::Stopped;
        }
    }
}
