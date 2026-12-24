pub fn apply_brightness_contrast(v: u8, br: u8, ct: u8) -> u8 {
    let br = br as u16;
    let ct = ct as u16;
    let v = v as u16;
    let v = v * ct / 128;
    let v = v * br / 128;
    v.min(255) as u8
}
