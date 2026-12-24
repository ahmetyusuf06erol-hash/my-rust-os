#[allow(warnings)]
#[path = "../src/subsystems/app_tz_table.rs"]
mod target;

use target::WorldClock;

#[test]
fn test_utc_offset_mins() {
    assert!(WorldClock::utc_offset_mins("Istanbul") == Some(180));
    assert!(WorldClock::utc_offset_mins("London") == Some(0));
    assert!(WorldClock::utc_offset_mins("NewYork") == Some(-300));
    assert!(WorldClock::utc_offset_mins("Tokyo") == Some(540));
    assert!(WorldClock::utc_offset_mins("Sydney") == None);
}

#[test]
fn test_get_utc_offset() {
    assert!(WorldClock::get_utc_offset("Istanbul") == Some(180));
    assert!(WorldClock::get_utc_offset("London") == Some(0));
    assert!(WorldClock::get_utc_offset("NewYork") == Some(-300));
    assert!(WorldClock::get_utc_offset("Tokyo") == Some(540));
    assert!(WorldClock::get_utc_offset("Sydney") == None);
}

#[test]
fn test_is_city_supported() {
    assert!(WorldClock::is_city_supported("Istanbul"));
    assert!(WorldClock::is_city_supported("London"));
    assert!(WorldClock::is_city_supported("NewYork"));
    assert!(WorldClock::is_city_supported("Tokyo"));
    assert!(!WorldClock::is_city_supported("Sydney"));
}
