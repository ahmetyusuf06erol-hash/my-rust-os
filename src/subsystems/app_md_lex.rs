/// Classifies a line of text into one of several types.
///
/// # Arguments
///
/// * `line` - A string slice that holds the line to classify.
///
/// # Returns
///
/// * `LineType` - The type of the line.
pub fn classify_line(line: &str) -> LineType {
    if line.starts_with('#') {
        LineType::Heading
    } else if line.starts_with('*') || line.starts_with('-') || line.starts_with('+') {
        LineType::Bullet
    } else if line.starts_with('`') && line.matches('`').count() >= 3 {
        LineType::CodeFence
    } else if line.starts_with('>') {
        LineType::Quote
    } else {
        LineType::Paragraph
    }
}

/// Checks if a line is a heading.
///
/// # Arguments
///
/// * `line` - A string slice that holds the line to check.
///
/// # Returns
///
/// * `bool` - True if the line is a heading, false otherwise.
pub fn is_heading(line: &str) -> bool {
    line.starts_with('#')
}

/// Checks if a line is a bullet point.
///
/// # Arguments
///
/// * `line` - A string slice that holds the line to check.
///
/// # Returns
///
/// * `bool` - True if the line is a bullet point, false otherwise.
pub fn is_bullet(line: &str) -> bool {
    line.starts_with('*') || line.starts_with('-') || line.starts_with('+')
}

enum LineType {
    Heading,
    Bullet,
    CodeFence,
    Quote,
    Paragraph,
}
