#[allow(warnings)]
#[path = "../src/subsystems/ai_agent_sandbox.rs"]
mod target;

use target::{CapabilityPolicy, Permission};

#[test]
fn test_capability_policy_check_perm() {
    let policy = CapabilityPolicy {
        allow_fs_read: true,
        allow_fs_write: false,
        allow_net: true,
        allow_exec: false,
        max_mem_mb: 0,
    };

    assert!(policy.check_perm(Permission::FSRead));
    assert!(!policy.check_perm(Permission::FSWrite));
    assert!(policy.check_perm(Permission::Net));
    assert!(!policy.check_perm(Permission::Exec));
}

#[test]
fn test_capability_policy_check_memory() {
    let policy = CapabilityPolicy {
        allow_fs_read: false,
        allow_fs_write: false,
        allow_net: false,
        allow_exec: false,
        max_mem_mb: 100,
    };

    assert!(policy.check_memory(50));
    assert!(!policy.check_memory(150));
}
