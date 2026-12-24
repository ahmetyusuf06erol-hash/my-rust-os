#[derive(Copy, Clone)]
pub struct OsVersionInfo {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub platform_id: u32,
}

impl OsVersionInfo {
    pub const fn aurora_nt_compat() -> Self {
        OsVersionInfo {
            major: 10,
            minor: 0,
            build: 22631,
            platform_id: 2,
        }
    }

    pub const fn is_win10_or_newer(&self) -> bool {
        self.major >= 10
    }
}
