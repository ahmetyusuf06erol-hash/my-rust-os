use core::slice;

const MINIDUMP_MAGIC: &[u8; 4] = b"MDMP";

pub struct MiniDumpHeader<'a> {
    data: &'a [u8],
}

impl<'a> MiniDumpHeader<'a> {
    pub fn new(data: &'a [u8]) -> Option<Self> {
        if data.len() < 8 {
            return None;
        }
        if &data[0..4] != MINIDUMP_MAGIC {
            return None;
        }
        let stream_count = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        Some(MiniDumpHeader { data })
    }

    pub fn stream_count(&self) -> u32 {
        u32::from_le_bytes([self.data[4], self.data[5], self.data[6], self.data[7]])
    }
}
