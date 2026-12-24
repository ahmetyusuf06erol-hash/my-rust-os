pub const HTTP_OK: u16 = 200;
pub const HTTP_NOT_FOUND: u16 = 404;
pub const HTTP_SERVER_ERR: u16 = 500;

pub fn is_success(code: u16) -> bool {
    (200..=299).contains(&code)
}

pub fn status_text(code: u16) -> &'static str {
    match code {
        HTTP_OK => "OK",
        HTTP_NOT_FOUND => "Not Found",
        HTTP_SERVER_ERR => "Internal Server Error",
        _ => "Unknown",
    }
}
