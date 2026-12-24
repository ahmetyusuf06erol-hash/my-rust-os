#[derive(Debug, PartialEq)]
enum SameSite {
    Strict,
    Lax,
    None,
}

struct Cookie {
    expires: Option<u64>,
    samesite: SameSite,
}

impl Cookie {
    fn new(expires: Option<u64>, samesite: SameSite) -> Self {
        Cookie { expires, samesite }
    }

    fn is_expired(&self, now: u64) -> bool {
        self.expires.map_or(false, |exp| exp < now)
    }
}
