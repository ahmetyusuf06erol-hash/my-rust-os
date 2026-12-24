use core::mem::size_of;

const MODES: [(u32, u32); 8] = [
    (800, 600),
    (1024, 768),
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
    (4096, 2160),
    (5120, 2880),
];

/// Finds the best mode that matches the given width and height.
///
/// # Arguments
///
/// * `width` - The desired width of the mode.
/// * `height` - The desired height of the mode.
///
/// # Returns
///
/// * `Some((u32, u32))` - The best mode that matches the given width and height.
/// * `None` - No suitable mode found.
pub fn find_best_mode(width: u32, height: u32) -> Option<(u32, u32)> {
    MODES.iter().find(|&&(w, h)| w == width && h == height).copied()
}

/// Prints the best mode to a UART-based print function.
///
/// # Arguments
///
/// * `width` - The width of the mode.
/// * `height` - The height of the mode.
pub fn print_best_mode(width: u32, height: u32) {
    match find_best_mode(width, height) {
        Some(mode) => {
            // Use a custom print function or implement a simple UART-based print function
            // For example:
            // uart_print!("Best mode: {}x{}", mode.0, mode.1);
        }
        None => {
            // Use a custom print function or implement a simple UART-based print function
            // For example:
            // uart_print!("No suitable mode found");
        }
    }
}

fn main() {
    print_best_mode(1920, 1080);
}
