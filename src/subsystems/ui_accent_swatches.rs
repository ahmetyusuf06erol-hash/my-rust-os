/// Accent color constants.
pub const ACCENTS: [u32; 8] = [0x38BDF8, 0xA855F7, 0x34D399, 0xF43F5E, 0xF59E0B, 0x60A5FA, 0x818CF8, 0x2DD4BF];

/// Returns the accent color at the given index.
///
/// # Arguments
///
/// * `i` - The index of the accent color.
///
/// # Returns
///
/// * The accent color as a `u32`.
///
/// # Examples
///
/// ```
/// assert_eq!(ui_accent_swatches::accent_at(0), 0x38BDF8);
/// assert_eq!(ui_accent_swatches::accent_at(8), 0x38BDF8);
/// ```
pub fn accent_at(i: usize) -> u32 {
    ACCENTS[i % ACCENTS.len()]
}

/// Returns the name of the accent color at the given index.
///
/// # Arguments
///
/// * `i` - The index of the accent color.
///
/// # Returns
///
/// * The name of the accent color as a `&'static str`.
///
/// # Examples
///
/// ```
/// assert_eq!(ui_accent_swatches::accent_name(0), "Cyan");
/// assert_eq!(ui_accent_swatches::accent_name(8), "Invalid");
/// ```
pub fn accent_name(i: usize) -> &'static str {
    match i % ACCENTS.len() {
        0 => "Cyan",
        1 => "Purple",
        2 => "Green",
        3 => "Red",
        4 => "Yellow",
        5 => "Blue",
        6 => "Indigo",
        7 => "Teal",
        _ => "Invalid",
    }
}

/// Returns the number of accent colors.
///
/// # Returns
///
/// * The number of accent colors as a `usize`.
///
/// # Examples
///
/// ```
/// assert_eq!(ui_accent_swatches::accent_count(), 8);
/// ```
pub fn accent_count() -> usize {
    ACCENTS.len()
}

/// Returns the index of the given accent color.
///
/// # Arguments
///
/// * `color` - The accent color as a `u32`.
///
/// # Returns
///
/// * The index of the accent color as a `usize`, or `None` if the color is not found.
///
/// # Examples
///
/// ```
/// assert_eq!(ui_accent_swatches::accent_index(0x38BDF8), Some(0));
/// assert_eq!(ui_accent_swatches::accent_index(0x123456), None);
/// ```
pub fn accent_index(color: u32) -> Option<usize> {
    ACCENTS.iter().position(|&c| c == color)
}
