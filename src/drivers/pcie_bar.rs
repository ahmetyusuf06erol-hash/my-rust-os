#[derive(Copy, Clone, PartialEq, Eq)]
pub enum BarKind {
    Memory32,
    Memory64,
    IoPort,
}

#[derive(Copy, Clone)]
pub struct PciBar {
    pub kind: BarKind,
    pub base: u64,
    pub prefetchable: bool,
}

pub const fn decode_bar32(raw: u32) -> PciBar {
    let prefetchable = raw & 0x00000008 != 0;
    let kind = if raw & 0x00000006 == 0 {
        BarKind::IoPort
    } else if raw & 0x00000006 == 0x00000006 {
        BarKind::Memory64
    } else {
        BarKind::Memory32
    };
    let base = (raw & 0xFFFFFFF0) as u64;
    PciBar { kind, base, prefetchable }
}
