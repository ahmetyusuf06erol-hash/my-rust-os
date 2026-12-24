const WM_PAINT: u32 = 0x000F;
const WM_KEYDOWN: u32 = 0x0100;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_CLOSE: u32 = 0x0010;

/// Returns the name of a Windows message as a string.
///
/// # Arguments
///
/// * `msg` - The message code to look up.
///
/// # Returns
///
/// A string slice representing the name of the message.
fn message_name(msg: u32) -> &'static str {
    match msg {
        WM_PAINT => "WM_PAINT",
        WM_KEYDOWN => "WM_KEYDOWN",
        WM_LBUTTONDOWN => "WM_LBUTTONDOWN",
        WM_MOUSEMOVE => "WM_MOUSEMOVE",
        WM_CLOSE => "WM_CLOSE",
        _ => "Unknown",
    }
}

/// Checks if the given message is a paint message.
///
/// # Arguments
///
/// * `msg` - The message code to check.
///
/// # Returns
///
/// `true` if the message is a paint message, `false` otherwise.
fn is_paint_message(msg: u32) -> bool {
    msg == WM_PAINT
}

/// Checks if the given message is a close message.
///
/// # Arguments
///
/// * `msg` - The message code to check.
///
/// # Returns
///
/// `true` if the message is a close message, `false` otherwise.
fn is_close_message(msg: u32) -> bool {
    msg == WM_CLOSE
}
