#[allow(warnings)]
#[path = "../src/subsystems/win_delay_imp.rs"]
mod target;

use target::{DelayLoadImportDescriptor, DelayLoadImportDescriptor as Dlid};

#[test]
fn test_dll_rva() {
    let descriptor = Dlid {
        attributes: 0,
        dll_rva: 0x1234,
        iat_rva: 0,
        int_rva: 0,
        is_rva_based: 0,
    };
    assert!(descriptor.dll_rva() == 0x1234);
}

#[test]
fn test_iat_rva() {
    let descriptor = Dlid {
        attributes: 0,
        dll_rva: 0,
        iat_rva: 0x5678,
        int_rva: 0,
        is_rva_based: 0,
    };
    assert!(descriptor.iat_rva() == 0x5678);
}
