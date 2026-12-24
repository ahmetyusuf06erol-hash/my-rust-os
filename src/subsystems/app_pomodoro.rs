use core::time::Duration;

/// Represents a Pomodoro timer with work, short break, and long break phases.
pub struct Pomodoro {
    remaining_secs: u32,
    phase: Phase,
}

/// Represents the different phases of a Pomodoro timer.
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

impl Pomodoro {
    /// Creates a new Pomodoro timer with the specified durations.
    pub fn new(work_duration: u32, short_break_duration: u32, long_break_duration: u32) -> Self {
        Pomodoro {
            remaining_secs: work_duration,
            phase: Phase::Work,
        }
    }

    /// Ticks the timer, decrementing the remaining seconds or advancing to the next phase.
    pub fn tick(&mut self) {
        if self.remaining_secs > 0 {
            self.remaining_secs -= 1;
        } else {
            self.next_phase();
        }
    }

    /// Advances the timer to the next phase.
    pub fn next_phase(&mut self) {
        match self.phase {
            Phase::Work => {
                self.remaining_secs = 5 * 60;
                self.phase = Phase::ShortBreak;
            }
            Phase::ShortBreak => {
                self.remaining_secs = 5 * 60;
                self.phase = Phase::Work;
            }
            Phase::LongBreak => {
                self.remaining_secs = 15 * 60;
                self.phase = Phase::Work;
            }
        }
    }

    /// Returns the remaining time as a Duration.
    pub fn get_remaining_time(&self) -> Duration {
        Duration::from_secs(self.remaining_secs as u64)
    }

    /// Resets the timer to the initial work phase.
    pub fn reset(&mut self, work_duration: u32) {
        self.remaining_secs = work_duration;
        self.phase = Phase::Work;
    }

    /// Sets the remaining time for the current phase.
    pub fn set_remaining_time(&mut self, remaining_secs: u32) {
        self.remaining_secs = remaining_secs;
    }
}
