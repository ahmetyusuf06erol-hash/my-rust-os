#[allow(warnings)]
#[path = "../src/subsystems/ai_tool_schema.rs"]
mod target;

use target::ToolPerm;

#[test]
fn test_tool_perm_is_safe_readonly() {
    let perm = ToolPerm {
        read_fs: true,
        write_fs: false,
        exec_pe: false,
        net_local: false,
    };
    assert!(perm.is_safe_readonly());
}

#[test]
fn test_tool_perm_allows_network() {
    let perm = ToolPerm {
        read_fs: true,
        write_fs: false,
        exec_pe: false,
        net_local: true,
    };
    assert!(perm.allows_network());
}
