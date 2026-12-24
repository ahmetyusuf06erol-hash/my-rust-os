#[repr(C)]
pub struct SecureBootPolicy {
    /// Indicates if Secure Boot is enabled.
    pub enabled: bool,
    /// Indicates if Secure Boot is in setup mode.
    pub setup_mode: bool,
    /// Number of certificates in the DB.
    pub db_count: u32,
    /// Number of certificates in the DBX.
    pub dbx_count: u32,
    /// Indicates if Secure Boot is enforcing.
    pub is_enforcing: bool,
}

impl SecureBootPolicy {
    /// Returns true if Secure Boot is enabled and in enforcing mode.
    pub fn is_enforced(&self) -> bool {
        self.enabled && self.is_enforcing
    }

    /// Returns the total number of certificates in both DB and DBX.
    pub fn total_certificates(&self) -> u32 {
        self.db_count + self.dbx_count
    }
}
