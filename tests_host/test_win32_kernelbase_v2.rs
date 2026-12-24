#[allow(warnings)]
#[path = "../src/subsystems/win32_kernelbase_v2.rs"]
mod target;

#[test]
fn test_is_64bit_machine_amd64() {
    assert!(target::is_64bit_machine(target::IMAGE_FILE_MACHINE_AMD64));
}

#[test]
fn test_is_64bit_machine_i386() {
    assert!(!target::is_64bit_machine(target::IMAGE_FILE_MACHINE_I386));
}
