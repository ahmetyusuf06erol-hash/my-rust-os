pub mod utf16 {
    pub fn utf16_len(slice: &[u16]) -> usize {
        slice.iter().position(|&c| c == 0).unwrap_or(slice.len())
    }

    pub fn utf16_eq_ascii_ignore_case(w: &[u16], ascii: &str) -> bool {
        let w_len = utf16_len(w);
        if w_len != ascii.len() {
            return false;
        }
        w.iter().take(w_len).zip(ascii.chars()).all(|(&w_char, ascii_char)| {
            w_char == ascii_char as u16 || w_char == ascii_char.to_ascii_lowercase() as u16
        })
    }

    pub fn ascii_to_utf16(src: &str, dst: &mut [u16]) -> usize {
        let src_len = src.len();
        let dst_len = dst.len();
        let min_len = src_len.min(dst_len);
        for i in 0..min_len {
            dst[i] = src.as_bytes()[i] as u16;
        }
        dst[min_len] = 0;
        min_len
    }
}
