use core::sync::atomic::{AtomicU32, Ordering};

/// Represents the result of an I/O operation.
#[derive(Debug, PartialEq, Eq)]
enum IOResult {
    Queued,
    InProgress,
    Completed,
    Canceled,
}

/// Represents an I/O request.
struct IOResquest {
    state: AtomicU32,
}

impl IOResquest {
    /// Creates a new I/O request in the Queued state.
    const fn new() -> Self {
        IOResquest {
            state: AtomicU32::new(IOResult::Queued as u32),
        }
    }

    /// Queues the I/O request.
    fn queue(&self) -> IOResult {
        self.state.compare_and_swap(IOResult::Queued as u32, IOResult::InProgress as u32, Ordering::SeqCst)
            .into()
    }

    /// Completes the I/O request.
    fn complete(&self) -> IOResult {
        self.state.compare_and_swap(IOResult::InProgress as u32, IOResult::Completed as u32, Ordering::SeqCst)
            .into()
    }

    /// Cancels the I/O request.
    fn cancel(&self) -> IOResult {
        self.state.compare_and_swap(IOResult::InProgress as u32, IOResult::Canceled as u32, Ordering::SeqCst)
            .into()
    }

    /// Gets the current state of the I/O request.
    fn get_state(&self) -> IOResult {
        self.state.load(Ordering::SeqCst).into()
    }
}

impl From<u32> for IOResult {
    fn from(value: u32) -> Self {
        match value {
            0 => IOResult::Queued,
            1 => IOResult::InProgress,
            2 => IOResult::Completed,
            3 => IOResult::Canceled,
            _ => unreachable!(),
        }
    }
}

impl IOResquest {
    /// Checks if the I/O request is in the Queued state.
    fn is_queued(&self) -> bool {
        self.get_state() == IOResult::Queued
    }

    /// Checks if the I/O request is in the Completed state.
    fn is_completed(&self) -> bool {
        self.get_state() == IOResult::Completed
    }
}
