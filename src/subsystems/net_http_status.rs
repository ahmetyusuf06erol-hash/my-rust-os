/// Returns the HTTP status phrase for the given status code.
///
/// # Arguments
///
/// * `code` - A 16-bit unsigned integer representing the HTTP status code.
///
/// # Returns
///
/// A static string slice representing the HTTP status phrase.
pub fn http_phrase(code: u16) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}

/// Checks if the given HTTP status code is a success code.
///
/// # Arguments
///
/// * `code` - A 16-bit unsigned integer representing the HTTP status code.
///
/// # Returns
///
/// `true` if the status code is a success code, `false` otherwise.
pub fn is_success(code: u16) -> bool {
    code >= 200 && code < 300
}

/// Checks if the given HTTP status code is a client error code.
///
/// # Arguments
///
/// * `code` - A 16-bit unsigned integer representing the HTTP status code.
///
/// # Returns
///
/// `true` if the status code is a client error code, `false` otherwise.
pub fn is_client_error(code: u16) -> bool {
    code >= 400 && code < 500
}
