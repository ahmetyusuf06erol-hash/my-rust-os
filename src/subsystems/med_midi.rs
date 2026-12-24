/// Decodes a MIDI status byte into a command and velocity, if valid.
///
/// # Arguments
///
/// * `byte` - The MIDI status byte to decode.
///
/// # Returns
///
/// * `Some((command, velocity))` if the byte is a valid MIDI status byte.
/// * `None` if the byte is not a valid MIDI status byte.
pub fn decode_midi_status_byte(byte: u8) -> Option<(u8, bool)> {
    match byte & 0xF0 {
        0x80 => Some((byte & 0x0F, false)),
        0x90 => Some((byte & 0x0F, true)),
        0xB0 => Some((byte & 0x0F, true)),
        _ => None,
    }
}

/// Checks if a MIDI status byte is a note on or off message.
///
/// # Arguments
///
/// * `byte` - The MIDI status byte to check.
///
/// # Returns
///
/// * `true` if the byte is a note on or off message.
/// * `false` otherwise.
pub fn is_midi_note_message(byte: u8) -> bool {
    matches!(byte & 0xF0, 0x90 | 0x80)
}

/// Checks if a MIDI status byte is a control change message.
///
/// # Arguments
///
/// * `byte` - The MIDI status byte to check.
///
/// # Returns
///
/// * `true` if the byte is a control change message.
/// * `false` otherwise.
pub fn is_midi_control_change_message(byte: u8) -> bool {
    matches!(byte & 0xF0, 0xB0)
}
