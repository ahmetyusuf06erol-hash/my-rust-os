#[allow(warnings)]
#[path = "../src/subsystems/shell_dpi_scale.rs"]
mod target;

#[test]
fn test_scale_px() {
    assert!(target::scale_px(100, 50) == 50);
    assert!(target::scale_px(200, 25) == 50);
    assert!(target::scale_px(150, 100) == 150);
}

#[test]
fn test_scale_px_clamp() {
    assert!(target::scale_px_clamp(100, 50, 50, 100) == 50);
    assert!(target::scale_px_clamp(200, 25, 50, 100) == 50);
    assert!(target::scale_px_clamp(150, 100, 50, 100) == 100);
    assert!(target::scale_px_clamp(50, 200, 50, 100) == 100);
}
