#[allow(warnings)]
#[path = "../src/subsystems/ai_ocr_box.rs"]
mod target;

use target::ScreenOCR;

#[test]
fn test_new() {
    let ocr = ScreenOCR::new();
    assert!(ocr.x == 0);
    assert!(ocr.y == 0);
    assert!(ocr.w == 0);
    assert!(ocr.h == 0);
    assert!(ocr.confidence_pct == 0);
    assert!(ocr.area_px == 0);
    assert!(ocr.is_high_conf == false);
}

#[test]
fn test_calculate_area() {
    let mut ocr = ScreenOCR::new();
    ocr.w = 10;
    ocr.h = 5;
    ocr.calculate_area();
    assert!(ocr.area_px == 50);
}

#[test]
fn test_check_high_confidence() {
    let mut ocr = ScreenOCR::new();
    ocr.confidence_pct = 80;
    ocr.check_high_confidence(75);
    assert!(ocr.is_high_conf == true);
}
