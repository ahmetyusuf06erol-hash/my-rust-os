pub fn is_smbios3_anchor(buf: &[u8]) -> bool {
    buf.len() >= 5 && &buf[0..5] == b"_SM3_"
}

pub fn is_smbios2_anchor(buf: &[u8]) -> bool {
    &buf[0..4] == b"_SM_"
}
