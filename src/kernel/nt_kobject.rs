#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ObjType {
    Process,
    Thread,
    Event,
    Mutant,
    Timer,
}

#[derive(Copy, Clone)]
pub struct DispatcherHeader {
    pub kind: ObjType,
    pub signaled: bool,
}

impl DispatcherHeader {
    pub const fn new(kind: ObjType) -> Self {
        Self { kind, signaled: false }
    }
}
