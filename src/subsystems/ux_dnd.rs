#[derive(Debug, Copy, Clone)]
pub enum PayloadState {
    /// The drag and drop operation is active.
    Active,
    /// The drag and drop operation originates from a window.
    SrcWin,
    /// The drag and drop operation involves a specific item identified by an ID.
    ItemId(u32),
    /// The starting X coordinate of the drag and drop operation.
    StartX(i32),
    /// The starting Y coordinate of the drag and drop operation.
    StartY(i32),
    /// The drag and drop operation has begun.
    Begin,
    /// The drag and drop operation has been dropped.
    Drop,
    /// The drag and drop operation has been canceled.
    Cancel,
}

impl PayloadState {
    /// Returns true if the payload state is Active.
    pub fn is_active(&self) -> bool {
        matches!(self, PayloadState::Active)
    }

    /// Returns true if the payload state is Begin.
    pub fn is_begin(&self) -> bool {
        matches!(self, PayloadState::Begin)
    }
}
