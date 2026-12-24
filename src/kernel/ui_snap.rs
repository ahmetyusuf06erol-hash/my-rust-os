#[derive(Copy, Clone, PartialEq, Eq)]
pub enum SnapZone {
    None,
    LeftHalf,
    RightHalf,
    Maximize,
}

pub const fn detect_snap(mx: i32, my: i32, sw: i32) -> SnapZone {
    const SNAP_WIDTH: i32 = 100;
    const SNAP_HEIGHT: i32 = 100;

    if mx < SNAP_WIDTH {
        SnapZone::LeftHalf
    } else if mx > sw - SNAP_WIDTH {
        SnapZone::RightHalf
    } else if my < SNAP_HEIGHT {
        SnapZone::Maximize
    } else {
        SnapZone::None
    }
}
