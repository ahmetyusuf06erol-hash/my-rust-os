#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PfnState {
    Zeroed,
    Free,
    Standby,
    Active,
    Modified,
}

#[derive(Copy, Clone)]
pub struct PfnEntry {
    pub state: PfnState,
    pub ref_count: u16,
}

impl PfnEntry {
    pub const fn free() -> Self {
        PfnEntry {
            state: PfnState::Free,
            ref_count: 0,
        }
    }
}
