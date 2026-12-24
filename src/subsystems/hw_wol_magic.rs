fn validate_wol_packet(buf: &[u8], mac: &[u8; 6]) -> bool {
    if buf.len() != 102 {
        return false;
    }
    if &buf[0..6] != &[0xFF; 6] {
        return false;
    }
    for i in 1..102 {
        if &buf[i..i+6] != mac {
            return false;
        }
    }
    true
}
