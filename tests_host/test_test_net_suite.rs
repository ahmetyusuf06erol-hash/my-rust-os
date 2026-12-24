#[allow(warnings)]
#[path = "../src/subsystems/test_net_suite.rs"]
mod target;

#[test]
fn test_is_rfc1918() {
    assert!(target::is_rfc1918([10, 0, 0, 1]));
    assert!(target::is_rfc1918([172, 16, 0, 1]));
    assert!(target::is_rfc1918([192, 168, 0, 1]));
    assert!(!target::is_rfc1918([8, 8, 8, 8]));
}

#[test]
fn test_is_loopback() {
    assert!(target::is_loopback([127, 0, 0, 1]));
    assert!(!target::is_loopback([192, 168, 1, 1]));
}

#[test]
fn test_is_multicast() {
    assert!(target::is_multicast([224, 0, 0, 1]));
    assert!(!target::is_multicast([192, 168, 1, 1]));
}

#[test]
fn test_is_broadcast() {
    assert!(target::is_broadcast([255, 255, 255, 255]));
    assert!(!target::is_broadcast([192, 168, 1, 1]));
}
