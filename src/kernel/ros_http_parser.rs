#![allow(dead_code)]
#[derive(Copy, Clone)]
pub struct ParsedUrl<'a> {
    pub scheme: &'a str,
    pub host: &'a str,
    pub path: &'a str,
}

pub fn split_url(url: &str) -> ParsedUrl<'_> {
    let scheme_end = url.find("://").expect("Invalid URL");
    let scheme = &url[..scheme_end];
    let rest = &url[scheme_end + 3..];
    let path_start = rest.find('/').unwrap_or(rest.len());
    let host = &rest[..path_start];
    let path = &rest[path_start..];
    ParsedUrl { scheme, host, path }
}

pub fn parse_http_status(resp: &[u8]) -> Option<u16> {
    const HTTP_PREFIX: &[u8] = b"HTTP/1.1 ";
    if resp.starts_with(HTTP_PREFIX) {
        let status_start = HTTP_PREFIX.len();
        let status_end = resp.iter().position(|&b| b == b' ').unwrap();
        let status_bytes = &resp[status_start..status_end];
        core::str::from_utf8(status_bytes)
            .ok()
            .and_then(|status_str| status_str.parse().ok())
    } else {
        None
    }
}
