/// A gradient of colors for the desktop wallpaper.
pub const FROST_GRADIENT: [(u8, u8, u8); 10] = [
    (0, 0, 0),
    (0, 0, 255),
    (0, 255, 255),
    (0, 255, 0),
    (255, 255, 0),
    (255, 0, 0),
    (255, 0, 255),
    (128, 0, 128),
    (0, 0, 0),
    (0, 0, 0),
];

/// Converts a color from RGB to grayscale.
pub fn rgb_to_grayscale(r: u8, g: u8, b: u8) -> u8 {
    (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) as u8
}

/// Applies a gradient to a pixel based on its position.
pub fn apply_gradient(x: usize, y: usize) -> (u8, u8, u8) {
    let index = (x + y) % FROST_GRADIENT.len();
    FROST_GRADIENT[index]
}

/// Converts a pixel to grayscale using the provided gradient.
pub fn apply_gradient_to_pixel(x: usize, y: usize) -> (u8, u8, u8) {
    let gradient_color = apply_gradient(x, y);
    (rgb_to_grayscale(gradient_color.0, gradient_color.1, gradient_color.2), rgb_to_grayscale(gradient_color.0, gradient_color.1, gradient_color.2), rgb_to_grayscale(gradient_color.0, gradient_color.1, gradient_color.2))
}

/// Applies a gradient to a pixel and returns the grayscale value.
pub fn get_grayscale_value(x: usize, y: usize) -> u8 {
    let gradient_color = apply_gradient(x, y);
    rgb_to_grayscale(gradient_color.0, gradient_color.1, gradient_color.2)
}
