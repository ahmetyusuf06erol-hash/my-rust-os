#[allow(warnings)]
#[path = "../src/subsystems/steam_ach_store.rs"]
mod target;

use target::AchievementTracker;

#[test]
fn test_new_and_unlock() {
    let mut tracker = AchievementTracker::new();
    tracker.unlock(0);
    assert!(tracker.is_unlocked(0));
}

#[test]
fn test_lock_and_is_unlocked() {
    let mut tracker = AchievementTracker::new();
    tracker.unlock(1);
    tracker.lock(1);
    assert!(!tracker.is_unlocked(1));
}

#[test]
fn test_count_unlocked() {
    let mut tracker = AchievementTracker::new();
    tracker.unlock(0);
    tracker.unlock(1);
    assert_eq!(tracker.count(), 2);
}
