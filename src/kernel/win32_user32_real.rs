pub extern "win64" fn u32_get_system_metrics(index: i32) -> i32 {
    match index {
        0 => 1024,
        1 => 768,
        _ => 0,
    }
}

pub extern "win64" fn u32_message_beep(_kind: u32) -> u32 {
    1
}
