#[derive(Copy, Clone)]
pub struct HidMouse {
    pub buttons: u8,
    pub dx: i8,
    pub dy: i8,
    pub wheel: i8,
}

impl HidMouse {
    /// Decodes a HID mouse packet from a buffer.
    /// Returns `None` if the buffer is too short.
    pub fn decode(buf: &[u8]) -> Option<HidMouse> {
        if buf.len() < 3 {
            return None;
        }
        Some(HidMouse {
            buttons: buf[0],
            dx: buf[1] as i8,
            dy: buf[2] as i8,
            wheel: 0,
        })
    }

    /// Creates a new `HidMouse` instance with default values.
    pub const fn new() -> HidMouse {
        HidMouse {
            buttons: 0,
            dx: 0,
            dy: 0,
            wheel: 0,
        }
    }
}
