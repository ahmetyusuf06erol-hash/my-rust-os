#[allow(warnings)]
#[path = "../src/subsystems/net_wireguard.rs"]
mod target;

use target::*;

#[test]
fn test_msg_name() {
    assert!(msg_name(INIT) == "INIT");
    assert!(msg_name(RESP) == "RESP");
    assert!(msg_name(COOKIE) == "COOKIE");
    assert!(msg_name(DATA) == "DATA");
    assert!(msg_name(5) == "UNKNOWN");
}

#[test]
fn test_is_valid_msg_type() {
    assert!(is_valid_msg_type(INIT));
    assert!(is_valid_msg_type(RESP));
    assert!(is_valid_msg_type(COOKIE));
    assert!(is_valid_msg_type(DATA));
    assert!(!is_valid_msg_type(5));
}

#[test]
fn test_msg_type_from_str() {
    assert!(msg_type_from_str("INIT") == Some(INIT));
    assert!(msg_type_from_str("RESP") == Some(RESP));
    assert!(msg_type_from_str("COOKIE") == Some(COOKIE));
    assert!(msg_type_from_str("DATA") == Some(DATA));
    assert!(msg_type_from_str("UNKNOWN") == None);
}
