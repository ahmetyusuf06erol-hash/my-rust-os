const MAKE_CRED: u8 = 1;
const GET_ASSERT: u8 = 2;
const GET_INFO: u8 = 4;

/// Returns the name of the FIDO2 command as a string.
///
/// # Arguments
///
/// * `cmd` - A u8 representing the FIDO2 command.
///
/// # Returns
///
/// A &'static str representing the name of the command.
fn cmd_name(cmd: u8) -> &'static str {
    match cmd {
        MAKE_CRED => "MAKE_CRED",
        GET_ASSERT => "GET_ASSERT",
        GET_INFO => "GET_INFO",
        _ => "UNKNOWN",
    }
}

/// Checks if the provided command is valid.
///
/// # Arguments
///
/// * `cmd` - A u8 representing the FIDO2 command.
///
/// # Returns
///
/// A bool indicating if the command is valid.
fn is_valid_cmd(cmd: u8) -> bool {
    matches!(cmd, MAKE_CRED | GET_ASSERT | GET_INFO)
}

/// Converts a command to a human-readable string.
///
/// # Arguments
///
/// * `cmd` - A u8 representing the FIDO2 command.
///
/// # Returns
///
/// A &'static str representing the human-readable command.
fn cmd_to_string(cmd: u8) -> &'static str {
    match cmd {
        MAKE_CRED => "Make Credential",
        GET_ASSERT => "Get Assertion",
        GET_INFO => "Get Info",
        _ => "Unknown",
    }
}
