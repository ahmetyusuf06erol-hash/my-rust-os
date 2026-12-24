pub fn drive_letter(path: &str) -> Option<u8> {
    path.chars().next().and_then(|c| if c.is_ascii_alphabetic() { Some(c as u8) } else { None })
}

pub fn is_absolute_win_path(path: &str) -> bool {
    path.len() > 2 && path.chars().nth(1) == Some(':') && path.chars().nth(2) == Some('\\')
}

pub fn file_ext(path: &str) -> Option<&str> {
    path.rfind('.').map(|i| &path[i + 1..])
}
