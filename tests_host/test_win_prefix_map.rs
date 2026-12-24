#[allow(warnings)]
#[path = "../src/subsystems/win_prefix_map.rs"]
mod target;

#[test]
fn test_drive_to_vfs_prefix() {
    assert!(target::drive_to_vfs_prefix(b'A') == Some(0));
    assert!(target::drive_to_vfs_prefix(b'Z') == Some(25));
    assert!(target::drive_to_vfs_prefix(b'a') == None);
    assert!(target::drive_to_vfs_prefix(b'1') == None);
}

#[test]
fn test_vfs_prefix_to_drive_letter() {
    assert!(target::vfs_prefix_to_drive_letter(0) == Some(b'A'));
    assert!(target::vfs_prefix_to_drive_letter(25) == Some(b'Z'));
    assert!(target::vfs_prefix_to_drive_letter(26) == None);
    assert!(target::vfs_prefix_to_drive_letter(127) == None);
}

#[test]
fn test_is_valid_drive_letter() {
    assert!(target::is_valid_drive_letter(b'A'));
    assert!(target::is_valid_drive_letter(b'Z'));
    assert!(!target::is_valid_drive_letter(b'a'));
    assert!(!target::is_valid_drive_letter(b'1'));
}
