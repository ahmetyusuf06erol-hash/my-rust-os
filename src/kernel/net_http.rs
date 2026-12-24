#[derive(Copy, Clone, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Head,
    Other,
}

pub fn parse_method(req: &[u8]) -> HttpMethod {
    match req {
        b"GET " => HttpMethod::Get,
        b"POST " => HttpMethod::Post,
        b"HEAD " => HttpMethod::Head,
        _ => HttpMethod::Other,
    }
}
