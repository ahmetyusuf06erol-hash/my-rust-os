pub struct NotificationCenter {
    feed: [u16; 6],
    count: usize,
}

impl NotificationCenter {
    /// Creates a new `NotificationCenter` with an empty feed and zero count.
    pub const fn new() -> Self {
        NotificationCenter {
            feed: [0; 6],
            count: 0,
        }
    }

    /// Adds a notification code to the feed if there is space available.
    pub fn push(&mut self, code: u16) {
        if self.count < 6 {
            self.feed[self.count] = code;
            self.count += 1;
        }
    }

    /// Clears all notifications from the feed.
    pub fn clear_all(&mut self) {
        self.count = 0;
    }

    /// Returns a slice of the notification feed containing only the valid entries.
    pub fn get_feed(&self) -> &[u16] {
        &self.feed[..self.count]
    }

    /// Returns the number of notifications currently in the feed.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Checks if the notification feed is full.
    pub fn is_full(&self) -> bool {
        self.count == 6
    }
}
