/// FirewallProfile represents different security profiles for network traffic.
#[derive(Debug, PartialEq, Eq)]
pub enum FirewallProfile {
    Public,
    Private,
    Domain,
    DefaultInboundAllow,
}

impl FirewallProfile {
    /// Returns true if the profile is either Public or Domain.
    pub fn is_public_or_domain(&self) -> bool {
        matches!(self, FirewallProfile::Public | FirewallProfile::Domain)
    }

    /// Returns true if the profile is either Private or Domain.
    pub fn is_private_or_domain(&self) -> bool {
        matches!(self, FirewallProfile::Private | FirewallProfile::Domain)
    }
}
