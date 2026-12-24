/// Calculates the dimensions for different quality levels based on the output dimensions.
///
/// # Arguments
///
/// * `out_w` - The output width.
/// * `out_h` - The output height.
///
/// # Returns
///
/// A tuple containing the dimensions for quality, balanced, and performance levels.
fn render_dims(out_w: u32, out_h: u32) -> (u32, u32) {
    let quality = 0.67;
    let balanced = 0.58;
    let performance = 0.50;

    let upscale_factor = |factor: f32| (out_w as f32 * factor) as u32;

    let quality_dims = (upscale_factor(quality), upscale_factor(quality));
    let balanced_dims = (upscale_factor(balanced), upscale_factor(balanced));
    let performance_dims = (upscale_factor(performance), upscale_factor(performance));

    quality_dims
}

/// Upscales the given dimensions by the specified factor.
///
/// # Arguments
///
/// * `dims` - The dimensions to upscale.
/// * `factor` - The upscale factor.
///
/// # Returns
///
/// The upscaled dimensions.
fn upscale_dims(dims: (u32, u32), factor: f32) -> (u32, u32) {
    let upscale_factor = |dim: u32, factor: f32| (dim as f32 * factor) as u32;
    (upscale_factor(dims.0, factor), upscale_factor(dims.1, factor))
}

/// Scales the given dimensions to the nearest multiples of 16.
///
/// # Arguments
///
/// * `dims` - The dimensions to scale.
///
/// # Returns
///
/// The scaled dimensions.
fn scale_to_nearest_16(dims: (u32, u32)) -> (u32, u32) {
    let scale_to_16 = |dim: u32| (dim + 15) & !15;
    (scale_to_16(dims.0), scale_to_16(dims.1))
}
