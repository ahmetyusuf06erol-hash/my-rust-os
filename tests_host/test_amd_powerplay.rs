#[allow(warnings)]
#[path = "../src/subsystems/amd_powerplay.rs"]
mod target;

use target::{PowerPlayLevel, POWERPLAY_LEVELS};

#[test]
fn test_powerplay_level_fields() {
    let level = &POWERPLAY_LEVELS[0];
    assert!(level.gfx_mhz() == 1000);
    assert!(level.mem_mhz() == 1000);
    assert!(level.mv() == 800);
    assert!(level.select_level() == 0);
}

#[test]
fn test_powerplay_levels_count() {
    assert!(POWERPLAY_LEVELS.len() == 4);
}
