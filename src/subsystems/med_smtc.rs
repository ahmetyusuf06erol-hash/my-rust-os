use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static IS_PLAYING: AtomicBool = AtomicBool::new(false);
static DURATION_S: AtomicU32 = AtomicU32::new(0);
static POSITION_S: AtomicU32 = AtomicU32::new(0);

/// Plays or pauses the current track.
pub fn play_pause() {
    IS_PLAYING.store(!IS_PLAYING.load(Ordering::SeqCst), Ordering::SeqCst);
}

/// Sets the duration of the current track.
pub fn set_duration(duration: u32) {
    DURATION_S.store(duration, Ordering::SeqCst);
}

/// Sets the position of the current track.
pub fn set_position(position: u32) {
    POSITION_S.store(position, Ordering::SeqCst);
}

/// Gets the duration of the current track.
pub fn get_duration() -> u32 {
    DURATION_S.load(Ordering::SeqCst)
}

/// Gets the position of the current track.
pub fn get_position() -> u32 {
    POSITION_S.load(Ordering::SeqCst)
}

/// Checks if the current track is playing.
pub fn is_playing() -> bool {
    IS_PLAYING.load(Ordering::SeqCst)
}

/// Helper method to advance the position by a given number of seconds.
pub fn advance_position(seconds: u32) {
    let new_position = POSITION_S.fetch_add(seconds, Ordering::SeqCst);
    if new_position + seconds > get_duration() {
        set_position(get_duration());
    }
}

/// Helper method to move the position to a given number of seconds.
pub fn jump_to_position(position: u32) {
    if position <= get_duration() {
        set_position(position);
    }
}
