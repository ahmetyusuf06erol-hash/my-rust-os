#[allow(warnings)]
#[path = "../src/subsystems/mm_hugepage.rs"]
mod target;

#[test]
fn test_is_2m_aligned() {
    assert!(target::is_2m_aligned(0));
    assert!(target::is_2m_aligned(0x200000));
    assert!(!target::is_2m_aligned(0x100000));
}

#[test]
fn test_align_up_2m() {
    assert_eq!(target::align_up_2m(0), 0);
    assert_eq!(target::align_up_2m(0x100000), 0x200000);
    assert_eq!(target::align_up_2m(0x1FFFFF), 0x200000);
}

#[test]
fn test_round_up_2m() {
    assert_eq!(target::round_up_2m(0), 0);
    assert_eq!(target::round_up_2m(0x100000), 0x200000);
    assert_eq!(target::round_up_2m(0x1FFFFF), 0x200000);
}
