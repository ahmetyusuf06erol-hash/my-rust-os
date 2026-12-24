/// Manages active and open tabs in a terminal.
pub struct TerminalSwitcher {
    active_tab: usize,
    open_mask: u32,
}

impl TerminalSwitcher {
    /// Creates a new `TerminalSwitcher` with the first tab active and the first tab open.
    pub fn new() -> Self {
        TerminalSwitcher {
            active_tab: 0,
            open_mask: 1,
        }
    }

    /// Opens a tab if it is within the valid range.
    pub fn open_tab(&mut self, tab: usize) {
        if tab < 32 {
            self.open_mask |= 1 << tab;
        }
    }

    /// Closes a tab if it is within the valid range.
    pub fn close_tab(&mut self, tab: usize) {
        if tab < 32 {
            self.open_mask &= !(1 << tab);
        }
    }

    /// Moves to the next open tab, wrapping around if necessary.
    pub fn next_tab(&mut self) {
        self.active_tab = (self.active_tab + 1) % 32;
        while self.open_mask & (1 << self.active_tab) == 0 {
            self.active_tab = (self.active_tab + 1) % 32;
        }
    }

    /// Returns the index of the currently active tab.
    pub fn active_tab(&self) -> usize {
        self.active_tab
    }

    /// Returns a mask indicating which tabs are open.
    pub fn open_mask(&self) -> u32 {
        self.open_mask
    }
}
