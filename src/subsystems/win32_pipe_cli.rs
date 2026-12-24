use core::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, PartialEq, Eq)]
enum PipeState {
    Disconnected,
    Connected,
    Broken,
}

struct NamedPipeClient {
    state: AtomicUsize,
    bytes_tx: usize,
}

impl NamedPipeClient {
    /// Creates a new `NamedPipeClient` in the `Disconnected` state.
    pub const fn new() -> Self {
        NamedPipeClient {
            state: AtomicUsize::new(PipeState::Disconnected as usize),
            bytes_tx: 0,
        }
    }

    /// Attempts to connect the pipe client.
    /// Returns `Ok(())` if the connection is successful, otherwise `Err(())`.
    pub fn connect(&self) -> Result<(), ()> {
        if self.state.compare_and_swap(PipeState::Disconnected as usize, PipeState::Connected as usize, Ordering::SeqCst) == PipeState::Disconnected as usize {
            Ok(())
        } else {
            Err(())
        }
    }

    /// Attempts to disconnect the pipe client.
    /// Returns `Ok(())` if the disconnection is successful, otherwise `Err(())`.
    pub fn disconnect(&self) -> Result<(), ()> {
        if self.state.compare_and_swap(PipeState::Connected as usize, PipeState::Disconnected as usize, Ordering::SeqCst) == PipeState::Connected as usize {
            Ok(())
        } else {
            Err(())
        }
    }

    /// Returns the number of bytes transmitted.
    pub fn bytes_tx(&self) -> usize {
        self.bytes_tx
    }

    /// Sends a number of bytes through the pipe.
    /// Returns `Ok(())` if the bytes are sent successfully, otherwise `Err(())`.
    pub fn send_bytes(&mut self, bytes: usize) -> Result<(), ()> {
        if self.state.load(Ordering::SeqCst) == PipeState::Connected as usize {
            self.bytes_tx += bytes;
            Ok(())
        } else {
            Err(())
        }
    }
}
