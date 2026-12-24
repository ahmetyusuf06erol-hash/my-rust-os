use core::time::Duration;

const EPOCH_DIFF: u64 = 116444736000000000; // 1601-01-01T00:00:00Z to 1970-01-01T00:00:00Z

#[derive(Debug, Copy, Clone)]
pub struct FILETIME {
    pub dwLowDateTime: u32,
    pub dwHighDateTime: u32,
}

#[derive(Debug, Copy, Clone)]
pub struct SYSTEMTIME {
    pub wYear: u16,
    pub wMonth: u16,
    pub wDayOfWeek: u16,
    pub wDay: u16,
    pub wHour: u16,
    pub wMinute: u16,
    pub wSecond: u16,
    pub wMilliseconds: u16,
}

impl FILETIME {
    /// Converts a Unix timestamp to a FILETIME.
    pub fn from_unix_secs(secs: u64) -> Self {
        let total_100ns = secs * 1000000000 + EPOCH_DIFF * 100;
        FILETIME {
            dwLowDateTime: (total_100ns & 0xFFFFFFFF) as u32,
            dwHighDateTime: (total_100ns >> 32) as u32,
        }
    }
}

impl SYSTEMTIME {
    /// Checks if the SYSTEMTIME is valid.
    pub fn valid(&self) -> bool {
        self.wYear >= 1601 && self.wMonth > 0 && self.wMonth <= 12 && self.wDay > 0 && self.wDay <= 31
            && self.wHour < 24 && self.wMinute < 60 && self.wSecond < 60 && self.wMilliseconds < 1000
    }

    /// Converts a SYSTEMTIME to a FILETIME.
    pub fn to_filetime(&self) -> FILETIME {
        let total_100ns = self.to_unix_secs() * 1000000000 + EPOCH_DIFF * 100;
        FILETIME {
            dwLowDateTime: (total_100ns & 0xFFFFFFFF) as u32,
            dwHighDateTime: (total_100ns >> 32) as u32,
        }
    }

    /// Converts a SYSTEMTIME to a Unix timestamp.
    pub fn to_unix_secs(&self) -> u64 {
        let total_100ns = (self.wYear as u64 - 1601) * 365 * 24 * 60 * 60 * 1000000000
            + (self.wYear as u64 - 1601) / 4 * 24 * 60 * 60 * 1000000000
            + (self.wYear as u64 - 1601) / 100 * 24 * 60 * 60 * 1000000000
            + (self.wYear as u64 - 1601) / 400 * 24 * 60 * 60 * 1000000000
            + (self.wMonth as u64 - 1) * 30 * 24 * 60 * 60 * 1000000000
            + (self.wDay as u64 - 1) * 24 * 60 * 60 * 1000000000
            + self.wHour as u64 * 60 * 60 * 1000000000
            + self.wMinute as u64 * 60 * 1000000000
            + self.wSecond as u64 * 1000000000
            + self.wMilliseconds as u64 * 1000000;
        total_100ns / 1000000000
    }
}

/// Converts a FILETIME to a Unix timestamp.
pub fn unix_from_filetime(ft: FILETIME) -> u64 {
    let total_100ns = (ft.dwHighDateTime as u64) << 32 | ft.dwLowDateTime as u64;
    (total_100ns - EPOCH_DIFF * 100) / 1000000000
}
