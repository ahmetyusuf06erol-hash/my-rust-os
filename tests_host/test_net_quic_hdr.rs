#[allow(warnings)]
#[path = "../src/subsystems/net_quic_hdr.rs"]
mod target;

#[test]
fn test_is_long_header() {
    assert!(target::is_long_header(0x80));
    assert!(!target::is_long_header(0x00));
}

#[test]
fn test_fixed_bit_ok() {
    assert!(target::fixed_bit_ok(0x00));
    assert!(!target::fixed_bit_ok(0x40));
}

#[test]
fn test_extract_version() {
    assert_eq!(target::extract_version(0x01), 0x01);
    assert_eq!(target::extract_version(0x20), 0x20);
}

#[test]
fn test_is_valid_version() {
    assert!(target::is_valid_version(0x01));
    assert!(!target::is_valid_version(0x02));
}
