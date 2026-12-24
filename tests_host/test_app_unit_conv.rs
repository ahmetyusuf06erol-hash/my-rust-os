#[allow(warnings)]
#[path = "../src/subsystems/app_unit_conv.rs"]
mod target;

#[test]
fn test_c_to_f() {
    assert!(target::c_to_f(0) == 32);
    assert!(target::c_to_f(100) == 212);
    assert!(target::c_to_f(-40) == -40);
}

#[test]
fn test_km_to_miles_x10() {
    assert!(target::km_to_miles_x10(1) == 62);
    assert!(target::km_to_miles_x10(0) == 0);
    assert!(target::km_to_miles_x10(10) == 620);
}

#[test]
fn test_mb_to_kb() {
    assert!(target::mb_to_kb(1) == 1024);
    assert!(target::mb_to_kb(0) == 0);
    assert!(target::mb_to_kb(10) == 10240);
}
