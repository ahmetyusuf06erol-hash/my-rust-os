pub const ATTR_READ_ONLY: u8 = 0x01;
pub const ATTR_HIDDEN: u8 = 0x02;
pub const ATTR_DIRECTORY: u8 = 0x10;
pub const ATTR_ARCHIVE: u8 = 0x20;

pub fn encode_83_name(name: &str) -> [u8; 11] {
    let mut result = [b' '; 11];
    let mut chars = name.chars();
    let mut dot_found = false;

    for i in 0..11 {
        if let Some(c) = chars.next() {
            if c == '.' {
                dot_found = true;
            } else if dot_found {
                break;
            } else {
                result[i] = c.to_ascii_uppercase() as u8;
            }
        } else if dot_found {
            break;
        }
    }

    result
}

pub const fn cluster_to_lba(cluster: u32, first_data_lba: u32, sectors_per_cluster: u32) -> u32 {
    first_data_lba + (cluster - 2) * sectors_per_cluster
}
