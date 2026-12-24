#[allow(warnings)]
#[path = "../src/subsystems/mm_mmap_flags.rs"]
mod target;

use target::*;

#[test]
fn test_is_executable() {
    assert!(is_executable(PROT_EXEC));
    assert!(!is_executable(PROT_READ));
    assert!(!is_executable(PROT_WRITE));
}

#[test]
fn test_is_private() {
    assert!(is_private(MAP_PRIVATE));
    assert!(!is_private(MAP_SHARED));
}

#[test]
fn test_is_shared() {
    assert!(is_shared(MAP_SHARED));
    assert!(!is_shared(MAP_PRIVATE));
}
