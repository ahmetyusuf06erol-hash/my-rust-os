use core::convert::TryFrom;

const STATUS_SUCCESS: u32 = 0x00000000;
const STATUS_PENDING: u32 = 0x00000103;
const STATUS_ACCESS_DENIED: u32 = 0xC0000022;
const STATUS_OBJECT_NAME_NOT_FOUND: u32 = 0xC0000034;
const STATUS_NO_MEMORY: u32 = 0xC0000017;
const STATUS_NOT_IMPLEMENTED: u32 = 0xC000001F;

/// Represents the status of an NT operation.
#[derive(Debug, PartialEq)]
enum NtStatus {
    Success,
    Pending,
    AccessDenied,
    ObjectNameNotFound,
    NoMemory,
    NotImplemented,
    Other(u32),
}

impl TryFrom<u32> for NtStatus {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            STATUS_SUCCESS => Ok(NtStatus::Success),
            STATUS_PENDING => Ok(NtStatus::Pending),
            STATUS_ACCESS_DENIED => Ok(NtStatus::AccessDenied),
            STATUS_OBJECT_NAME_NOT_FOUND => Ok(NtStatus::ObjectNameNotFound),
            STATUS_NO_MEMORY => Ok(NtStatus::NoMemory),
            STATUS_NOT_IMPLEMENTED => Ok(NtStatus::NotImplemented),
            _ => Ok(NtStatus::Other(value)),
        }
    }
}

/// Checks if the given NT status indicates success.
fn nt_success(status: NtStatus) -> bool {
    matches!(status, NtStatus::Success)
}

/// Converts an NT status to a Windows error code.
fn to_win32_error(nt_status: NtStatus) -> u32 {
    match nt_status {
        NtStatus::Success => 0,
        NtStatus::Pending => 0x00000103,
        NtStatus::AccessDenied => 0x00000005,
        NtStatus::ObjectNameNotFound => 0x00000002,
        NtStatus::NoMemory => 0x00000008,
        NtStatus::NotImplemented => 0x00000049,
        NtStatus::Other(value) => value,
    }
}

/// Converts an NT status to a human-readable string.
fn nt_status_to_string(status: NtStatus) -> &'static str {
    match status {
        NtStatus::Success => "Success",
        NtStatus::Pending => "Pending",
        NtStatus::AccessDenied => "Access Denied",
        NtStatus::ObjectNameNotFound => "Object Name Not Found",
        NtStatus::NoMemory => "No Memory",
        NtStatus::NotImplemented => "Not Implemented",
        NtStatus::Other(_) => "Other",
    }
}

/// Checks if the given NT status indicates an error.
fn nt_error(status: NtStatus) -> bool {
    !nt_success(status)
}
