#[allow(warnings)]
#[path = "../src/subsystems/sec_lockdown.rs"]
mod target;

#[test]
fn test_kernel_lockdown_integrity_level_values() {
    assert!(target::KernelLockdownIntegrityLevel::None as u8 == 0);
    assert!(target::KernelLockdownIntegrityLevel::Integrity as u8 == 1);
    assert!(target::KernelLockdownIntegrityLevel::Confidentiality as u8 == 2);
    assert!(target::KernelLockdownIntegrityLevel::AllowsRawIO as u8 == 3);
}
