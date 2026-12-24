/// Classifies an x86 opcode based on its value.
///
/// # Arguments
///
/// * `opcode` - A single byte representing an x86 opcode.
///
/// # Returns
///
/// A static string slice describing the opcode.
pub fn classify_opcode(opcode: u8) -> &'static str {
    match opcode {
        0x90 => "NOP",
        0xC3 => "RET",
        0xCC => "INT3",
        0xE8 => "CALL",
        0xE9 => "JMP",
        _ => "OP",
    }
}

/// Checks if the given opcode is a control transfer instruction.
///
/// # Arguments
///
/// * `opcode` - A single byte representing an x86 opcode.
///
/// # Returns
///
/// `true` if the opcode is a control transfer instruction, `false` otherwise.
pub fn is_control_transfer(opcode: u8) -> bool {
    matches!(opcode, 0xC3 | 0xE8 | 0xE9)
}

/// Checks if the given opcode is a call instruction.
///
/// # Arguments
///
/// * `opcode` - A single byte representing an x86 opcode.
///
/// # Returns
///
/// `true` if the opcode is a call instruction, `false` otherwise.
pub fn is_call(opcode: u8) -> bool {
    opcode == 0xE8
}
