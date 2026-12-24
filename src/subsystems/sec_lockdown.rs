#[repr(u8)]
pub enum KernelLockdownIntegrityLevel {
    None = 0,
    Integrity = 1,
    Confidentiality = 2,
    AllowsRawIO = 3,
}
