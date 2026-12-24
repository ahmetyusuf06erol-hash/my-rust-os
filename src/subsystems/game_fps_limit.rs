/// Target FPS for the game.
pub const TARGET_FPS: u32 = 60;

/// Nanoseconds per second.
pub const NANOS_PER_SEC: u64 = 1_000_000_000;

/// Microseconds per second.
pub const MICROS_PER_SEC: u64 = 1_000_000;

/// Calculate the target frame duration in microseconds.
///
/// # Arguments
///
/// * `fps` - The desired frames per second.
///
/// # Returns
///
/// * The target frame duration in microseconds.
pub fn target_frame_us(fps: u32) -> u64 {
    NANOS_PER_SEC / fps as u64
}

/// Compute the FPS based on the number of frames and elapsed time.
///
/// # Arguments
///
/// * `frames` - The number of frames rendered.
/// * `elapsed_ms` - The elapsed time in milliseconds.
///
/// # Returns
///
/// * The computed FPS as a floating-point number.
pub fn compute_fps(frames: u32, elapsed_ms: u64) -> f32 {
    if elapsed_ms == 0 {
        return 0.0;
    }
    (frames as f32 * MICROS_PER_SEC as f32) / (elapsed_ms as f32 * 1000.0)
}

/// Helper method to calculate the sleep duration to maintain the target FPS.
///
/// # Arguments
///
/// * `frames` - The number of frames rendered.
/// * `last_frame_time` - The timestamp of the last frame in microseconds.
///
/// # Returns
///
/// * The sleep duration in microseconds to maintain the target FPS.
pub fn calculate_sleep_duration(frames: u32, last_frame_time: u64) -> u64 {
    let target_frame_us = target_frame_us(TARGET_FPS);
    let elapsed_us = last_frame_time - target_frame_us;
    if elapsed_us > target_frame_us {
        0
    } else {
        target_frame_us - elapsed_us
    }
}

/// Helper method to convert milliseconds to microseconds.
///
/// # Arguments
///
/// * `ms` - The time in milliseconds.
///
/// # Returns
///
/// * The time in microseconds.
pub fn ms_to_us(ms: u64) -> u64 {
    ms * MICROS_PER_SEC
}
