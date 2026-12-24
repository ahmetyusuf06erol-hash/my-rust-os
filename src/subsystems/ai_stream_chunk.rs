use core::cell::Cell;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicUsize, Ordering};

/// A bounded token chunk for efficient token storage and retrieval.
pub struct TokenChunk {
    tokens: [u8; 16],
    head: AtomicUsize,
    tail: AtomicUsize,
}

impl TokenChunk {
    /// Creates a new, empty token chunk.
    pub const fn new() -> Self {
        TokenChunk {
            tokens: [0; 16],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    /// Pushes a token into the chunk if there is space available.
    /// Returns `true` if the token was successfully pushed, `false` otherwise.
    pub fn push_tok(&mut self, tok_id: u8) -> bool {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        if (tail + 1) % 16 == head {
            return false;
        }
        self.tokens[tail % 16] = tok_id;
        self.tail.store((tail + 1) % 16, Ordering::Release);
        true
    }

    /// Pops a token from the chunk if available.
    /// Returns `Some(tok_id)` if a token was successfully popped, `None` otherwise.
    pub fn pop_tok(&mut self) -> Option<u8> {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        let tok_id = self.tokens[head % 16];
        self.head.store((head + 1) % 16, Ordering::Release);
        Some(tok_id)
    }

    /// Checks if the chunk is empty.
    /// Returns `true` if the chunk is empty, `false` otherwise.
    pub fn is_empty(&self) -> bool {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        head == tail
    }

    /// Checks if the chunk is full.
    /// Returns `true` if the chunk is full, `false` otherwise.
    pub fn is_full(&self) -> bool {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        (tail + 1) % 16 == head
    }
}
