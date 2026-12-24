#[allow(warnings)]
#[path = "../src/subsystems/drv_nvme_io.rs"]
mod target;

#[test]
fn test_lba_bytes() {
    assert!(target::lba_bytes(0) == 1);
    assert!(target::lba_bytes(1) == 2);
    assert!(target::lba_bytes(2) == 4);
    assert!(target::lba_bytes(3) == 8);
}

#[test]
fn test_blocks_for_bytes() {
    assert!(target::blocks_for_bytes(1024, 0) == 1024);
    assert!(target::blocks_for_bytes(1024, 10) == 1);
    assert!(target::blocks_for_bytes(2048, 10) == 2);
}

#[test]
fn test_total_size_in_bytes() {
    assert!(target::total_size_in_bytes(10, 0) == 10);
    assert!(target::total_size_in_bytes(10, 1) == 20);
    assert!(target::total_size_in_bytes(10, 2) == 40);
}
