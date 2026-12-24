pub const INIT: u8 = 1;
pub const RESP: u8 = 2;
pub const COOKIE: u8 = 3;
pub const DATA: u8 = 4;

pub fn msg_name(msg_type: u8) -> &'static str {
    match msg_type {
        INIT => "INIT",
        RESP => "RESP",
        COOKIE => "COOKIE",
        DATA => "DATA",
        _ => "UNKNOWN",
    }
}

pub fn is_valid_msg_type(msg_type: u8) -> bool {
    matches!(msg_type, INIT | RESP | COOKIE | DATA)
}

pub fn msg_type_from_str(msg_name: &str) -> Option<u8> {
    match msg_name {
        "INIT" => Some(INIT),
        "RESP" => Some(RESP),
        "COOKIE" => Some(COOKIE),
        "DATA" => Some(DATA),
        _ => None,
    }
}
