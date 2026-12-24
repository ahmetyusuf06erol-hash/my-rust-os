#![allow(dead_code)]
// Aurora Web & Intranet Browser state (5 internal pages, address bar editing, history)

pub const PAGE_HOME: u8 = 0;
pub const PAGE_REACTOS: u8 = 1;
pub const PAGE_DRIVERS: u8 = 2;
pub const PAGE_MEDIA: u8 = 3;
pub const PAGE_NET: u8 = 4;

pub fn page_url(pid: u8) -> &'static str {
    match pid {
        1 => "aurora://reactos",
        2 => "aurora://drivers",
        3 => "aurora://media",
        4 => "http://10.0.2.2",
        _ => "aurora://home",
    }
}

pub struct BrowserState {
    pub url: [u8; 48],
    pub url_len: usize,
    pub page_id: u8,
    pub history: [u8; 8],
    pub hist_len: usize,
    pub req_count: u32,
    pub editing: bool,
}

impl BrowserState {
    pub const fn new() -> Self {
        let mut url = [0u8; 48];
        let src = b"aurora://home";
        let mut i = 0;
        while i < src.len() {
            url[i] = src[i];
            i += 1;
        }
        Self { url, url_len: 13, page_id: 0, history: [0; 8], hist_len: 0, req_count: 1, editing: false }
    }

    pub fn url_str(&self) -> &str {
        core::str::from_utf8(&self.url[..self.url_len]).unwrap_or("aurora://home")
    }

    pub fn set_url(&mut self, s: &str) {
        let b = s.as_bytes();
        let n = b.len().min(47);
        self.url[..n].copy_from_slice(&b[..n]);
        self.url_len = n;
    }

    pub fn navigate(&mut self, pid: u8) {
        let pid = pid % 5;
        if self.hist_len < 8 {
            self.history[self.hist_len] = self.page_id;
            self.hist_len += 1;
        } else {
            for i in 0..7 {
                self.history[i] = self.history[i + 1];
            }
            self.history[7] = self.page_id;
        }
        self.page_id = pid;
        self.set_url(page_url(pid));
        self.req_count = self.req_count.wrapping_add(1);
        self.editing = false;
    }

    pub fn go_back(&mut self) {
        if self.hist_len > 0 {
            self.hist_len -= 1;
            let p = self.history[self.hist_len];
            self.page_id = p;
            self.set_url(page_url(p));
        }
    }

    pub fn push_char(&mut self, b: u8) {
        if b >= 32 && b <= 126 && self.url_len < 47 {
            self.url[self.url_len] = b;
            self.url_len += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.url_len > 0 {
            self.url_len -= 1;
        }
    }

    fn has(&self, pat: &[u8]) -> bool {
        let h = &self.url[..self.url_len];
        if pat.len() > h.len() {
            return false;
        }
        for i in 0..=(h.len() - pat.len()) {
            let mut ok = true;
            for j in 0..pat.len() {
                let a = if h[i + j] >= b'A' && h[i + j] <= b'Z' { h[i + j] + 32 } else { h[i + j] };
                if a != pat[j] {
                    ok = false;
                    break;
                }
            }
            if ok {
                return true;
            }
        }
        false
    }

    pub fn submit_url(&mut self) {
        let pid = if self.has(b"react") {
            1
        } else if self.has(b"drv") || self.has(b"driver") || self.has(b"surucu") {
            2
        } else if self.has(b"med") || self.has(b"wav") {
            3
        } else if self.has(b"10.0") || self.has(b"net") || self.has(b"http") {
            4
        } else {
            0
        };
        self.navigate(pid);
    }
}
