use core::cell::Cell;
use core::sync::atomic::{AtomicUsize, Ordering};

const WORK_QUEUE_SIZE: usize = 16;

struct WorkQueue {
    queue: [AtomicUsize; WORK_QUEUE_SIZE],
    head: Cell<usize>,
    tail: Cell<usize>,
    pending: AtomicUsize,
}

impl WorkQueue {
    /// Creates a new, empty work queue.
    pub const fn new() -> Self {
        WorkQueue {
            queue: [const { AtomicUsize::new(0) }; WORK_QUEUE_SIZE],
            head: Cell::new(0),
            tail: Cell::new(0),
            pending: AtomicUsize::new(0),
        }
    }

    /// Enqueues a work item into the work queue.
    /// Returns `true` if the work item was successfully enqueued, `false` if the queue is full.
    pub fn enqueue(&self, work_id: usize) -> bool {
        let tail = self.tail.get();
        let next_tail = (tail + 1) % WORK_QUEUE_SIZE;
        if next_tail == self.head.get() {
            return false;
        }
        self.queue[tail].store(work_id, Ordering::Relaxed);
        self.tail.set(next_tail);
        self.pending.fetch_add(1, Ordering::Relaxed);
        true
    }

    /// Dequeues a work item from the work queue.
    /// Returns `Some(work_id)` if a work item was successfully dequeued, `None` if the queue is empty.
    pub fn dequeue(&self) -> Option<usize> {
        let head = self.head.get();
        if head == self.tail.get() {
            return None;
        }
        let work_id = self.queue[head].load(Ordering::Relaxed);
        self.head.set((head + 1) % WORK_QUEUE_SIZE);
        self.pending.fetch_sub(1, Ordering::Relaxed);
        Some(work_id)
    }

    /// Returns the number of pending work items in the queue.
    pub fn pending(&self) -> usize {
        self.pending.load(Ordering::Relaxed)
    }

    /// Checks if the work queue is empty.
    pub fn is_empty(&self) -> bool {
        self.head.get() == self.tail.get()
    }

    /// Checks if the work queue is full.
    pub fn is_full(&self) -> bool {
        (self.tail.get() + 1) % WORK_QUEUE_SIZE == self.head.get()
    }
}
