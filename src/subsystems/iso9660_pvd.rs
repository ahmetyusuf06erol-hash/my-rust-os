use core::slice::from_raw_parts;

const ISO9660_PRIMARY_VOLUME_DESCRIPTOR_TYPE: u8 = 1;
const ISO9660_MAGIC: &[u8; 5] = b"CD001";

pub struct Iso9660PrimaryVolumeDescriptor {
    data: &'static [u8],
}

impl Iso9660PrimaryVolumeDescriptor {
    /// Creates a new ISO9660PrimaryVolumeDescriptor from raw data.
    pub fn new(data: &'static [u8]) -> Option<Self> {
        if data.len() < 32 {
            return None;
        }

        let type_byte = data[0];
        let magic = &data[1..6];

        if type_byte == ISO9660_PRIMARY_VOLUME_DESCRIPTOR_TYPE && magic == ISO9660_MAGIC {
            Some(Self { data })
        } else {
            None
        }
    }

    /// Returns the volume space size in bytes.
    pub fn volume_space_size(&self) -> u32 {
        let size_bytes = &self.data[8..12];
        u32::from_le_bytes([size_bytes[0], size_bytes[1], size_bytes[2], size_bytes[3]])
    }

    /// Helper method to get the volume identifier as a string.
    pub fn volume_identifier(&self) -> Option<&str> {
        let identifier = &self.data[32..73];
        if identifier.iter().all(|&b| b != 0) {
            core::str::from_utf8(identifier).ok()
        } else {
            None
        }
    }

    /// Helper method to get the volume set identifier as a string.
    pub fn volume_set_identifier(&self) -> Option<&str> {
        let identifier = &self.data[73..114];
        if identifier.iter().all(|&b| b != 0) {
            core::str::from_utf8(identifier).ok()
        } else {
            None
        }
    }
}
