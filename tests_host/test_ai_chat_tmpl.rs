#[allow(warnings)]
#[path = "../src/subsystems/ai_chat_tmpl.rs"]
mod target;

use target::Role;

#[test]
fn test_role_prefix() {
    assert!(Role::System.role_prefix() == "system");
    assert!(Role::User.role_prefix() == "user");
    assert!(Role::Assistant.role_prefix() == "assistant");
    assert!(Role::Tool.role_prefix() == "tool");
}

#[test]
fn test_is_user() {
    assert!(Role::User.is_user());
    assert!(!Role::System.is_user());
    assert!(!Role::Assistant.is_user());
    assert!(!Role::Tool.is_user());
}

#[test]
fn test_is_assistant() {
    assert!(Role::Assistant.is_assistant());
    assert!(!Role::System.is_assistant());
    assert!(!Role::User.is_assistant());
    assert!(!Role::Tool.is_assistant());
}
