pub fn c_strlen(buf: &[u8]) -> usize {
    buf.iter().position(|&b| b == 0).unwrap_or(buf.len())
}

pub fn c_atoi(s: &[u8]) -> i32 {
    let mut i = 0;
    let mut neg = false;
    if s[i] == b'-' {
        neg = true;
        i += 1;
    }
    let mut result = 0;
    while i < s.len() && s[i] >= b'0' && s[i] <= b'9' {
        result = result * 10 + (s[i] - b'0') as i32;
        i += 1;
    }
    if neg { -result } else { result }
}

pub fn c_memcmp(a: &[u8], b: &[u8], n: usize) -> i32 {
    for i in 0..n {
        if a[i] != b[i] {
            return a[i] as i32 - b[i] as i32;
        }
    }
    0
}
