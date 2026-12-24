#[derive(Copy, Clone)]
pub struct PeTlsDir {
    pub start_va: u64,
    pub end_va: u64,
    pub index_va: u64,
    pub callbacks_va: u64,
}

pub fn parse_tls64(buf: &[u8]) -> Option<PeTlsDir> {
    if buf.len() < 32 {
        return None;
    }

    let start_va = u64::from_le_bytes([buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7]]);
    let end_va = u64::from_le_bytes([buf[8], buf[9], buf[10], buf[11], buf[12], buf[13], buf[14], buf[15]]);
    let index_va = u64::from_le_bytes([buf[16], buf[17], buf[18], buf[19], buf[20], buf[21], buf[22], buf[23]]);
    let callbacks_va = u64::from_le_bytes([buf[24], buf[25], buf[26], buf[27], buf[28], buf[29], buf[30], buf[31]]);

    Some(PeTlsDir {
        start_va,
        end_va,
        index_va,
        callbacks_va,
    })
}
