/// Checks if the HTTP status code indicates a captive portal redirect.
///
/// # Arguments
///
/// * `status` - The HTTP status code to check.
///
/// # Returns
///
/// * `true` if the status code is either 204 (No Content) or 302 (Found), indicating a captive portal redirect.
/// * `false` otherwise.
pub fn is_captive_redirect(status: u16) -> bool {
    status == 204 || status == 302
}

/// Checks if the HTTP status code indicates a successful 204 response.
///
/// # Arguments
///
/// * `status` - The HTTP status code to check.
///
/// # Returns
///
/// * `true` if the status code is 204 (No Content), indicating a successful 204 response.
/// * `false` otherwise.
pub fn is_online_204(status: u16) -> bool {
    status == 204
}

/// Helper method to check if a given HTTP status code is a redirect.
///
/// # Arguments
///
/// * `status` - The HTTP status code to check.
///
/// # Returns
///
/// * `true` if the status code is a redirect (3xx).
/// * `false` otherwise.
pub fn is_redirect(status: u16) -> bool {
    (300..=399).contains(&status)
}

/// Helper method to check if a given HTTP status code is a client error.
///
/// # Arguments
///
/// * `status` - The HTTP status code to check.
///
/// # Returns
///
/// * `true` if the status code is a client error (4xx).
/// * `false` otherwise.
pub fn is_client_error(status: u16) -> bool {
    (400..=499).contains(&status)
}
