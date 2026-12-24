use core::num::NonZeroUsize;

#[derive(Debug)]
struct Monitor {
    x: isize,
    y: isize,
    width: NonZeroUsize,
    height: NonZeroUsize,
    primary: bool,
}

impl Monitor {
    /// Creates a new monitor with the given parameters.
    /// 
    /// # Arguments
    /// 
    /// * `x` - The x-coordinate of the monitor.
    /// * `y` - The y-coordinate of the monitor.
    /// * `width` - The width of the monitor.
    /// * `height` - The height of the monitor.
    /// * `primary` - Whether this monitor is the primary monitor.
    /// 
    /// # Returns
    /// 
    /// A new `Monitor` instance.
    pub fn new(x: isize, y: isize, width: usize, height: usize, primary: bool) -> Self {
        Monitor {
            x,
            y,
            width: NonZeroUsize::new(width).expect("Width must be non-zero"),
            height: NonZeroUsize::new(height).expect("Height must be non-zero"),
            primary,
        }
    }

    /// Finds the monitor at the given pixel coordinates.
    /// 
    /// # Arguments
    /// 
    /// * `px` - The x-coordinate of the pixel.
    /// * `py` - The y-coordinate of the pixel.
    /// * `monitors` - A slice of monitors to search through.
    /// 
    /// # Returns
    /// 
    /// An `Option` containing a reference to the monitor at the given coordinates, or `None` if no monitor is found.
    pub fn monitor_at(px: isize, py: isize, monitors: &[Monitor]) -> Option<&Monitor> {
        monitors.iter().find(|m| px >= m.x && px < m.x + m.width.get() as isize && py >= m.y && py < m.y + m.height.get() as isize)
    }
}

fn main() {
    let monitors = [
        Monitor::new(0, 0, 1920, 1080, true),
        Monitor::new(1920, 0, 1920, 1080, false),
        Monitor::new(0, 1080, 1920, 1080, false),
        Monitor::new(1920, 1080, 1920, 1080, false),
    ];

    let px = 1000;
    let py = 500;
    if let Some(monitor) = Monitor::monitor_at(px, py, &monitors) {
        core::debug_assert!(false, "monitor: {:?}", monitor);
    } else {
        core::debug_assert!(false, "No monitor found at ({}, {})", px, py);
    }
}
