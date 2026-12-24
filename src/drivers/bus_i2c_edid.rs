pub fn is_valid_edid_header(buf: &[u8]) -> bool {
    buf.len() >= 8 && buf[0..8] == [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]
}

pub fn edid_checksum_ok(buf: &[u8]) -> bool {
    if buf.len() != 128 {
        return false;
    }
    let sum: u8 = buf.iter().fold(0, |acc, &x| acc.wrapping_add(x));
    sum == 0
}
