/// Checks if a string looks like a secret or token.
///
/// # Arguments
///
/// * `s` - A string slice to check.
///
/// # Returns
///
/// * `true` if the string looks like a secret or token, `false` otherwise.
pub fn looks_like_secret(s: &str) -> bool {
    if s.len() < 8 {
        return false;
    }
    if s.starts_with("secret_") || s.starts_with("token_") {
        return true;
    }
    if s.chars().filter(|c| c.is_alphanumeric()).count() != s.len() {
        return false;
    }
    if s.chars().filter(|c| c.is_uppercase()).count() > 0 {
        return false;
    }
    if s.chars().filter(|c| c.is_numeric()).count() > 0 {
        return false;
    }
    true
}

/// Checks if a string contains only lowercase alphanumeric characters.
///
/// # Arguments
///
/// * `s` - A string slice to check.
///
/// # Returns
///
/// * `true` if the string contains only lowercase alphanumeric characters, `false` otherwise.
pub fn is_lowercase_alphanumeric(s: &str) -> bool {
    s.chars().all(|c| c.is_alphanumeric() && c.is_lowercase())
}

/// Checks if a string contains only uppercase alphanumeric characters.
///
/// # Arguments
///
/// * `s` - A string slice to check.
///
/// # Returns
///
/// * `true` if the string contains only uppercase alphanumeric characters, `false` otherwise.
pub fn is_uppercase_alphanumeric(s: &str) -> bool {
    s.chars().all(|c| c.is_alphanumeric() && c.is_uppercase())
}
