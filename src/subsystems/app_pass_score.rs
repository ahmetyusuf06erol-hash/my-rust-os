use core::cmp;

/// Scores a password based on its complexity.
///
/// The score is calculated as follows:
/// - Base score is the length of the password, capped at 100.
/// - +10 points for each type of character (uppercase, lowercase, digit, symbol).
///
/// # Arguments
///
/// * `password` - A string slice that holds the password to be scored.
///
/// # Returns
///
/// * A `u8` representing the score of the password.
pub fn score_password(password: &str) -> u8 {
    let mut score = 0;
    let mut has_upper = false;
    let mut has_lower = false;
    let mut has_digit = false;
    let mut has_symbol = false;

    for c in password.chars() {
        if c.is_uppercase() {
            has_upper = true;
        } else if c.is_lowercase() {
            has_lower = true;
        } else if c.is_digit(10) {
            has_digit = true;
        } else {
            has_symbol = true;
        }
    }

    score += cmp::min(password.len() as u8, 100);
    if has_upper { score += 10; }
    if has_lower { score += 10; }
    if has_digit { score += 10; }
    if has_symbol { score += 10; }

    score
}

/// Checks if a password meets the minimum length requirement.
///
/// # Arguments
///
/// * `password` - A string slice that holds the password to be checked.
///
/// # Returns
///
/// * `bool` indicating whether the password meets the minimum length requirement.
pub fn is_password_length_valid(password: &str) -> bool {
    password.len() >= 8
}

/// Checks if a password contains at least one uppercase, one lowercase, one digit, and one symbol.
///
/// # Arguments
///
/// * `password` - A string slice that holds the password to be checked.
///
/// # Returns
///
/// * `bool` indicating whether the password meets the complexity requirements.
pub fn is_password_complex(password: &str) -> bool {
    let mut has_upper = false;
    let mut has_lower = false;
    let mut has_digit = false;
    let mut has_symbol = false;

    for c in password.chars() {
        if c.is_uppercase() {
            has_upper = true;
        } else if c.is_lowercase() {
            has_lower = true;
        } else if c.is_digit(10) {
            has_digit = true;
        } else {
            has_symbol = true;
        }
    }

    has_upper && has_lower && has_digit && has_symbol
}
