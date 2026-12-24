#[allow(warnings)]
#[path = "../src/subsystems/uefi_secureboot.rs"]
mod target;

use target::SecureBootPolicy;

#[test]
fn test_secure_boot_policy_is_enforced() {
    let policy = SecureBootPolicy {
        enabled: true,
        setup_mode: false,
        db_count: 5,
        dbx_count: 3,
        is_enforcing: true,
    };
    assert!(policy.is_enforced());
}

#[test]
fn test_secure_boot_policy_not_enforced() {
    let policy = SecureBootPolicy {
        enabled: true,
        setup_mode: false,
        db_count: 5,
        dbx_count: 3,
        is_enforcing: false,
    };
    assert!(!policy.is_enforced());
}

#[test]
fn test_total_certificates() {
    let policy = SecureBootPolicy {
        enabled: true,
        setup_mode: false,
        db_count: 5,
        dbx_count: 3,
        is_enforcing: true,
    };
    assert!(policy.total_certificates() == 8);
}
