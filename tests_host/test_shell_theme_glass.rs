#[allow(warnings)]
#[path = "../src/subsystems/shell_theme_glass.rs"]
mod target;

use target::FrostedGlass;

#[test]
fn test_new_frosted_glass() {
    let glass = FrostedGlass::new(5);
    assert!(glass.elevation() == 5);
}

#[test]
fn test_calculate_shadow_and_blur() {
    let glass = FrostedGlass::new(3);
    let (shadow_alpha, blur_radius) = glass.calculate();
    assert!(shadow_alpha == 75);
    assert!(blur_radius == 6);
}

#[test]
fn test_set_elevation() {
    let mut glass = FrostedGlass::new(2);
    glass.set_elevation(7);
    assert!(glass.elevation() == 7);
}
