#[allow(warnings)]
#[path = "../src/subsystems/sec_fw_profile.rs"]
mod target;

use target::FirewallProfile;

#[test]
fn test_is_public_or_domain() {
    assert!(FirewallProfile::Public.is_public_or_domain());
    assert!(FirewallProfile::Domain.is_public_or_domain());
    assert!(!FirewallProfile::Private.is_public_or_domain());
    assert!(!FirewallProfile::DefaultInboundAllow.is_public_or_domain());
}

#[test]
fn test_is_private_or_domain() {
    assert!(!FirewallProfile::Public.is_private_or_domain());
    assert!(FirewallProfile::Private.is_private_or_domain());
    assert!(FirewallProfile::Domain.is_private_or_domain());
    assert!(!FirewallProfile::DefaultInboundAllow.is_private_or_domain());
}
