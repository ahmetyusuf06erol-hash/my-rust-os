pub const TLS_HANDSHAKE: u8 = 22;
pub const TLS_APP_DATA: u8 = 23;

#[derive(Copy, Clone)]
pub struct TlsRecordHdr {
    pub content_type: u8,
    pub version: u16,
    pub length: u16,
}

pub fn parse_tls_record(buf: &[u8]) -> Option<TlsRecordHdr> {
    if buf.len() >= 5 {
        Some(TlsRecordHdr {
            content_type: buf[0],
            version: u16::from_be_bytes([buf[1], buf[2]]),
            length: u16::from_be_bytes([buf[3], buf[4]]),
        })
    } else {
        None
    }
}
