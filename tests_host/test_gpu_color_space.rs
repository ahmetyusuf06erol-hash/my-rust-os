#[allow(warnings)]
#[path = "../src/subsystems/gpu_color_space.rs"]
mod target;

#[test]
fn test_clamp_nits() {
    assert!(target::clamp_nits(10.0, 5.0, 15.0) == 10.0);
    assert!(target::clamp_nits(2.0, 5.0, 15.0) == 5.0);
    assert!(target::clamp_nits(20.0, 5.0, 15.0) == 15.0);
}

#[test]
fn test_is_hdr_peak() {
    assert!(target::is_hdr_peak(100.0, 50.0) == true);
    assert!(target::is_hdr_peak(40.0, 50.0) == false);
    assert!(target::is_hdr_peak(50.0, 50.0) == true);
}
