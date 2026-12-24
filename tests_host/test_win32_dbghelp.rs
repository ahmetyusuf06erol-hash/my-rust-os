#[allow(warnings)]
#[path = "../src/subsystems/win32_dbghelp.rs"]
mod target;

use target::StackFrame;

#[test]
fn test_stack_frame_new() {
    let frame = StackFrame::new();
    assert!(frame.ip == 0);
    assert!(frame.sp == 0);
    assert!(frame.bp == 0);
    assert!(frame.frame_idx == 0);
    assert!(frame.is_canonical_va == false);
}

#[test]
fn test_stack_frame_is_valid() {
    let invalid_frame = StackFrame::new();
    assert!(invalid_frame.is_valid() == false);

    let valid_frame = StackFrame {
        ip: 1,
        sp: 2,
        bp: 3,
        frame_idx: 4,
        is_canonical_va: true,
    };
    assert!(valid_frame.is_valid() == true);
}
