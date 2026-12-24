#[allow(warnings)]
#[path = "../src/subsystems/gfx_hdr_pq.rs"]
mod target;

use target::HDR10Metadata;

#[test]
fn test_new_hdr10_metadata() {
    let metadata = HDR10Metadata::new();
    assert!(metadata.max_cll == 0);
    assert!(metadata.max_fall == 0);
    assert!(metadata.min_nits_x10000 == 0);
    assert!(metadata.is_hdr10_valid == false);
}

#[test]
fn test_validate_hdr10_metadata() {
    let mut metadata = HDR10Metadata::new();
    metadata.max_cll = 1000;
    metadata.max_fall = 100;
    metadata.min_nits_x10000 = 10000;
    assert!(metadata.validate());
    assert!(metadata.is_hdr10_valid == true);

    metadata.max_cll = 0;
    assert!(!metadata.validate());
    assert!(metadata.is_hdr10_valid == false);
}
