#[derive(Copy, Clone)]
pub struct ResDirHeader {
    pub named_entries: u16,
    pub id_entries: u16,
}

pub fn parse_res_dir(buf: &[u8]) -> Option<ResDirHeader> {
    if buf.len() >= 16 {
        let named_entries = u16::from_le_bytes([buf[12], buf[13]]);
        let id_entries = u16::from_le_bytes([buf[14], buf[15]]);
        Some(ResDirHeader { named_entries, id_entries })
    } else {
        None
    }
}
