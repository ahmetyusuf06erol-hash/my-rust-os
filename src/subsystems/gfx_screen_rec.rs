use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub struct ScreenRecorder {
    recording: AtomicBool,
    fps: AtomicUsize,
    frames_captured: AtomicUsize,
    start_time: Option<u64>,
}

impl ScreenRecorder {
    /// Creates a new `ScreenRecorder` instance.
    pub const fn new() -> Self {
        ScreenRecorder {
            recording: AtomicBool::new(false),
            fps: AtomicUsize::new(0),
            frames_captured: AtomicUsize::new(0),
            start_time: None,
        }
    }

    /// Starts recording with the specified FPS.
    pub fn start(&mut self, fps: usize) {
        self.recording.store(true, Ordering::SeqCst);
        self.fps.store(fps, Ordering::SeqCst);
        self.frames_captured.store(0, Ordering::SeqCst);
        self.start_time = Some(0); // Placeholder for actual time
    }

    /// Stops the recording.
    pub fn stop(&mut self) {
        self.recording.store(false, Ordering::SeqCst);
        self.start_time = None;
    }

    /// Checks if the screen is currently being recorded.
    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::SeqCst)
    }

    /// Captures a frame if recording is active.
    pub fn capture_frame(&self) {
        if self.is_recording() {
            self.frames_captured.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// Gets the current FPS.
    pub fn get_fps(&self) -> usize {
        self.fps.load(Ordering::SeqCst)
    }

    /// Gets the number of frames captured.
    pub fn get_frames_captured(&self) -> usize {
        self.frames_captured.load(Ordering::SeqCst)
    }
}
