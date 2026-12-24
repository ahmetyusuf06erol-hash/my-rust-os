#[derive(Copy, Clone)]
pub struct FirmwareBlob {
    pub loaded: bool,
    pub vendor_id: u16,
    pub size: usize,
    pub crc32: u32,
}

impl FirmwareBlob {
    pub const fn empty() -> Self {
        FirmwareBlob {
            loaded: false,
            vendor_id: 0,
            size: 0,
            crc32: 0,
        }
    }

    pub const fn from_blob(vendor_id: u16, size: usize, crc32: u32) -> Self {
        FirmwareBlob {
            loaded: true,
            vendor_id,
            size,
            crc32,
        }
    }
}
