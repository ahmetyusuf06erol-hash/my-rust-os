/// Represents the state of an overlay menu.
pub struct OverlayState {
    /// Whether the overlay is currently open.
    pub open: bool,
    /// The index of the currently selected item.
    pub selected_idx: usize,
    /// The maximum number of items in the overlay.
    pub max_items: usize,
}

impl OverlayState {
    /// Creates a new `OverlayState` with the given maximum number of items.
    pub fn new(max_items: usize) -> Self {
        OverlayState {
            open: false,
            selected_idx: 0,
            max_items,
        }
    }

    /// Toggles the open state of the overlay.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Moves the selection to the next item if the overlay is open.
    pub fn move_next(&mut self) {
        if self.open && self.selected_idx < self.max_items - 1 {
            self.selected_idx += 1;
        }
    }

    /// Moves the selection to the previous item if the overlay is open.
    pub fn move_prev(&mut self) {
        if self.open && self.selected_idx > 0 {
            self.selected_idx -= 1;
        }
    }

    /// Ensures the selected index is within bounds.
    pub fn clamp_selection(&mut self) {
        if self.selected_idx >= self.max_items {
            self.selected_idx = self.max_items - 1;
        } else if self.selected_idx < 0 {
            self.selected_idx = 0;
        }
    }

    /// Resets the overlay state to its initial configuration.
    pub fn reset(&mut self) {
        self.open = false;
        self.selected_idx = 0;
    }
}
