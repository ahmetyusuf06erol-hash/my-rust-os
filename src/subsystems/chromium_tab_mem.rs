use core::cmp::Ordering;

#[derive(Copy, Clone, Debug)]
struct Tab {
    last_active_sec: u32,
    mem_mb: u32,
    pinned: bool,
}

impl Tab {
    /// Creates a new tab with the given properties.
    fn new(last_active_sec: u32, mem_mb: u32, pinned: bool) -> Self {
        Tab {
            last_active_sec,
            mem_mb,
            pinned,
        }
    }
}

struct TabMemorySaver {
    tabs: [Tab; 16],
    next_index: usize,
}

impl TabMemorySaver {
    /// Initializes a new `TabMemorySaver` with 16 tabs, all set to default values.
    fn new() -> Self {
        TabMemorySaver {
            tabs: [Tab::new(0, 0, false); 16],
            next_index: 0,
        }
    }

    /// Adds a tab to the saver if it is not pinned.
    fn add_tab(&mut self, tab: Tab) {
        if !tab.pinned {
            self.tabs[self.next_index] = tab;
            self.next_index = (self.next_index + 1) % 16;
        }
    }

    /// Picks a tab to discard based on the last active time. Returns `None` if no unpinned tabs are found.
    fn pick_discard_candidate(&self) -> Option<&Tab> {
        let mut candidate = None;
        let mut min_last_active_sec = u32::MAX;

        for tab in &self.tabs {
            if !tab.pinned && tab.last_active_sec < min_last_active_sec {
                min_last_active_sec = tab.last_active_sec;
                candidate = Some(tab);
            }
        }

        candidate
    }
}
