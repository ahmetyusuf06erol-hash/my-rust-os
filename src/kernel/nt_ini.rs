pub fn get_ini_value<'a>(ini_text: &'a str, target_key: &str) -> Option<&'a str> {
    for line in ini_text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('[') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            if key.eq_ignore_ascii_case(target_key) {
                return Some(value.trim());
            }
        }
    }
    None
}
