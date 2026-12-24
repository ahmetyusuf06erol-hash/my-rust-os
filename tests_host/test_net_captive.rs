#[allow(warnings)]
#[path = "../src/subsystems/net_captive.rs"]
mod target;

#[test]
fn test_is_captive_redirect() {
    assert!(target::is_captive_redirect(204));
    assert!(target::is_captive_redirect(302));
    assert!(!target::is_captive_redirect(200));
    assert!(!target::is_captive_redirect(404));
}

#[test]
fn test_is_online_204() {
    assert!(target::is_online_204(204));
    assert!(!target::is_online_204(302));
    assert!(!target::is_online_204(404));
}

#[test]
fn test_is_redirect() {
    assert!(target::is_redirect(301));
    assert!(target::is_redirect(302));
    assert!(target::is_redirect(307));
    assert!(!target::is_redirect(200));
    assert!(!target::is_redirect(404));
}

#[test]
fn test_is_client_error() {
    assert!(target::is_client_error(400));
    assert!(target::is_client_error(404));
    assert!(target::is_client_error(403));
    assert!(!target::is_client_error(200));
    assert!(!target::is_client_error(302));
}
