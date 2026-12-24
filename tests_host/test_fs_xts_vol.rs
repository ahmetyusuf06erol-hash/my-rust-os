#[allow(warnings)]
#[path = "../src/subsystems/fs_xts_vol.rs"]
mod target;

use target::BitLockerHeader;

#[test]
fn test_bitlocker_header_locked() {
    let header = BitLockerHeader {
        locked: 1,
        sector_size: 512,
        key_slot: 0,
        unlock_state: 0,
    };
    assert!(header.is_locked());
}

#[test]
fn test_bitlocker_header_unlocked() {
    let header = BitLockerHeader {
        locked: 0,
        sector_size: 512,
        key_slot: 0,
        unlock_state: 0,
    };
    assert!(!header.is_locked());
}
