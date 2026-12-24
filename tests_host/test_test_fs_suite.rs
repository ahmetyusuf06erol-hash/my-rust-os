#[allow(warnings)]
#[path = "../src/subsystems/test_fs_suite.rs"]
mod target;

#[test]
fn test_is_eoc() {
    assert!(target::is_eoc(0x0FFFFFFF));
    assert!(!target::is_eoc(0x0FFFFFFE));
}

#[test]
fn test_is_bad_cluster() {
    assert!(target::is_bad_cluster(0x00000002));
    assert!(target::is_bad_cluster(0x000000FF));
    assert!(!target::is_bad_cluster(0x00000001));
    assert!(!target::is_bad_cluster(0x00000100));
}

#[test]
fn test_is_free_cluster() {
    assert!(target::is_free_cluster(0x00000000));
    assert!(!target::is_free_cluster(0x00000001));
}
