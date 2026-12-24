#[allow(warnings)]
#[path = "../src/subsystems/dev_x86_op.rs"]
mod target;

#[test]
fn test_classify_opcode() {
    assert!("NOP" == target::classify_opcode(0x90));
    assert!("RET" == target::classify_opcode(0xC3));
    assert!("INT3" == target::classify_opcode(0xCC));
    assert!("CALL" == target::classify_opcode(0xE8));
    assert!("JMP" == target::classify_opcode(0xE9));
    assert!("OP" == target::classify_opcode(0x00));
}

#[test]
fn test_is_control_transfer() {
    assert!(target::is_control_transfer(0xC3));
    assert!(target::is_control_transfer(0xE8));
    assert!(target::is_control_transfer(0xE9));
    assert!(!target::is_control_transfer(0x90));
    assert!(!target::is_control_transfer(0xCC));
}

#[test]
fn test_is_call() {
    assert!(target::is_call(0xE8));
    assert!(!target::is_call(0xC3));
    assert!(!target::is_call(0xE9));
    assert!(!target::is_call(0x90));
    assert!(!target::is_call(0xCC));
}
