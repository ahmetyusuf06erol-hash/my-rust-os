/// Represents the weight of a font.
pub const THIN: u16 = 100;
/// Represents the normal weight of a font.
pub const NORMAL: u16 = 400;
/// Represents the bold weight of a font.
pub const BOLD: u16 = 700;

/// Checks if the given font weight is bold.
///
/// # Arguments
///
/// * `weight` - The font weight to check.
///
/// # Returns
///
/// * `true` if the weight is bold, `false` otherwise.
pub fn is_bold(weight: u16) -> bool {
    weight >= BOLD
}

/// Converts a font weight to a string representation.
///
/// # Arguments
///
/// * `weight` - The font weight to convert.
///
/// # Returns
///
/// * A string slice representing the font weight.
pub fn weight_to_string(weight: u16) -> &'static str {
    match weight {
        THIN => "Thin",
        NORMAL => "Normal",
        BOLD => "Bold",
        _ => "Unknown",
    }
}

/// Returns the font weight that is closest to the given value.
///
/// # Arguments
///
/// * `value` - The value to find the closest font weight for.
///
/// # Returns
///
/// * The closest font weight.
pub fn closest_weight(value: u16) -> u16 {
    if value <= THIN {
        THIN
    } else if value >= BOLD {
        BOLD
    } else {
        NORMAL
    }
}
