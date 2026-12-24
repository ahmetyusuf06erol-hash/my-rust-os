use core::fmt;

const QH_STATUS_ACTIVE: u32 = 1 << 0;
const QH_STATUS_ERROR: u32 = 1 << 1;
const QH_STATUS_HALTED: u32 = 1 << 2;
const QH_STATUS_STALL: u32 = 1 << 3;
const QH_STATUS_NAK: u32 = 1 << 4;
const QH_STATUS_ACK: u32 = 1 << 5;
const QH_STATUS_MISSED: u32 = 1 << 6;
const QH_STATUS_SPLIT: u32 = 1 << 7;
const QH_STATUS_SPLIT_STALL: u32 = 1 << 8;
const QH_STATUS_SPLIT_MISSED: u32 = 1 << 9;
const QH_STATUS_SPLIT_NAK: u32 = 1 << 10;
const QH_STATUS_SPLIT_ACK: u32 = 1 << 11;
const QH_STATUS_SPLIT_ERROR: u32 = 1 << 12;
const QH_STATUS_SPLIT_HALTED: u32 = 1 << 13;

#[derive(Debug)]
enum QHStatus {
    Active,
    Error,
    Halted,
    Stall,
    NAK,
    ACK,
    Missed,
    Split,
    SplitStall,
    SplitMissed,
    SplitNAK,
    SplitACK,
    SplitError,
    SplitHalted,
    Unknown(u32),
}

impl fmt::Display for QHStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QHStatus::Active => write!(f, "Active"),
            QHStatus::Error => write!(f, "Error"),
            QHStatus::Halted => write!(f, "Halted"),
            QHStatus::Stall => write!(f, "Stall"),
            QHStatus::NAK => write!(f, "NAK"),
            QHStatus::ACK => write!(f, "ACK"),
            QHStatus::Missed => write!(f, "Missed"),
            QHStatus::Split => write!(f, "Split"),
            QHStatus::SplitStall => write!(f, "SplitStall"),
            QHStatus::SplitMissed => write!(f, "SplitMissed"),
            QHStatus::SplitNAK => write!(f, "SplitNAK"),
            QHStatus::SplitACK => write!(f, "SplitACK"),
            QHStatus::SplitError => write!(f, "SplitError"),
            QHStatus::SplitHalted => write!(f, "SplitHalted"),
            QHStatus::Unknown(status) => write!(f, "Unknown(0x{:X})", status),
        }
    }
}

fn decode_qh_status(status: u32) -> QHStatus {
    match status {
        QH_STATUS_ACTIVE => QHStatus::Active,
        QH_STATUS_ERROR => QHStatus::Error,
        QH_STATUS_HALTED => QHStatus::Halted,
        QH_STATUS_STALL => QHStatus::Stall,
        QH_STATUS_NAK => QHStatus::NAK,
        QH_STATUS_ACK => QHStatus::ACK,
        QH_STATUS_MISSED => QHStatus::Missed,
        QH_STATUS_SPLIT => QHStatus::Split,
        QH_STATUS_SPLIT_STALL => QHStatus::SplitStall,
        QH_STATUS_SPLIT_MISSED => QHStatus::SplitMissed,
        QH_STATUS_SPLIT_NAK => QHStatus::SplitNAK,
        QH_STATUS_SPLIT_ACK => QHStatus::SplitACK,
        QH_STATUS_SPLIT_ERROR => QHStatus::SplitError,
        QH_STATUS_SPLIT_HALTED => QHStatus::SplitHalted,
        _ => QHStatus::Unknown(status),
    }
}
