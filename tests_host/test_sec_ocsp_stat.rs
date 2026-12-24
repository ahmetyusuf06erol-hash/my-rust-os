#[allow(warnings)]
#[path = "../src/subsystems/sec_ocsp_stat.rs"]
mod target;

use target::{OCSPStatus, OCSPStatus::*};

#[test]
fn test_is_trusted() {
    assert!(Good.is_trusted());
    assert!(!Revoked.is_trusted());
    assert!(!Unknown.is_trusted());
}

#[test]
fn test_to_string() {
    assert_eq!(Good.to_string(), "Good");
    assert_eq!(Revoked.to_string(), "Revoked");
    assert_eq!(Unknown.to_string(), "Unknown");
}
