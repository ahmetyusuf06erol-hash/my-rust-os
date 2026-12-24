#[allow(warnings)]
#[path = "../src/subsystems/net_http_status.rs"]
mod target;

#[test]
fn test_http_phrase() {
    assert!(target::http_phrase(200) == "OK");
    assert!(target::http_phrase(404) == "Not Found");
    assert!(target::http_phrase(500) == "Internal Server Error");
    assert!(target::http_phrase(100) == "Unknown");
}

#[test]
fn test_is_success() {
    assert!(target::is_success(200));
    assert!(target::is_success(201));
    assert!(!target::is_success(400));
    assert!(!target::is_success(500));
}

#[test]
fn test_is_client_error() {
    assert!(!target::is_client_error(200));
    assert!(!target::is_client_error(201));
    assert!(target::is_client_error(400));
    assert!(!target::is_client_error(500));
}
