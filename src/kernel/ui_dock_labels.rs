pub fn dock_label(idx: usize) -> &'static str {
    match idx {
        0 => "Terminal",
        1 => "Files",
        2 => "Monitor",
        3 => "Calculator",
        4 => "Notepad",
        5 => "Settings",
        6 => "Theme",
        _ => "Shell",
    }
}
