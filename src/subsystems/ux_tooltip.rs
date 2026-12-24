/// Represents the state of a tooltip.
pub struct TooltipState {
    hover_ticks: u32,
    threshold: u32,
    visible: bool,
}

impl TooltipState {
    /// Creates a new `TooltipState` with the given hover threshold.
    pub fn new(threshold: u32) -> Self {
        TooltipState {
            hover_ticks: 0,
            threshold,
            visible: false,
        }
    }

    /// Resets the hover ticks and hides the tooltip.
    pub fn on_move(&mut self) {
        self.hover_ticks = 0;
        self.visible = false;
    }

    /// Updates the tooltip state based on a tick.
    pub fn on_tick(&mut self) {
        if self.hover_ticks < self.threshold {
            self.hover_ticks += 1;
        } else if !self.visible {
            self.visible = true;
        }
    }

    /// Helper method to check if the tooltip is visible.
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Helper method to get the current hover ticks.
    pub fn get_hover_ticks(&self) -> u32 {
        self.hover_ticks
    }
}
