#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PowerState {
    S0Working,
    S3Sleep,
    S4Hibernate,
    S5Shutdown,
}

pub struct PowerManager {
    pub state: PowerState,
    pub ac_online: bool,
    pub battery_pct: u8,
}

impl PowerManager {
    pub const fn new() -> Self {
        PowerManager {
            state: PowerState::S0Working,
            ac_online: true,
            battery_pct: 100,
        }
    }

    pub fn transition(&mut self, next: PowerState) -> bool {
        match (self.state, next) {
            (PowerState::S0Working, PowerState::S3Sleep) | (PowerState::S3Sleep, PowerState::S0Working) => {
                self.state = next;
                true
            }
            (PowerState::S0Working, PowerState::S4Hibernate) | (PowerState::S4Hibernate, PowerState::S0Working) => {
                self.state = next;
                true
            }
            (PowerState::S0Working, PowerState::S5Shutdown) | (PowerState::S5Shutdown, PowerState::S0Working) => {
                self.state = next;
                true
            }
            _ => false,
        }
    }

    pub fn state_name(&self) -> &'static str {
        match self.state {
            PowerState::S0Working => "S0 Working",
            PowerState::S3Sleep => "S3 Sleep",
            PowerState::S4Hibernate => "S4 Hibernate",
            PowerState::S5Shutdown => "S5 Shutdown",
        }
    }
}
