#[allow(warnings)]
#[path = "../src/subsystems/med_jpeg_hdr.rs"]
mod target;

#[test]
fn test_is_jpeg_soi() {
    assert!(target::is_jpeg_soi(&[0xFF, 0xD8]));
    assert!(!target::is_jpeg_soi(&[0xFF, 0xD9]));
    assert!(!target::is_jpeg_soi(&[0xFF]));
    assert!(!target::is_jpeg_soi(&[]));
}

#[test]
fn test_extract_segment_length() {
    assert_eq!(target::extract_segment_length(&[0x00, 0x01]), 1);
    assert_eq!(target::extract_segment_length(&[0x01, 0x00]), 256);
    assert_eq!(target::extract_segment_length(&[0x00]), 0);
    assert_eq!(target::extract_segment_length(&[]), 0);
}

#[test]
fn test_is_jpeg_eoi() {
    assert!(target::is_jpeg_eoi(&[0xFF, 0xD9]));
    assert!(!target::is_jpeg_eoi(&[0xFF, 0xD8]));
    assert!(!target::is_jpeg_eoi(&[0xFF]));
    assert!(!target::is_jpeg_eoi(&[]));
}
