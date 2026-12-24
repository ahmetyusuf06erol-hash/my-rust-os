/// VirtIOMemBalloon manages memory ballooning for a VirtIO device.
pub struct VirtIOMemBalloon {
    /// Target number of pages the balloon should maintain.
    target_pages: usize,
    /// Current number of pages the balloon is maintaining.
    actual_pages: usize,
    /// Number of pages to add when inflating the balloon.
    inflate_step: usize,
    /// Number of pages to remove when deflating the balloon.
    deflate_step: usize,
}

impl VirtIOMemBalloon {
    /// Creates a new VirtIOMemBalloon with the given target pages and step sizes.
    pub fn new(target_pages: usize, inflate_step: usize, deflate_step: usize) -> Self {
        VirtIOMemBalloon {
            target_pages,
            actual_pages: target_pages,
            inflate_step,
            deflate_step,
        }
    }

    /// Increases the number of pages the balloon is maintaining by the inflate step.
    pub fn inflate(&mut self) {
        if self.actual_pages < self.target_pages {
            self.actual_pages += self.inflate_step;
        }
    }

    /// Decreases the number of pages the balloon is maintaining by the deflate step.
    pub fn deflate(&mut self) {
        if self.actual_pages > self.target_pages {
            self.actual_pages -= self.deflate_step;
        }
    }
}
