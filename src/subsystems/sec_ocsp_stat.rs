/// Represents the status of an OCSP (Online Certificate Status Protocol) check.
#[derive(Debug, PartialEq, Eq)]
pub enum OCSPStatus {
    /// The certificate is valid and trusted.
    Good,
    /// The certificate has been revoked and should not be trusted.
    Revoked,
    /// The status of the certificate could not be determined.
    Unknown,
}

impl OCSPStatus {
    /// Checks if the OCSP status indicates that the certificate is trusted.
    pub fn is_trusted(&self) -> bool {
        matches!(self, OCSPStatus::Good)
    }

    /// Converts an OCSPStatus to a human-readable string.
    pub fn to_string(&self) -> &'static str {
        match self {
            OCSPStatus::Good => "Good",
            OCSPStatus::Revoked => "Revoked",
            OCSPStatus::Unknown => "Unknown",
        }
    }
}
