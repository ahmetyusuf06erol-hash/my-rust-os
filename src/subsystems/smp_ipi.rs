pub const IPI_RESCHED: u8 = 0;
pub const IPI_TLB_SHOOTDOWN: u8 = 1;
pub const IPI_HALT: u8 = 2;

pub const ipi_name: &[&str] = &["Reschedule", "TLB Shootdown", "Halt"];
